// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use alloc::vec::Vec;

use crate::testing::{Operation, SeqChildren, SeqTracker, TestAction, TestCtx, TestElement};
use crate::{
    AppendVec, MessageCtx, MessageResult, Mut, View, ViewMarker, ViewPathTracker, ViewSequence,
};

/// A view which records all operations which happen on it into the element
///
/// The const generic parameter is used for testing `AnyView`
#[derive(Clone, Debug)]
pub struct OperationView<const N: u32>(pub u32);

#[derive(Clone, Debug)]
pub struct SequenceView<Seq> {
    id: u32,
    seq: Seq,
}

pub fn sequence<Seq>(id: u32, seq: Seq) -> SequenceView<Seq>
where
    Seq: ViewSequence<(), TestAction, TestCtx, TestElement>,
{
    SequenceView { id, seq }
}

impl<Seq> ViewMarker for SequenceView<Seq> {}
impl<Seq> View<(), TestAction, TestCtx> for SequenceView<Seq>
where
    Seq: ViewSequence<(), TestAction, TestCtx, TestElement>,
{
    type Element = TestElement;

    type ViewState = (Seq::SeqState, AppendVec<TestElement>);

    fn build(&self, ctx: &mut TestCtx, app_state: &mut ()) -> (Self::Element, Self::ViewState) {
        let mut elements = AppendVec::default();
        let state = self.seq.seq_build(ctx, &mut elements, app_state);
        (
            TestElement {
                operations: Vec::from([Operation::Build(self.id)]),
                children: Some(SeqChildren {
                    active: elements.into_inner(),
                    deleted: Vec::new(),
                }),
                view_path: ctx.view_path().to_vec(),
            },
            (state, AppendVec::default()),
        )
    }

    fn rebuild(
        &self,
        prev: &Self,
        view_state: &mut Self::ViewState,
        ctx: &mut TestCtx,
        element: Mut<'_, Self::Element>,
        app_state: &mut (),
    ) {
        assert_eq!(&*element.view_path, ctx.view_path());
        element.operations.push(Operation::Rebuild {
            from: prev.id,
            to: self.id,
        });
        let mut elements = SeqTracker {
            inner: element.children.as_mut().unwrap(),
            ix: 0,
            scratch: &mut view_state.1,
        };
        self.seq
            .seq_rebuild(&prev.seq, &mut view_state.0, ctx, &mut elements, app_state);
    }

    fn teardown(
        &self,
        view_state: &mut Self::ViewState,
        ctx: &mut TestCtx,
        element: Mut<'_, Self::Element>,
    ) {
        assert_eq!(&*element.view_path, ctx.view_path());
        element.operations.push(Operation::Teardown(self.id));
        let mut elements = SeqTracker {
            inner: element.children.as_mut().unwrap(),
            ix: 0,
            scratch: &mut view_state.1,
        };
        self.seq.seq_teardown(&mut view_state.0, ctx, &mut elements);
    }

    fn message(
        &self,
        view_state: &mut Self::ViewState,
        message: &mut MessageCtx,
        element: Mut<'_, Self::Element>,
        app_state: &mut (),
    ) -> MessageResult<TestAction> {
        let mut elements = SeqTracker {
            inner: element.children.as_mut().unwrap(),
            ix: 0,
            scratch: &mut view_state.1,
        };
        self.seq
            .seq_message(&mut view_state.0, message, &mut elements, app_state)
    }
}

impl<const N: u32> ViewMarker for OperationView<N> {}
impl<const N: u32> View<(), TestAction, TestCtx> for OperationView<N> {
    type Element = TestElement;

    type ViewState = ();

    fn build(&self, ctx: &mut TestCtx, _: &mut ()) -> (Self::Element, Self::ViewState) {
        (
            TestElement {
                operations: Vec::from([Operation::Build(self.0)]),
                view_path: ctx.view_path().to_vec(),
                children: None,
            },
            (),
        )
    }

    fn rebuild(
        &self,
        prev: &Self,
        _: &mut Self::ViewState,
        ctx: &mut TestCtx,
        element: Mut<'_, Self::Element>,
        _: &mut (),
    ) {
        assert_eq!(&*element.view_path, ctx.view_path());
        element.operations.push(Operation::Rebuild {
            from: prev.0,
            to: self.0,
        });
    }

    fn teardown(
        &self,
        _: &mut Self::ViewState,
        ctx: &mut TestCtx,
        element: Mut<'_, Self::Element>,
    ) {
        assert_eq!(&*element.view_path, ctx.view_path());
        element.operations.push(Operation::Teardown(self.0));
    }

    fn message(
        &self,
        _: &mut Self::ViewState,
        _: &mut MessageCtx,
        _: Mut<'_, Self::Element>,
        _: &mut (),
    ) -> MessageResult<TestAction> {
        // If we get an `Action` value, we know it came from here
        MessageResult::Action(TestAction { id: self.0 })
    }
}
