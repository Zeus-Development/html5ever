# Viper's html5ever fork: patch ledger

This repository is a fork of [html5ever](https://github.com/servo/html5ever)
kept by the Viper project. Its `viper/*` branches carry a small set of
patches on top of exact html5ever release commits; `main` and every other
branch are not Viper's and follow their own history. Viper builds
`html5ever` from one exact commit of a `viper/*` branch, through a Cargo
`[patch.crates-io]` entry; every other package of this workspace comes to
Viper from crates.io (the patch `registry-deps`).

This file is the canonical ledger of those patches. It holds the verified
base, one row and one section per patch, the fork-side rebase procedure and
the rebase log. Viper's own record of the fork (how the pin moves, the gate
step that checks it, the cargo-deny source and the licence obligations) is
its ADR 0035, "The html5ever fork".

Base: d7232d746d3112f08926d169591576bd12fe2fdf
Branch: viper/html5ever-0.40.1

## Rules

- **Branches.** One long-lived branch per html5ever release,
  `viper/html5ever-<version>`, created at the commit the published crate
  names. A `viper/*` branch is never force-pushed, and never deleted while
  any Viper revision pins a commit on it (a repository ruleset blocks both).
- **Markers.** Every changed hunk carries `VIPER-PATCH(<id>)` in a comment
  (`//` in Rust, `#` in TOML), with `<id>` matching `[a-z0-9-]+` and naming
  a row of the ledger below. The comment states the specification followed
  or the problem fixed, and why upstream differs, with a specification link
  where one exists. Every file that differs from the base, apart from this
  one, carries a marker. Viper's gate step `html5ever-fork` fails when the
  marker ids in the pinned commit differ from the ledger ids, or when a
  changed file carries no marker.
- **Size.** Each patch is small (target at most 100 changed code lines) and
  self-contained, one commit per patch where possible.
- **Tests.** Every patch has tests in the fork (listed in its row) and a
  proof in Viper's gate: named Viper tests that must pass in the gate's run.
- **Upstream.** A patch may be offered upstream later; nothing goes to any
  servo repository (issue, pull request or comment) without the Viper
  owner's go-ahead for that specific draft. A patch is dropped when
  upstream releases an equivalent.
- **Licences.** html5ever is MIT OR Apache-2.0 (`LICENSE-MIT`,
  `LICENSE-APACHE`, copyright the html5ever Project Developers); patched
  files keep their notices, the licence files are unchanged, and each row
  names the licence of its change.
- **Commits** use the Viper owner's GitHub noreply identity.

## Base

