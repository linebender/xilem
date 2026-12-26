// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use crate::testing::{SeqChildren, TestElement};
use crate::{AppendVec, ElementSplice, Mut};

#[derive(Debug)]
pub struct SeqTracker<'a> {
    pub(crate) scratch: &'a mut AppendVec<TestElement>,
    pub(crate) ix: usize,
    pub(crate) inner: &'a mut SeqChildren,
}

impl ElementSplice<TestElement> for SeqTracker<'_> {
    fn with_scratch<R>(&mut self, f: impl FnOnce(&mut AppendVec<TestElement>) -> R) -> R {
        let ret = f(self.scratch);
        for element in self.scratch.drain() {
            self.inner.active.push(element);
        }
        ret
    }
    fn insert(&mut self, element: TestElement) {
        self.inner.active.push(element);
    }
    fn mutate<R>(&mut self, f: impl FnOnce(Mut<'_, TestElement>) -> R) -> R {
        let ix = self.ix;
        self.ix += 1;
        f(&mut self.inner.active[ix])
    }
    fn skip(&mut self, n: usize) {
        self.ix += n;
    }
    fn index(&self) -> usize {
        self.ix
    }
    fn delete<R>(&mut self, f: impl FnOnce(Mut<'_, TestElement>) -> R) -> R {
        let ret = f(&mut self.inner.active[self.ix]);
        let val = self.inner.active.remove(self.ix);
        self.inner.deleted.push((self.ix, val));
        ret
    }
}
