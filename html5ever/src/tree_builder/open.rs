// Copyright 2014-2017 The html5ever Project Developers. See the
// COPYRIGHT file at the top-level directory of this distribution.
//
// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

//! VIPER-PATCH(open-names): the stack of open elements, each with its name
//! once read from the sink. The scope checks walk the stack at most start
//! and end tags; asking the sink for each element's name there was a sizeable
//! share of a page's parse. An element's name never changes, and every change
//! of the stack goes through these methods, so a kept name stays its
//! element's. Reads go to the handles as a slice, as before.

use std::cell::RefCell;
use std::ops::{Deref, RangeFull};

use crate::{LocalName, Namespace};
use markup5ever::{local_name, ns};

/// An element's namespace and local name.
pub(super) type Name = (Namespace, LocalName);

/// The stack of open elements, most recently added at the end.
pub(super) struct OpenElems<Handle> {
    elems: Vec<Handle>,
    /// Each element's name, once read; `None` until then.
    names: RefCell<Vec<Option<Name>>>,
    /// VIPER-PATCH(open-elements-limit): the most elements the stack may hold.
    limit: Option<usize>,
    /// Whether a push passed `limit`; never unset.
    limit_passed: bool,
    /// VIPER-PATCH(open-elements-limit): how many HTML `p` elements the stack
    /// holds. Each was pushed with its name ([`OpenElems::push_p`]).
    open_p: usize,
}

impl<Handle> Default for OpenElems<Handle> {
    fn default() -> Self {
        Self {
            elems: Vec::new(),
            names: RefCell::new(Vec::new()),
            limit: None,
            limit_passed: false,
            open_p: 0,
        }
    }
}

/// How many of `names` are an HTML `p`'s.
fn count_p(names: &[Option<Name>]) -> usize {
    let p = Some((ns!(html), local_name!("p")));
    names.iter().filter(|name| **name == p).count()
}

impl<Handle> Deref for OpenElems<Handle> {
    type Target = [Handle];

    fn deref(&self) -> &[Handle] {
        &self.elems
    }
}

impl<'a, Handle> IntoIterator for &'a OpenElems<Handle> {
    type Item = &'a Handle;
    type IntoIter = std::slice::Iter<'a, Handle>;

    fn into_iter(self) -> Self::IntoIter {
        self.elems.iter()
    }
}

impl<Handle> OpenElems<Handle> {
    /// VIPER-PATCH(open-elements-limit): an empty stack of at most `limit`
    /// elements, or of any number.
    pub(super) fn with_limit(limit: Option<usize>) -> Self {
        Self {
            limit,
            ..Self::default()
        }
    }

    /// VIPER-PATCH(open-elements-limit): whether a push passed the limit.
    pub(super) fn limit_passed(&self) -> bool {
        self.limit_passed
    }

    /// Pushes `elem`, also past the limit, which it then records: the token
    /// being processed finishes on the stack the standard's steps expect.
    pub(super) fn push(&mut self, elem: Handle) {
        self.elems.push(elem);
        self.names.get_mut().push(None);
        // VIPER-PATCH(open-elements-limit): only a push makes the stack
        // longer than it was before the token (`insert` puts back what the
        // adoption agency removed).
        self.limit_passed |= self.limit.is_some_and(|limit| self.elems.len() > limit);
    }

    /// VIPER-PATCH(open-elements-limit): pushes `elem`, an HTML `p`, with its
    /// name, so that every way it leaves the stack counts it out.
    pub(super) fn push_p(&mut self, elem: Handle) {
        self.push(elem);
        if let Some(name) = self.names.get_mut().last_mut() {
            *name = Some((ns!(html), local_name!("p")));
            self.open_p += 1;
        }
    }

    /// VIPER-PATCH(open-elements-limit): whether an HTML `p` is open.
    pub(super) fn has_p(&self) -> bool {
        self.open_p > 0
    }

    pub(super) fn pop(&mut self) -> Option<Handle> {
        let name = self.names.get_mut().pop();
        self.open_p -= name.map_or(0, |name| count_p(&[name]));
        self.elems.pop()
    }

    pub(super) fn truncate(&mut self, len: usize) {
        let names = self.names.get_mut();
        self.open_p -= names.get(len..).map_or(0, count_p);
        names.truncate(len);
        self.elems.truncate(len);
    }

    pub(super) fn insert(&mut self, at: usize, elem: Handle) {
        self.names.get_mut().insert(at, None);
        self.elems.insert(at, elem);
    }

    pub(super) fn remove(&mut self, at: usize) -> Handle {
        let name = self.names.get_mut().remove(at);
        self.open_p -= count_p(&[name]);
        self.elems.remove(at)
    }

