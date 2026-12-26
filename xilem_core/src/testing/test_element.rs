// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use alloc::vec::Vec;

use crate::testing::{Operation, TestCtx};
use crate::{AnyElement, Mut, SuperElement, ViewElement, ViewId};

#[expect(missing_docs, reason = "TODO")]
#[derive(Clone, Debug)]
pub struct TestElement {
    pub operations: Vec<Operation>,
    pub view_path: Vec<ViewId>,
    /// The child sequence, if applicable
    ///
    /// This avoids having to create more element types
    pub children: Option<SeqChildren>,
}

#[derive(Clone, Debug)]
pub struct SeqChildren {
    pub active: Vec<TestElement>,
    // The index in the original sequence, and the element.
    pub deleted: Vec<(usize, TestElement)>,
}

impl ViewElement for TestElement {
    type Mut<'a> = &'a mut Self;
}

impl SuperElement<Self, TestCtx> for TestElement {
    fn upcast(_ctx: &mut TestCtx, child: Self) -> Self {
        child
    }

    fn with_downcast_val<R>(
        this: Self::Mut<'_>,
        f: impl FnOnce(Mut<'_, Self>) -> R,
    ) -> (Self::Mut<'_>, R) {
        let ret = f(this);
        (this, ret)
    }
}

impl AnyElement<Self, TestCtx> for TestElement {
    fn replace_inner(this: Self::Mut<'_>, child: Self) -> Self::Mut<'_> {
        assert_eq!(child.operations.len(), 1);
        let Operation::Build(child_id) = child.operations.first().unwrap() else {
            panic!()
        };
        assert_ne!(child.view_path, this.view_path);
        this.operations.push(Operation::Replace(*child_id));
        this.view_path = child.view_path;
        if let Some((mut new_seq, old_seq)) = child.children.zip(this.children.as_mut()) {
            new_seq.deleted.extend(old_seq.deleted.iter().cloned());
            new_seq
                .deleted
                .extend(old_seq.active.iter().cloned().enumerate());
            *old_seq = new_seq;
        }
        this
    }
}
