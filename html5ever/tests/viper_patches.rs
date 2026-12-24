// VIPER-PATCH(svg-script-pause): the fork tests of Viper's patches, as
// PATCHES.md lists them.
// VIPER-PATCH(select-fragment-input): its tests are the two after the
// svg-script-pause ones.
// VIPER-PATCH(tag-positions): its tests are the last seven, with the sink's
// optional positions handle.

use html5ever::interface::{ElementFlags, NodeOrText, QuirksMode};
use html5ever::tendril::StrTendril;
use html5ever::tokenizer::positions::Positions;
use html5ever::tokenizer::{BufferQueue, Tokenizer, TokenizerOpts};
use html5ever::tree_builder::{TreeBuilder, TreeBuilderOpts, TreeSink};
use html5ever::{ns, Attribute, ExpandedName, LocalName, QualName, TokenizerResult};
use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::Arc;

/// A sink that keeps element names and logs element creation, pops and
/// parse errors, so a test can see what the tree builder did before each
/// pause.
#[derive(Default)]
struct Sink {
    next_id: Cell<usize>,
    names: RefCell<HashMap<usize, &'static QualName>>,
    log: RefCell<Vec<String>>,
    // VIPER-PATCH(tag-positions): the tokenizer's handle, and the last start tag
    // whose attribute lines an element took.
    positions: Option<Arc<Positions>>,
    taken: Cell<u64>,
}

impl Sink {
    fn new_id(&self) -> usize {
        let id = self.next_id.get() + 1;
        self.next_id.set(id);
        id
    }

    fn describe(&self, node: usize) -> String {
        let names = self.names.borrow();
        let name = names.get(&node).expect("not an element");
        format!(
            "{} {}",
            name.ns.rsplit('/').next().unwrap_or(""),
            name.local
        )
    }
}

impl TreeSink for Sink {
    type Handle = usize;
    type Output = Self;
    type ElemName<'a> = ExpandedName<'a>;

    fn finish(self) -> Self {
        self
    }

    fn parse_error(&self, msg: Cow<'static, str>) {
        self.log.borrow_mut().push(format!("error {msg}"));
    }

    fn get_document(&self) -> usize {
        0
    }

    fn elem_name(&self, target: &usize) -> ExpandedName<'_> {
        self.names
            .borrow()
            .get(target)
            .expect("not an element")
            .expanded()
    }

    fn create_element(&self, name: QualName, attrs: Vec<Attribute>, _: ElementFlags) -> usize {
        // VIPER-PATCH(tag-positions): where the element is made, and its attributes'
        // lines when it is the current start tag's element.
        if let Some(positions) = &self.positions {
            let (line, column) = positions.current();
            let lines = positions.with_start_tag(|tag| {
                let names = tag.attributes.iter().map(|(name, _)| name);
                let own = tag.sequence != self.taken.get()
                    && tag.name == name.local
                    && names.eq(attrs.iter().map(|attr| &attr.name.local));
                own.then(|| (tag.sequence, tag.attributes.clone()))
            });
            let lines = match lines {
                Some((sequence, lines)) => {
                    self.taken.set(sequence);
                    let lines: Vec<_> = lines.iter().map(|(n, l)| format!("{n}@{l}")).collect();
                    format!("[{}]", lines.join(" "))
                },
                None => "-".to_owned(),
            };
            let entry = format!("{} {line}:{column} {lines}", name.local);
            self.log.borrow_mut().push(entry);
        }
        let id = self.new_id();
        self.names
            .borrow_mut()
            .insert(id, Box::leak(Box::new(name)));
        self.log
            .borrow_mut()
            .push(format!("create {}", self.describe(id)));
        id
    }

    fn create_comment(&self, _: StrTendril) -> usize {
        self.new_id()
    }

    fn create_pi(&self, _: StrTendril, _: StrTendril) -> usize {
        self.new_id()
    }

    fn append(&self, _: &usize, _: NodeOrText<usize>) {}

    fn append_based_on_parent_node(&self, _: &usize, _: &usize, _: NodeOrText<usize>) {}

    fn append_doctype_to_document(&self, _: StrTendril, _: StrTendril, _: StrTendril) {}

    fn get_template_contents(&self, target: &usize) -> usize {
        *target
    }

    fn same_node(&self, x: &usize, y: &usize) -> bool {
        x == y
    }

    fn set_quirks_mode(&self, _: QuirksMode) {}

    fn append_before_sibling(&self, _: &usize, _: NodeOrText<usize>) {}

    fn add_attrs_if_missing(&self, _: &usize, _: Vec<Attribute>) {}

    fn remove_from_parent(&self, _: &usize) {}

    fn reparent_children(&self, _: &usize, _: &usize) {}

    fn pop(&self, node: &usize) {
        self.log
            .borrow_mut()
            .push(format!("pop {}", self.describe(*node)));
    }
}

