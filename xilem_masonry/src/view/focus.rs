// Copyright 2024 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

//! Modifiers for driving widget [text focus] from app code.
//!
//! Views backing
//! - [`Style::focus_on_appear`](crate::style::Style::focus_on_appear): a sticky policy.
//!   focus the control each time it becomes visible (when it is created or un-stashed).
//!   This is useful for Search bars or dialogs which capture the keyboard directly after appearing.
//! - [`Style::focus`](crate::style::Style::focus): an imperative, edge-triggered command.
//!   focus on the rising edge of a `bool`, the falling edge is ignored.
//!
//! [text focus]: masonry::doc::internals_02_masonry_concepts#text-focus

use std::marker::PhantomData;

use crate::core::{MessageCtx, MessageResult, Mut, View, ViewMarker};
use crate::{Pod, ViewCtx, WidgetView};

/// Constructors. Will be called from the `Style` trait.
/// `child`, `on_appear`, `focused` and `phantom` are private to this file.
pub(crate) fn focus_on_appear<V, State, Action>(
    child: V,
    on_appear: bool,
) -> FocusOnAppear<V, State, Action> {
    FocusOnAppear {
        child,
        on_appear,
        phantom: PhantomData,
    }
}

pub(crate) fn focused<V, State, Action>(child: V, focused: bool) -> Focused<V, State, Action> {
    Focused {
        child,
        focused,
        phantom: PhantomData,
    }
}

/// The view for [`Style::focus_on_appear`](crate::style::Style::focus_on_appear).
pub struct FocusOnAppear<V, State, Action> {
    child: V,
    on_appear: bool,
    phantom: PhantomData<fn() -> (State, Action)>,
}

impl<V, State, Action> ViewMarker for FocusOnAppear<V, State, Action> {}
impl<Child, State, Action> View<State, Action, ViewCtx> for FocusOnAppear<Child, State, Action>
where
    Child: WidgetView<State, Action>,
    State: 'static,
    Action: 'static,
{
    type Element = Pod<Child::Widget>;
    type ViewState = Child::ViewState;

    fn build(&self, ctx: &mut ViewCtx, app_state: &mut State) -> (Self::Element, Self::ViewState) {
        let (mut child_pod, child_state) = self.child.build(ctx, app_state);
        child_pod.new_widget.options.auto_focus = self.on_appear;
        (child_pod, child_state)
    }

    fn rebuild(
        &self,
        prev: &Self,
        view_state: &mut Self::ViewState,
        ctx: &mut ViewCtx,
        mut element: Mut<'_, Self::Element>,
        app_state: &mut State,
    ) {
        self.child.rebuild(
            &prev.child,
            view_state,
            ctx,
            element.reborrow_mut(),
            app_state,
        );
        if self.on_appear != prev.on_appear {
            element.ctx.set_auto_focus(self.on_appear);
        }
    }

    fn teardown(
        &self,
        view_state: &mut Self::ViewState,
        ctx: &mut ViewCtx,
        element: Mut<'_, Self::Element>,
    ) {
        self.child.teardown(view_state, ctx, element);
    }

    fn message(
        &self,
        view_state: &mut Self::ViewState,
        message: &mut MessageCtx,
        element: Mut<'_, Self::Element>,
        app_state: &mut State,
    ) -> MessageResult<Action> {
        self.child.message(view_state, message, element, app_state)
    }
}

/// The view for [`Style::focus`](crate::style::Style::focus).
pub struct Focused<V, State, Action> {
    child: V,
    focused: bool,
    phantom: PhantomData<fn() -> (State, Action)>,
}

impl<V, State, Action> ViewMarker for Focused<V, State, Action> {}
impl<Child, State, Action> View<State, Action, ViewCtx> for Focused<Child, State, Action>
where
    Child: WidgetView<State, Action>,
    State: 'static,
    Action: 'static,
{
    type Element = Pod<Child::Widget>;
    type ViewState = Child::ViewState;

    fn build(&self, ctx: &mut ViewCtx, app_state: &mut State) -> (Self::Element, Self::ViewState) {
        // The command channel is inert at build: the initial value is not an edge.
        self.child.build(ctx, app_state)
    }

    fn rebuild(
        &self,
        prev: &Self,
        view_state: &mut Self::ViewState,
        ctx: &mut ViewCtx,
        mut element: Mut<'_, Self::Element>,
        app_state: &mut State,
    ) {
        self.child.rebuild(
            &prev.child,
            view_state,
            ctx,
            element.reborrow_mut(),
            app_state,
        );
        // Only on rising edge focus subtree.
        if self.focused && !prev.focused {
            element.ctx.focus_subtree();
        }
    }
    fn teardown(
        &self,
        view_state: &mut Self::ViewState,
        ctx: &mut ViewCtx,
        element: Mut<'_, Self::Element>,
    ) {
        self.child.teardown(view_state, ctx, element);
    }

    fn message(
        &self,
        view_state: &mut Self::ViewState,
        message: &mut MessageCtx,
        element: Mut<'_, Self::Element>,
        app_state: &mut State,
    ) -> MessageResult<Action> {
        self.child.message(view_state, message, element, app_state)
    }
}
