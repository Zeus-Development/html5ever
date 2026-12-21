// VIPER-PATCH(tag-positions): where the tokenizer is in its input, for a
// tree sink that places the scripts and event handlers it builds as a
// browser does (an inline script's line and column in its document, an
// event handler attribute's line). Upstream counts lines only and hands
// them to the tree builder per token; nothing reaches the sink's
// `create_element`, and no column is counted. The sink shares this handle
// with the tokenizer (`TokenizerOpts::positions`).

//! The tokenizer's position in its input, shared with a tree sink.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};

use crate::LocalName;

/// Where the tokenizer is: just after the last token it handed to its
/// sink, and the last start tag's attributes, with their lines. A sink
/// reads it while the tree builder processes a token, so an element made
/// for a start tag reads the position just after that tag's `>`, and an
/// element the tree builder makes for another token (an implied element, a
/// reconstructed or adopted formatting element) the position just after
/// that token.
#[derive(Debug, Default)]
pub struct Positions {
    /// The line, from 1.
    line: AtomicU64,
    /// The column, from 0, in UTF-16 code units.
    column: AtomicU64,
    /// The last start tag.
    start_tag: Mutex<StartTag>,
}

/// A start tag the tokenizer handed on: its sequence number (from 1),
/// its local name, and each attribute it kept, with the line its name
/// starts on (from 1), in order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StartTag {
    /// How many start tags came before it, plus one.
    pub sequence: u64,
    /// Its local name.
    pub name: LocalName,
    /// Each attribute's local name and line.
    pub attributes: Vec<(LocalName, u64)>,
}

impl Positions {
    /// A handle at line 1, column 0, before any start tag.
    pub fn new() -> Self {
        Self {
            line: AtomicU64::new(1),
            ..Self::default()
        }
    }

    /// The line (from 1) and column (from 0, in UTF-16 code units) just
    /// after the last token.
    pub fn current(&self) -> (u64, u64) {
        (
            self.line.load(Ordering::Relaxed),
            self.column.load(Ordering::Relaxed),
        )
    }

    /// `read` of the last start tag.
    pub fn with_start_tag<R>(&self, read: impl FnOnce(&StartTag) -> R) -> R {
        read(
            &self
                .start_tag
                .lock()
                .unwrap_or_else(PoisonError::into_inner),
        )
    }

    pub(super) fn set_current(&self, line: u64, column: u64) {
        self.line.store(line, Ordering::Relaxed);
        self.column.store(column, Ordering::Relaxed);
    }

    pub(super) fn set_start_tag(&self, name: &LocalName, attributes: Vec<(LocalName, u64)>) {
        let mut tag = self
            .start_tag
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        tag.sequence += 1;
        tag.name = name.clone();
        tag.attributes = attributes;
    }
}

/// The length of `text` in UTF-16 code units: one per scalar value, two
/// for one outside the Basic Multilingual Plane (a 4-byte UTF-8 sequence).
pub(super) fn utf16_len(text: &str) -> u64 {
    // VIPER-PATCH(bulk-scan): ASCII, the common case, is one unit per byte.
    if text.is_ascii() {
        return text.len() as u64;
    }
    text.bytes()
        .map(|byte| u64::from((byte & 0xC0) != 0x80) + u64::from(byte >= 0xF0))
        .sum()
}