/// Parses `html` in one chunk and returns the log, with `pause <element>`
/// where the tokenizer returned a script pause, resuming after each pause
/// as a parser driver does once the script has run.
fn parse(html: &str) -> Vec<String> {
    let builder = TreeBuilder::new(Sink::default(), Default::default());
    let tokenizer = Tokenizer::new(builder, Default::default());
    let input = BufferQueue::default();
    input.push_back(StrTendril::from_slice(html));
    while let TokenizerResult::Script(node) = tokenizer.feed(&input) {
        let sink = &tokenizer.sink.sink;
        let entry = format!("pause {}", sink.describe(node));
        sink.log.borrow_mut().push(entry);
    }
    tokenizer.end();
    let log = tokenizer.sink.sink.log.borrow().clone();
    log.into_iter()
        .filter(|entry| {
            entry.starts_with("pause") || entry.contains("svg") || entry.contains("math")
        })
        .collect()
}

/// HTML Standard, "the rules for parsing tokens in foreign content": an
/// end tag whose tag name is "script", if the current node is an SVG
/// script element, pops it and pauses before the next input character, so
/// the elements after it are not created yet.
#[test]
fn an_svg_script_end_tag_pauses_the_parser() {
    let log = parse("<!DOCTYPE html><svg><script>a()</script><rect/></svg><script>b()</script>");
    assert_eq!(
        log,
        [
            "create svg svg",
            "create svg script",
            "pop svg script",
            "pause svg script",
            "create svg rect",
            "pause xhtml script",
        ]
    );
}

/// The same section, a start tag with its self-closing flag set: a
/// "script" whose new current node is in the SVG namespace is acknowledged
/// (no "Unacknowledged self-closing tag" error) and handled as the "script"
/// end tag.
#[test]
fn a_self_closing_svg_script_pauses_the_parser() {
    let log = parse("<!DOCTYPE html><svg><script href='a.js'/><rect/></svg>");
    assert_eq!(
        log,
        [
            "create svg svg",
            "create svg script",
            "pop svg script",
            "pause svg script",
            "create svg rect",
        ]
    );
    let builder = TreeBuilder::new(Sink::default(), Default::default());
    let tokenizer = Tokenizer::new(builder, Default::default());
    let input = BufferQueue::default();
    input.push_back(StrTendril::from_slice("<svg><script/></svg>"));
    while let TokenizerResult::Script(_) = tokenizer.feed(&input) {}
    tokenizer.end();
    let errors = tokenizer.sink.sink.log.borrow().clone();
    assert!(!errors.iter().any(|entry| entry.contains("self-closing")));
}

/// Only an SVG script pauses: a MathML "script" end tag, a self-closing
/// MathML "script", and a "script" end tag whose current node is another
/// element inside an SVG script (handled as any other end tag) do not.
#[test]
fn other_script_end_tags_in_foreign_content_do_not_pause() {
    let log = parse("<!DOCTYPE html><math><script>a()</script><script/></math>");
    assert!(
        !log.iter().any(|entry| entry.starts_with("pause")),
        "{log:?}"
    );
    let log = parse("<!DOCTYPE html><svg><script><g></script><rect/></svg>");
    assert_eq!(
        log,
        [
            "create svg svg",
            "create svg script",
            "create svg g",
            "create svg rect",
        ]
    );
}

/// Parses `html` as a fragment whose context element is the HTML element
/// `context`, and returns the elements the tree builder created for it (the
/// fragment case's root `html` element left out) and the number of parse
/// errors it reported.
fn parse_fragment(context: &str, html: &str) -> (Vec<String>, usize) {
    let sink = Sink::default();
    let name = QualName::new(None, ns!(html), LocalName::from(context));
    let context = sink.create_element(name, Vec::new(), ElementFlags::default());
    sink.log.borrow_mut().clear();
    let builder = TreeBuilder::new_for_fragment(sink, context, None, Default::default());
    let tokenizer = Tokenizer::new(builder, Default::default());
    let input = BufferQueue::default();
    input.push_back(StrTendril::from_slice(html));
    while let TokenizerResult::Script(_) = tokenizer.feed(&input) {}
    tokenizer.end();
    let log = tokenizer.sink.sink.log.borrow().clone();
    let errors = log
        .iter()
        .filter(|entry| entry.starts_with("error"))
        .count();
    let created = log
        .into_iter()
        .filter(|entry| entry.starts_with("create") && entry != "create xhtml html")
        .collect();
    (created, errors)
}

