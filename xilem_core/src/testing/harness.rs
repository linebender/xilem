// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use alloc::vec::Vec;
use anymore::AnyDebug;

use crate::testing::{TestAction, TestCtx, TestElement};
use crate::{DynMessage, MessageCtx, MessageResult, View, ViewId};

// TODO - Make fields private
// TODO - Document
#[derive(Debug)]
pub struct CoreTestHarness<V, State>
where
    V: View<State, TestAction, TestCtx, Element = TestElement>,
    State: 'static,
{
    pub view: V,
    pub state: State,
    pub ctx: TestCtx,
    pub element: V::Element,
    pub view_state: V::ViewState,
}

impl<V> CoreTestHarness<V, ()>
where
    V: View<(), TestAction, TestCtx, Element = TestElement>,
{
    pub fn build(view: V) -> Self {
        Self::build_with(view, ())
    }
}

impl<V, State> CoreTestHarness<V, State>
where
    V: View<State, TestAction, TestCtx, Element = TestElement>,
    State: 'static,
{
    #[track_caller]
    pub fn build_with(view: V, state: State) -> Self {
        let mut state = state;
        let mut ctx = TestCtx::default();
        let (element, view_state) = view.build(&mut ctx, &mut state);

        assert!(ctx.path_is_empty(), "Unbalanced call to push_id()");

        Self {
            view,
            state,
            ctx,
            element,
            view_state,
        }
    }

    #[track_caller]
    pub fn rebuild(&mut self, new_view: V) {
        // TODO - Rebuild ctx dynamically?
        assert!(self.ctx.path_is_empty(), "View path should start empty");

        new_view.rebuild(
            &self.view,
            &mut self.view_state,
            &mut self.ctx,
            &mut self.element,
            &mut self.state,
        );
        self.view = new_view;

        assert!(self.ctx.path_is_empty(), "Unbalanced call to push_id()");
    }

    pub fn teardown(mut self) -> (V::Element, V::ViewState) {
        assert!(self.ctx.path_is_empty(), "View path should start empty");

        self.view
            .teardown(&mut self.view_state, &mut self.ctx, &mut self.element);

        assert!(self.ctx.path_is_empty(), "Unbalanced call to push_id()");

        #[cfg(false)]
        ctx.with_message_context(element.view_path.clone(), DynMessage::new(()), |ctx| {
            let result = view.message(&mut state, ctx, &mut element, &mut ());
            assert_action(result, 0);
        });
        (self.element, self.view_state)
    }

    pub fn message<T: AnyDebug>(
        &mut self,
        view_path: Vec<ViewId>,
        payload: T,
    ) -> MessageResult<TestAction> {
        let env = core::mem::take(&mut self.ctx.1);

        let mut message_ctx = MessageCtx::new(env, view_path, DynMessage::new(payload));
        let result = self.view.message(
            &mut self.view_state,
            &mut message_ctx,
            &mut self.element,
            &mut self.state,
        );

        self.ctx.1 = message_ctx.finish().0;
        result
    }
}
