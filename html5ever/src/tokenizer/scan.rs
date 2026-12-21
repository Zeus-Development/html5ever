// Copyright 2014-2017 The html5ever Project Developers. See the
// COPYRIGHT file at the top-level directory of this distribution.
//
// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

//! VIPER-PATCH(bulk-scan): the search for the first stop byte of a run, safe
//! code only: a bit mask test per byte over the first 32 bytes, where most
//! names, values and text runs end (markup5ever's loop, with no call per run),
//! then `memchr` for the rest of a long run (script and style text, long
//! values). Every stop byte is ASCII below 64, so a stop is always on a
//! character boundary.

/// The stop bytes of a tokenizer state, the characters its rules handle one
/// by one (every other character only goes into the current run), and their
/// bit mask.
#[derive(Clone, Copy, Debug)]
pub(super) struct StopSet {
    pub(super) bytes: &'static [u8],
    mask: u64,
}

impl StopSet {
    /// The set of `bytes`, each below 64.
    pub(super) const fn new(bytes: &'static [u8]) -> Self {
        let mut mask = 0;
        let mut i = 0;
        while i < bytes.len() {
            assert!(bytes[i] < 64, "a stop byte is below 64");
            mask |= 1 << bytes[i];
            i += 1;
        }
        Self { bytes, mask }
    }

    fn holds(self, byte: u8) -> bool {
        byte < 64 && self.mask & (1 << byte) != 0
    }
}

/// A [`StopSet`] of the listed ASCII characters, made at compile time:
/// markup5ever's macro of that name, for this module's search, so the states'
/// sets read as before.
macro_rules! small_char_set ( ($($c:expr)*) => ({
    // `StopSet::new` checks that each character is ASCII below 64.
    #[allow(clippy::char_lit_as_u8)]
    const SET: $crate::tokenizer::scan::StopSet =
        $crate::tokenizer::scan::StopSet::new(&[$($c as u8),*]);
    SET
}) );
pub(super) use small_char_set;

const HEAD_BYTES: usize = 32;

/// The offset of the first byte of `bytes` in `stops`, or `bytes.len()`.
pub(super) fn first_stop(bytes: &[u8], stops: StopSet) -> usize {
    let head = bytes.len().min(HEAD_BYTES);
    if let Some(at) = bytes[..head].iter().position(|&b| stops.holds(b)) {
        return at;
    }
    head + rest(&bytes[head..], stops)
}

/// The tail past the head: `memchr3` for the first three stops, then `memchr`
/// for each other one over the part before that.
fn rest(bytes: &[u8], stops: StopSet) -> usize {
    let mut end = match stops.bytes {
        [a, b, c, ..] => memchr::memchr3(*a, *b, *c, bytes),
        [a, b] => memchr::memchr2(*a, *b, bytes),
        [a] => memchr::memchr(*a, bytes),
        [] => None,
    }
    .unwrap_or(bytes.len());
    for &other in stops.bytes.iter().skip(3) {
        if let Some(at) = memchr::memchr(other, &bytes[..end]) {
            end = at;
        }
    }
    end
}

/// The plain search, byte by byte: the tests' reference.
#[cfg(test)]
fn scalar(bytes: &[u8], stops: StopSet) -> Option<usize> {
    bytes.iter().position(|b| stops.bytes.contains(b))
}

#[cfg(test)]
mod tests {
    use super::{first_stop, scalar, StopSet};

    const SETS: [StopSet; 3] = [
        StopSet::new(b"\r\0&<\n"),
        StopSet::new(b"\t\n\x0C /=>\0\"'<\r"),
        StopSet::new(b"\r\"&\0\n"),
    ];

    #[test]
    fn the_first_stop_is_the_scalar_loops_at_every_boundary() {
        for set in SETS {
            for &stop in set.bytes {
                for len in [0_usize, 1, 7, 8, 9, 31, 32, 33, 40, 64, 100] {
                    for at in [0, 7, 8, 31, 32, 33, len.saturating_sub(1)] {
                        let mut text = vec![b'a'; len];
                        // Non-ASCII text before the stop too.
                        if len > 3 {
                            text[1..3].copy_from_slice("é".as_bytes());
                        }
                        if at < len {
                            text[at] = stop;
                        }
                        let want = scalar(&text, set).unwrap_or(len);
                        assert_eq!(
                            first_stop(&text, set),
                            want,
                            "set {set:?} stop {stop} len {len} at {at}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn no_stop_is_the_end_of_the_input() {
        for set in SETS {
            for len in [0, 5, 32, 33, 1000] {
                assert_eq!(first_stop(&vec![b'x'; len], set), len);
            }
        }
    }
}