/// HTML Standard, the "in body" insertion mode, a start tag whose tag name
/// is "input": if the parser's fragment context element is a select element,
/// parse error, ignore the token (html5lib's tests_innerHTML_1.dat case 76).
#[test]
fn an_input_in_a_select_fragment_is_ignored() {
    let (created, errors) = parse_fragment("select", "<input><option>");
    assert_eq!(created, ["create xhtml option"]);
    assert!(errors >= 1, "the ignored input is a parse error");
    let (created, _) = parse_fragment("select", "<input type=hidden/>");
    assert!(created.is_empty(), "{created:?}");
}

/// The rule's other steps are unchanged: in another context an input is
/// inserted, and a select in scope is popped before it.
#[test]
fn an_input_in_other_fragments_is_inserted() {
    let (created, _) = parse_fragment("div", "<input><option>");
    assert_eq!(created, ["create xhtml input", "create xhtml option"]);
    let (created, _) = parse_fragment("div", "<select><input>");
    assert_eq!(created, ["create xhtml select", "create xhtml input"]);
}

// VIPER-PATCH(tag-positions): the tests of the positions handle.

/// Parses `html` in one chunk with a positions handle and returns each
/// element's position entry: its name, the line (from 1) and column
/// (from 0, UTF-16) where it was made, and its attributes' lines.
fn positions(html: &str) -> Vec<String> {
    positions_in(&[html])
}

/// `positions`, the input given as several buffers, as a parser driver
/// pushes network chunks (VIPER-PATCH(bulk-scan): runs end at a buffer's end).
fn positions_in(chunks: &[&str]) -> Vec<String> {
    let handle = Arc::new(Positions::new());
    let sink = Sink {
        positions: Some(Arc::clone(&handle)),
        ..Sink::default()
    };
    let builder = TreeBuilder::new(sink, Default::default());
    let opts = TokenizerOpts {
        positions: Some(handle),
        ..TokenizerOpts::default()
    };
    let tokenizer = Tokenizer::new(builder, opts);
    let input = BufferQueue::default();
    for chunk in chunks {
        input.push_back(StrTendril::from_slice(chunk));
    }
    while let TokenizerResult::Script(_) = tokenizer.feed(&input) {}
    tokenizer.end();
    let log = tokenizer.sink.sink.log.borrow().clone();
    log.into_iter()
        .filter(|entry| !entry.starts_with("create") && !entry.starts_with("pop"))
        .filter(|entry| !entry.starts_with("error"))
        .collect()
}

/// A start tag's element is made just after its `>`: an inline script's
/// text starts there. A CR LF ends one line; a lone CR is one column, as
/// Chrome 158 places what follows it (only an LF ends a line there).
#[test]
fn an_element_is_made_just_after_its_start_tag() {
    let log = positions(
        "<!DOCTYPE html>\n<p>text</p><script>a()</script>\r\n<script>\rb()</script>\r<script>c()</script>",
    );
    assert_eq!(
        log,
        [
            "html 2:3 -",
            "head 2:3 -",
            "body 2:3 -",
            "p 2:3 []",
            "script 2:19 []",
            "script 3:8 []",
            "script 3:30 []",
        ]
    );
}

/// Columns count UTF-16 code units of the source, character references as
/// written (one that matches nothing, one that matches a prefix and a
/// numeric one), and a character outside the Basic Multilingual Plane as
/// two.
#[test]
fn columns_count_the_source_in_utf16_code_units() {
    let log = positions("<p>&zzz;&notit;&#x1F600;\u{1F600} <script>a()</script>");
    assert_eq!(log.last().map(String::as_str), Some("script 1:35 []"));
}

/// A start tag over several lines: the element is made after its `>`, and
/// each attribute keeps the line its name starts on; a duplicate is
/// dropped with its line.
#[test]
fn each_attribute_keeps_its_line() {
    let log = positions("<div id=a\n onclick=x\n  title=y id=b>");
    assert_eq!(
        log.last().map(String::as_str),
        Some("div 3:15 [id@1 onclick@2 title@3]")
    );
}