`viper/html5ever-0.40.1` starts at html5ever commit
`d7232d746d3112f08926d169591576bd12fe2fdf` ("Bump version number to 0.40.1
(#786)"). The published crates Viper builds were verified against this
repository on 2026-10-24:

| Crate | Published `.crate` SHA-256 (equals Viper's `Cargo.lock` checksum) | `.cargo_vcs_info.json` | Sources compared with the base |
| --- | --- | --- | --- |
| `html5ever` 0.40.1 | `456a1a377e608e555d22ddab27ac0114bc7a7b4199078108e34c2aeae6c9b130` | `sha1` `d7232d746d3112f08926d169591576bd12fe2fdf`, `path_in_vcs` `html5ever` | identical: every packaged file under `html5ever/`; `Cargo.toml.orig` = `html5ever/Cargo.toml`; the packaged `README.md` = the root `README.md` (its `readme = "../README.md"`). Not packaged: `html5ever/fuzz` |
| `markup5ever` 0.40.0 | `0ab3dc68ac4a0f5719e560136778c1ee716e296030d75dbd4484e37e39e3a842` | `sha1` `a193ea7f2492d1e51eb32955a09c241345348dba`, `path_in_vcs` `markup5ever` | identical to the base's `markup5ever/` (and to `a193ea7f`'s): every packaged file and `Cargo.toml.orig` |
| `web_atoms` 0.3.0 | `7572660c8890448ba236b7376f27e389c6a7e1c70195622faced601f855c0ada` | `sha1` `a193ea7f2492d1e51eb32955a09c241345348dba`, `path_in_vcs` `web_atoms` | identical to the base's `web_atoms/`: every packaged file and `Cargo.toml.orig` |
| `tendril` 0.5.1 | `5fed54709c5b3a53d09bb1c113ea4f5ceafd1e772ddcb0030a82e1d56c087b08` | `sha1` `d64dfd4c21cf2451649107ade7eaf042d95fbc5a`, `path_in_vcs` `tendril` | **differs** from the base's `tendril/`: `src/buf32.rs`, `src/stream.rs`, `src/tendril.rs`, `examples/fuzz.rs` and `Cargo.toml` changed after 0.5.1 was published |

Generated at packaging time and not compared: the normalized `Cargo.toml`,
`Cargo.lock` and `.cargo_vcs_info.json`. Because `tendril` differs, a git
dependency on this workspace as published would build a `tendril` (and,
through the workspace's path dependencies, a `markup5ever` and `web_atoms`)
that Viper does not pin. The patch `registry-deps` makes the workspace take
those three from crates.io, so that Viper takes only `html5ever` from here
and `Cargo.lock` changes only html5ever's source line.

## Ledger

| Id | Reason | Register entry | Tests | Licence and upstream attribution | Upstream status |
| --- | --- | --- | --- | --- | --- |
| `registry-deps` | the workspace takes `markup5ever` 0.40.0, `tendril` 0.5.1 and `web_atoms` 0.3.0 from crates.io instead of its path members, so a git dependency on `html5ever` builds no other package from this repository | none | fork: the whole workspace's `cargo test` (its members build against the published crates); Viper: `viper-html::html5lib tree_construction_subset` | MIT OR Apache-2.0 (Viper's own change) | Viper-only; never offered |
| `svg-script-pause` | the tree builder pauses after an SVG `script` element's end tag, and after a self-closing SVG `script` start tag, as the HTML Standard's rules for parsing tokens in foreign content require, so the script is processed before parsing goes on | `S3-SVG-SCRIPTS` (Viper's register; closed by the Viper task that pins this patch) | fork: `html5ever/tests/viper_patches.rs` `an_svg_script_end_tag_pauses_the_parser`, `a_self_closing_svg_script_pauses_the_parser`, `other_script_end_tags_in_foreign_content_do_not_pause`; Viper: `viper-html::parser an_svg_script_pauses_the_parser_at_its_end_tag` | MIT OR Apache-2.0 (Viper's own change, written from the HTML Standard) | candidate for upstream issue #118; never offered without the owner |
| `select-fragment-input` | the tree builder ignores an `input` start tag in a fragment whose context element is a `select` element, as the HTML Standard's "in body" rule requires, where upstream reports the parse error but inserts the element | `tests_innerHTML_1.dat:76` (Viper's register, owner `S3-FRAGMENT`; closed by the Viper task that pins this patch) | fork: `html5ever/tests/viper_patches.rs` `an_input_in_a_select_fragment_is_ignored`, `an_input_in_other_fragments_is_inserted` (and `rcdom/data/test/ignore` skips the submodule's outdated case); Viper: `viper-html::html5lib tree_construction_subset` (the case leaves its exclusions) | MIT OR Apache-2.0 (Viper's own change, written from the HTML Standard) | candidate for upstream; never offered without the owner |
| `tag-positions` | the tokenizer counts the column beside the line (UTF-16 code units, a CR LF one newline) and, when given a `TokenizerOpts::positions` handle, keeps there where it is after each token and the last start tag's sequence number, name and attributes' lines, so a tree sink places the elements it makes (an inline script's text, an event handler attribute) as a browser does | `adr:script-resource-names` (Viper's register; SCRIPT-RESOURCE-NAMES-1, closed by its last part) | fork: `html5ever/tests/viper_patches.rs` `an_element_is_made_just_after_its_start_tag`, `columns_count_the_source_in_utf16_code_units`, `each_attribute_keeps_its_line`, `a_newline_after_an_equals_sign_is_counted_once`, `a_newline_after_a_character_reference_is_counted_once`, `a_reconstructed_or_adopted_clone_takes_the_current_position`, `without_a_handle_the_sink_sees_nothing`; Viper: `viper-html::parser a_script_s_position_is_where_its_text_starts` | MIT OR Apache-2.0 (Viper's own change) | Viper-only; never offered |

### `registry-deps`

`Cargo.toml` (the workspace root): `[workspace.dependencies]` names
`tendril = "=0.5.1"`, `web_atoms = "=0.3.0"` and `markup5ever = "=0.40.0"`
without a path. Every member that takes them through `workspace = true`
(`html5ever`, `xml5ever`, `markup5ever_rcdom`, the `markup5ever` member
itself) builds against the published crates, so the workspace's types stay
consistent and its tests run unchanged. The path members `markup5ever`,
`tendril` and `web_atoms` stay in the workspace and are not used by
`html5ever`.

### `svg-script-pause`

HTML Standard, "The rules for parsing tokens in foreign content"
(<https://html.spec.whatwg.org/multipage/parsing.html#parsing-main-inforeign>):

- **An end tag whose tag name is "script", if the current node is an SVG
  `script` element:** pop the current node and pause the parser so the SVG
  script element is processed, then go on. `rules.rs` (`step_foreign`) now
  matches this case before "any other end tag" and returns
  `ProcessResult::Script` with the popped element, as the "text" insertion
  mode does for an HTML script's end tag. The insertion point and the
  script nesting level belong to the caller (the parser driver), as for an
  HTML script; html5ever's `TokenizerResult::Script` hands it the element.
- **A start tag with its self-closing flag set whose tag name is "script"
  and whose new current node is in the SVG namespace:** acknowledge the
  flag and act as for that end tag. `mod.rs` (`foreign_start_tag`) inserts
  and pushes the element, pops it and returns `ProcessResult::Script`
  (a returned script acknowledges the flag: no "Unacknowledged
  self-closing tag" error). A self-closing MathML `script` keeps the
  generic rule (inserted without being pushed, no pause).
- A "script" end tag whose current node is another element (for example
  `<svg><script><g></script>`) is "any other end tag", as before: no pause.

Trees are unchanged: the patch changes when the tree builder returns, not
what it builds, so the html5lib tree-construction tests pass as before.

### `select-fragment-input`

HTML Standard, the "in body" insertion mode, "A start tag whose tag name is
'input'" (<https://html.spec.whatwg.org/multipage/parsing.html#parsing-main-inbody>):
"If the parser's fragment context element is a select element (fragment
case): Parse error. Ignore the token. Return." `rules.rs` (`step`, the
`<input>` arm of in body) reported the error and went on to insert the
element; it now returns `ProcessResult::Done` after the error. The other
steps (popping a `select` in scope, inserting and popping the element, the
frameset-ok flag) are unchanged. html5lib's `tests_innerHTML_1.dat` case
76 (`<input><option>` in a `select` context) now builds the tree it
expects. The fork's own `rcdom/html5lib-tests` submodule (`f994590f`,
2025-09) predates that expectation and still has the input inserted, so
`rcdom/data/test/ignore` skips its `tests_innerHTML_1.dat-75` (counted from
0); Viper's newer html5lib-tests pin checks the case.

### `tag-positions`

Viper compiles each inline script at the line and column its text starts at in the document, and each event handler content attribute at its attribute's line, as Chrome 158 shows them in stacks and error reports (Viper's SCRIPT-RESOURCE-NAMES-1, measured over CDP). Upstream's tokenizer counts lines only and hands them to the tree builder per token; nothing reaches the sink's `create_element`, which `markup5ever`'s `TreeSink` defines (from crates.io, so this patch adds no trait method).