    pub(super) fn drain(&mut self, all: RangeFull) -> std::vec::Drain<'_, Handle> {
        self.names.get_mut().clear();
        self.open_p = 0;
        self.elems.drain(all)
    }

    /// Puts `elem` in place of the element at `at` (the adoption agency's
    /// replacement), its name not yet read.
    pub(super) fn set(&mut self, at: usize, elem: Handle) {
        self.elems[at] = elem;
        let name = self.names.get_mut()[at].take();
        self.open_p -= count_p(&[name]);
    }

    /// The name of the element at `at`, read through `name_of` the first time.
    pub(super) fn name_at(&self, at: usize, name_of: impl FnOnce(&Handle) -> Name) -> Name {
        if let Some(name) = self.names.borrow().get(at).cloned().flatten() {
            return name;
        }
        let name = name_of(&self.elems[at]);
        if let Some(slot) = self.names.borrow_mut().get_mut(at) {
            *slot = Some(name.clone());
        }
        name
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::{Name, OpenElems};
    use crate::{LocalName, Namespace};

    /// Element `n`'s name, as a sink would give it, counting the reads.
    fn name_of(reads: &Cell<usize>) -> impl Fn(&u32) -> Name + '_ {
        move |elem| {
            reads.set(reads.get() + 1);
            (Namespace::from("html"), LocalName::from(format!("e{elem}")))
        }
    }

    /// Every kept name against the one its element has.
    fn assert_aligned(open: &OpenElems<u32>) {
        let reads = Cell::new(0);
        for at in 0..open.len() {
            let want = name_of(&reads)(&open[at]);
            assert_eq!(open.name_at(at, name_of(&reads)), want, "element {at}");
        }
    }

    #[test]
    fn a_name_is_read_from_the_sink_once() {
        let mut open = OpenElems::default();
        open.push(1);
        open.push(2);
        let reads = Cell::new(0);
        for _ in 0..3 {
            assert_eq!(open.name_at(1, name_of(&reads)).1, LocalName::from("e2"));
        }
        assert_eq!(reads.get(), 1);
    }

    // VIPER-PATCH(open-elements-limit)
    #[test]
    fn only_a_push_past_the_limit_passes_it_and_it_stays_passed() {
        let mut open = OpenElems::with_limit(Some(2));
        open.push(1);
        open.push(2);
        assert_eq!(open.pop(), Some(2));
        open.push(3);
        assert!(!open.limit_passed(), "two elements are within the limit");
        open.push(4);
        assert!(open.limit_passed());
        assert_eq!(&open[..], &[1, 3, 4], "the push is made");
        open.truncate(1);
        assert!(open.limit_passed());
        let mut unlimited = OpenElems::default();
        (0..10_000).for_each(|elem| unlimited.push(elem));
        assert!(!unlimited.limit_passed());
    }

    // VIPER-PATCH(open-elements-limit)
    #[test]
    fn an_open_p_is_counted_until_it_leaves_the_stack() {
        let leave: [fn(&mut OpenElems<u32>); 5] = [
            |open| {
                open.remove(1);
            },
            |open| open.truncate(1),
            |open| open.set(1, 9),
            |open| {
                open.drain(..);
            },
            |open| while open.pop() != Some(2) {},
        ];
        for leave in leave {
            let mut open = OpenElems::default();
            open.push(1);
            assert!(!open.has_p());
            open.push_p(2);
            open.push(3);
            assert!(open.has_p());
            leave(&mut open);
            assert!(!open.has_p());
            open.push_p(4);
            open.push_p(5);
            assert_eq!(open.pop(), Some(5));
            assert!(open.has_p(), "one of two is still open");
        }
    }

    #[test]
    fn the_kept_names_follow_every_change_of_the_stack() {
        let mut open = OpenElems::default();
        let reads = Cell::new(0);
        for elem in 1..=6 {
            open.push(elem);
            open.name_at(open.len() - 1, name_of(&reads));
        }
        open.insert(2, 10);
        assert_aligned(&open);
        assert_eq!(open.remove(4), 4);
        assert_aligned(&open);
        open.set(1, 20);
        assert_aligned(&open);
        assert_eq!(open.pop(), Some(6));
        open.truncate(3);
        assert_eq!(&open[..], &[1, 20, 10]);
        assert_aligned(&open);
        assert_eq!(open.drain(..).collect::<Vec<_>>(), vec![1, 20, 10]);
        open.push(7);
        assert_aligned(&open);
        let walked: Vec<u32> = (&open).into_iter().copied().collect();
        assert_eq!(walked, vec![7]);
    }
}