/// A newline right after an attribute's `=` is counted once, as anywhere
/// else: an LF or a CR LF ends a line, and a lone CR is one column. The
/// attribute keeps the line its name starts on.
#[test]
fn a_newline_after_an_equals_sign_is_counted_once() {
    let cases = [
        ("\n", "script 2:4 [type@1]", "div 2:8 [a@1 b@2]"),
        ("\r\n", "script 2:4 [type@1]", "div 2:8 [a@1 b@2]"),
        ("\r", "script 1:18 [type@1]", "div 1:16 [a@1 b@1]"),
    ];
    for (newline, script, div) in cases {
        let log = positions(&format!("<script type={newline}\"t\">a()</script>"));
        let found = log.iter().find(|entry| entry.starts_with("script "));
        assert_eq!(found.map(String::as_str), Some(script), "{newline:?}");
        let log = positions(&format!("<div a={newline}\"1\" b=2>"));
        assert_eq!(log.last().map(String::as_str), Some(div), "{newline:?}");
    }
}

/// A newline right after a character reference is counted once: the
/// reference's reader discards the character after its name and reads it
/// again, in text and in an attribute value alike. An LF or a CR LF ends a
/// line; a lone CR is one column.
#[test]
fn a_newline_after_a_character_reference_is_counted_once() {
    for newline in ["\n", "\r\n", "\r"] {
        for text in ["Q&A", "x&zzq", "&#65", "&#x", "&"] {
            let (line, in_text, in_value) = match newline {
                "\r" => (1, 16 + text.len(), 26 + text.len()),
                _ => (2, 12, 15),
            };
            let html = format!("<p>{text}{newline}</p><script>a()</script>");
            let log = positions(&html);
            let script = log.iter().find(|entry| entry.starts_with("script "));
            let want = format!("script {line}:{in_text} []");
            assert_eq!(script, Some(&want), "{html:?}");
            let html = format!("<p title=\"{text}{newline}\">x</p><script>a()</script>");
            let log = positions(&html);
            let script = log.iter().find(|entry| entry.starts_with("script "));
            let want = format!("script {line}:{in_value} []");
            assert_eq!(script, Some(&want), "{html:?}");
        }
    }
}

/// An element the tree builder makes for another token takes the position
/// after that token and no attribute lines: a formatting element
/// reconstructed for text, one the adoption agency clones at an end tag,
/// and the implied body (as Chrome 158 places their handlers, viper
/// #3987 comment 7394147140).
#[test]
fn a_reconstructed_or_adopted_clone_takes_the_current_position() {
    let log = positions("<p><b onclick=x>1\n<p>2");
    assert_eq!(
        &log[3..],
        ["p 1:3 []", "b 1:16 [onclick@1]", "p 2:3 []", "b 2:4 -"]
    );
    let log = positions("<div><i title=t>1<p>2</i>3</p></div>");
    assert_eq!(
        &log[3..],
        ["div 1:5 []", "i 1:16 [title@1]", "p 1:20 []", "i 1:25 -"]
    );
    let log = positions("x<p>y");
    assert_eq!(&log[..3], ["html 1:1 -", "head 1:1 -", "body 1:1 -"]);
}

/// Without a handle nothing is recorded, and the tree is the same.
#[test]
fn without_a_handle_the_sink_sees_nothing() {
    let builder = TreeBuilder::new(Sink::default(), Default::default());
    let tokenizer = Tokenizer::new(builder, Default::default());
    let input = BufferQueue::default();
    input.push_back(StrTendril::from_slice("<p id=a>x<script>y</script>"));
    while let TokenizerResult::Script(_) = tokenizer.feed(&input) {}
    tokenizer.end();
    let log = tokenizer.sink.sink.log.borrow().clone();
    assert!(
        log.iter().all(|entry| entry.starts_with("create")
            || entry.starts_with("pop")
            || entry.starts_with("error")),
        "{log:?}"
    );
}

// VIPER-PATCH(bulk-scan): tag and attribute names read as runs.
/// The tag and attribute name states append each character that ends
/// nothing to the name, an ASCII upper case letter lowercased. Read as
/// runs, the names are the same: only ASCII letters are lowercased, a name
/// split between buffers is one name, a name longer than the search's
/// 32-byte head is whole, and the column counts each UTF-16 unit.
#[test]
fn names_read_as_runs_are_the_names_read_per_character() {
    let chunks = [
        "<DiV DaTa-\u{C9}",
        "Long=1 \u{1E8C}Y=2 aria-LABELLED-by-A-Name-Past-32-Bytes",
        "=3><SCR",
        "ipt>a()</script>",
    ];
    let log = positions_in(&chunks);
    assert_eq!(
        log[log.len() - 2..],
        [
            "div 1:63 [data-\u{C9}long@1 \u{1E8C}y@1 aria-labelled-by-a-name-past-32-bytes@1]",
            "script 1:71 []",
        ]
    );
    assert_eq!(log, positions(&chunks.concat()));
}

// VIPER-PATCH(open-elements-limit): the limit of the stack of open elements.

