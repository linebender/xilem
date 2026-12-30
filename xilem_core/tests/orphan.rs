// Copyright 2024 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

//! Test for the behaviour of [`OrphanView<V, State, Action>`] where `V` is a view that suffers from the orphan rules.
//! This is more of a showcase how to use the `OrphanView` than a real test, as its implementation is trivial.
//!
//! This is an integration test so that it can use the infrastructure in [`common`].

use std::vec::Vec;

use xilem_core::testing::{CoreTestHarness, Operation, TestCtx, TestElement};
use xilem_core::{MessageCtx, MessageResult, Mut, OrphanView, ViewPathTracker};

struct TestCtxWrapper(TestCtx);

impl ViewPathTracker for TestCtxWrapper {
    fn environment(&mut self) -> &mut xilem_core::Environment {
        self.0.environment()
    }

    fn push_id(&mut self, id: xilem_core::ViewId) {
        self.0.push_id(id);
    }

    fn pop_id(&mut self) {
        self.0.pop_id();
    }

    fn view_path(&mut self) -> &[xilem_core::ViewId] {
        self.0.view_path()
    }
}

/// Simple string view that increments its "generation", when it has changed.
/// This is more for documentation purposes then an actual test
impl<State: 'static, Action> OrphanView<&'static str, State, Action> for TestCtxWrapper {
    type OrphanElement = TestElement;

    type OrphanViewState = u32;

    fn orphan_build(
        _view: &&'static str,
        ctx: &mut Self,
        _app_state: &mut State,
    ) -> (Self::OrphanElement, Self::OrphanViewState) {
        let id = 0;
        (
            TestElement {
                operations: Vec::from([Operation::Build(id)]),
                view_path: ctx.view_path().to_vec(),
                children: None,
            },
            id,
        )
    }

    fn orphan_rebuild(
        new: &&'static str,
        prev: &&'static str,
        generation: &mut Self::OrphanViewState,
        ctx: &mut Self,
        element: Mut<'_, Self::OrphanElement>,
        _app_state: &mut State,
    ) {
        assert_eq!(
            &*element.view_path,
            ctx.view_path(),
            "View path changed between calls"
        );

        let old_generation = *generation;

        if new != prev {
            *generation += 1;
        }

        element.operations.push(Operation::Rebuild {
            from: old_generation,
            to: *generation,
        });
    }

    fn orphan_teardown(
        _view: &&'static str,
        generation: &mut Self::OrphanViewState,
        _ctx: &mut Self,
        element: Mut<'_, Self::OrphanElement>,
    ) {
        element.operations.push(Operation::Teardown(*generation));
    }

    fn orphan_message(
        _view: &&'static str,
        _view_state: &mut Self::OrphanViewState,
        _message: &mut MessageCtx,
        _element: Mut<'_, Self::OrphanElement>,
        _app_state: &mut State,
    ) -> MessageResult<Action> {
        MessageResult::Stale
    }
}

#[test]
fn str_as_orphan_view() {
    let view1 = "This string is now also a view";

    let ctx = TestCtxWrapper(TestCtx::default());
    let mut harness = CoreTestHarness::build_with(view1, (), ctx);
    assert_eq!(harness.element.operations[0], Operation::Build(0));

    let view2 = "This string is now an updated view";
    harness.rebuild(view2);
    assert_eq!(
        harness.element.operations[1],
        Operation::Rebuild { from: 0, to: 1 }
    );

    let (element, _) = harness.teardown();
    assert_eq!(element.operations[2], Operation::Teardown(1));
}