- **The column.** `tokenizer/mod.rs` counts the column on the current line in UTF-16 code units, wherever it consumes input: each preprocessed character, each run of characters (`pop_except_from` and the SIMD data-state paths), a matched `eat` pattern and a discarded character. Lines are a browser's: only an LF ends one (a CR LF's LF; Chrome 158 places what follows a lone CR on the same line, the CR one column, measured over 96 cases in Viper #4046). Upstream's `current_line`, which counts a lone CR as a line, is unchanged; positions subtract the lone CRs read. A character reference's reader discards the character after its name and reads it again, so `discard_char` moves only the column; whitespace ignored before an attribute value goes through `discard_whitespace`, never read again, where an LF ends a line (upstream counts none). Text a character reference gives back (`char_ref/mod.rs`, `Tokenizer::unconsume`) moves the column back.
- **The handle.** `tokenizer/positions.rs` defines `Positions`, which a sink shares through the new `TokenizerOpts::positions` (default `None`: nothing is recorded, and nothing else changes). Before handing each token on, the tokenizer stores the line and column just after it, two relaxed atomic stores. Before each start tag, it stores the tag's sequence number, its local name and each kept attribute's name and line (the line its name starts on), under a mutex.
- **What a sink reads.** An element made for a start tag reads the position just after that tag's `>`. An element the tree builder makes for another token reads the position just after that token: an implied `html`, `head` or `body`, a formatting element reconstructed for text, one the adoption agency clones at an end tag. Chrome 158 places their handlers there (Viper #3987, comment 7394147140). A sink gives the attribute lines only to the element of the current start tag (same sequence number, local name and attribute names).

## Rebase procedure (fork side)

Viper's ADR 0035 holds the whole procedure; these are its fork-side steps.

1. **Trigger.** A new html5ever release that Viper adopts; a soundness fix
   may trigger one earlier.
2. **Verify the base**: each published `.crate` SHA-256 against the
   crates.io index, its `.cargo_vcs_info.json` naming its commit, and its
   unpacked sources compared with the new base, apart from the files
   generated at packaging time. Record the result in the "Base" section,
   and decide again which packages `registry-deps` takes from crates.io.
3. **Create the branch** `viper/html5ever-<version>` at that commit and
   cherry-pick the patch commits in ledger order, keeping the markers. A
   patch that upstream made unnecessary is retired: its row moves to a
   "Retired" table with the upstream commit, and its Viper proof must
   still pass without it. A patch that no longer applies is reworked as a
   new commit with the same id.
4. **Test.** `cargo test --workspace` in the fork and each patch's fork
   tests. Update this file: `Base:`, `Branch:`, the base, the ledger and
   the rebase log, with conflicts and effort in hours.
5. **Review.** An independent review of
   `git range-diff <old base>..<old pin> <new base>..<new pin>`.
6. **Push the new branch.** Never force-push; never delete a branch that
   holds a commit any Viper revision pins.

## Rebase log

| Date | From → to | Patches carried / retired | Conflicts | Effort (hours) | Reviewer | Viper PR |
| --- | --- | --- | --- | --- | --- | --- |

## Pin log

Each Viper revision that moves its pin to this branch.

| Viper task | Pinned commit | Change |
| --- | --- | --- |
| V8-5 | the last commit of the range that adds this row | `registry-deps`, `svg-script-pause` |
| S3-FRAGMENT-2 | the last commit of the range that adds this row | `select-fragment-input` |
| SCRIPT-RESOURCE-NAMES-1 (#3987) | the last commit of the range that adds this row | `tag-positions` |