/// Parses `html`, as a fragment in a `div` when `fragment` is true, with
/// `limit`: whether the limit was passed, and the elements made.
fn limited(html: &str, fragment: bool, limit: Option<usize>) -> (bool, Vec<String>) {
    let opts = TreeBuilderOpts {
        max_open_elements: limit,
        ..TreeBuilderOpts::default()
    };
    let sink = Sink::default();
    let builder = if fragment {
        let name = QualName::new(None, ns!(html), LocalName::from("div"));
        let context = sink.create_element(name, Vec::new(), ElementFlags::default());
        sink.log.borrow_mut().clear();
        TreeBuilder::new_for_fragment(sink, context, None, opts)
    } else {
        TreeBuilder::new(sink, opts)
    };
    let tokenizer = Tokenizer::new(builder, Default::default());
    let input = BufferQueue::default();
    input.push_back(StrTendril::from_slice(html));
    while let TokenizerResult::Script(_) = tokenizer.feed(&input) {}
    let passed = tokenizer.sink.open_elements_limit_passed();
    tokenizer.end();
    assert_eq!(tokenizer.sink.open_elements_limit_passed(), passed);
    let log = tokenizer.sink.sink.log.borrow().clone();
    let made = log
        .iter()
        .filter_map(|entry| entry.strip_prefix("create xhtml "))
        .map(str::to_owned)
        .collect();
    (passed, made)
}

/// The limit counts the whole stack: a document's `html` and `body`, a
/// fragment's root `html`. The element that passes it is the last one made.
#[test]
fn the_open_elements_limit_counts_the_whole_stack() {
    for (fragment, implied) in [(false, 2), (true, 1)] {
        let within = "<div>".repeat(10 - implied) + "<br>text";
        assert!(!limited(&within, fragment, Some(10)).0, "{fragment}");
        let past = "<div>".repeat(11 - implied) + "<p><script>a()</script></p>";
        let (passed, made) = limited(&past, fragment, Some(10));
        assert!(passed, "{fragment}");
        assert_eq!(made.last().map(String::as_str), Some("div"), "{made:?}");
        assert!(!limited(&past, fragment, None).0, "no limit by default");
    }
}

/// Closed elements leave the stack: siblings never pass the limit.
#[test]
fn siblings_do_not_pass_the_open_elements_limit() {
    let (passed, made) = limited(&"<div><p>x</div>".repeat(100), false, Some(4));
    assert!(!passed);
    assert_eq!(made.iter().filter(|name| *name == "p").count(), 100);
}

/// A token that pushes several elements, here a text before which eight
/// formatting elements are reconstructed, finishes when it passes the
/// limit; every later token is ignored, and nothing panics at any limit.
#[test]
fn the_token_that_passes_the_open_elements_limit_finishes() {
    let formatting: String = (0..8).map(|n| format!("<b id=n{n}>")).collect();
    let rest = "<table><tr><td>x</p></b></table><svg><script/></svg></body></html>y";
    let html = format!("<p>{formatting}</p><div><div><div>z{rest}");
    for (fragment, implied) in [(false, 2), (true, 1)] {
        // The text finds the implied elements and the three `div`s open.
        for limit in [implied + 9, implied + 10] {
            let (passed, made) = limited(&html, fragment, Some(limit));
            assert!(passed, "{limit} {fragment}");
            assert_eq!(made.last().map(String::as_str), Some("b"), "{made:?}");
            assert_eq!(made.iter().filter(|name| *name == "b").count(), 16);
        }
        for limit in 0..30 {
            let (passed, _) = limited(&html, fragment, Some(limit));
            assert_eq!(passed, limit < implied + 16, "{limit} {fragment}");
        }
    }
}

/// Every way an element is pushed counts: the current node of each input is
/// the deepest element, so it passes a limit of one less. A `script` in the
/// head has a push of its own, and the head is pushed again for an element
/// after it.
#[test]
fn every_push_counts_toward_the_open_elements_limit() {
    let cases = [
        ("<div>", 3),
        ("<head><script>a()</script>", 3),
        ("<head><title>t</title>", 3),
        ("<head></head><title>t</title>", 3),
        ("<head><template>", 3),
        ("<svg><g>", 4),
        ("<svg><script>a()</script></svg>", 4),
        ("<table><td>", 6),
        ("<body></p>", 3),
        ("<frameset><frameset>", 3),
        ("x", 2),
    ];
    for (html, depth) in cases {
        assert!(!limited(html, false, Some(depth)).0, "{html} at {depth}");
        assert!(
            limited(html, false, Some(depth - 1)).0,
            "{html} below {depth}"
        );
    }
    assert!(limited("", true, Some(0)).0, "a fragment's root");
}
