// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use std::sync::Arc;

use masonry::core::DefaultProperties;
use masonry_testing::{TestHarness, TestHarnessParams};
use xilem_core::{DynMessage, MessageCtx, MessageResult, ViewId, ViewPathTracker as _};
use xilem_masonry::{ViewCtx, WidgetView};

use crate::mock_proxy::MockProxy;

// TODO - Add screenshot macros

// TODO - Improve doc.

/// A headless environment to test views in.
///
/// `XilemHarness` emulates a single window for testing.
/// It wraps a Masonry [`TestHarness`] and updates it based on the views you give it.
/// See the `TestHarness` documentation for more details.
pub struct XilemHarness<View, State>
where
    View: WidgetView<State, ()>,
    View::Widget: Sized,
    State: 'static,
{
    inner: TestHarness<View::Widget>,
    view: View,
    state: State,

    view_state: View::ViewState,
    view_ctx: ViewCtx,

    runtime: Arc<tokio::runtime::Runtime>,
    proxy: Arc<MockProxy>,
}

impl<View, State> XilemHarness<View, State>
where
    View: WidgetView<State, ()>,
    View::Widget: Sized,
    State: 'static,
{
    /// Builds harness with given root view and state.
    pub fn create(default_props: DefaultProperties, root_view: View, root_state: State) -> Self {
        Self::create_with(
            default_props,
            root_view,
            root_state,
            TestHarnessParams::default(),
        )
    }

    /// Builds harness with given root view, state and additional parameters.
    pub fn create_with(
        default_props: DefaultProperties,
        root_view: View,
        root_state: State,
        params: TestHarnessParams,
    ) -> Self {
        let runtime = Arc::new(tokio::runtime::Runtime::new().unwrap());
        let proxy = Arc::new(MockProxy);

        let mut root_state = root_state;
        let mut view_ctx = ViewCtx::new(proxy.clone(), runtime.clone());
        let (root_widget, view_state) = root_view.build(&mut view_ctx, &mut root_state);

        let inner = TestHarness::create_with(default_props, root_widget.new_widget, params);
        Self {
            inner,
            view: root_view,
            state: root_state,
            view_state,
            view_ctx,
            runtime,
            proxy,
        }
    }

    /// Immediately runs the provided callback with the inner harness, then updates the internal view.
    ///
    /// This is your main way to interact with the harness.
    /// You can interact with the inner harness like a user would
    /// (e.g. clicking buttons, typing text), and the underlying Masonry widgets will send actions.
    ///
    /// These actions will then be sent to the view graph, which will update the root
    /// state based on them.
    // NOTE - Messages will be batched.
    pub fn interact<R>(&mut self, cb: impl FnOnce(&mut TestHarness<View::Widget>) -> R) -> R {
        let res = cb(&mut self.inner);

        while let Some((action, widget_id)) = self.inner.pop_action_erased() {
            let widget_path = self.view_ctx.get_id_path(widget_id).expect("unknown id");
            let message = DynMessage(action);

            let message_result = self.dispatch_message(widget_path.clone(), message);
            self.handle_message_result(message_result);
        }

        res
    }

    /// Update the widget tree to match the new view.
    pub fn reset_view(&mut self, new_view: View) {
        self.rebuild_with(&new_view);
        self.view = new_view;
    }

    /// Update the root state and rebuild the view tree.
    ///
    /// Some views may read the root state and update based on it.
    pub fn reset_state(&mut self, new_state: State) {
        self.state = new_state;
        self.rebuild();
    }

    /// Get a reference to the root view.
    pub fn get_view(&self) -> &View {
        &self.view
    }

    /// Get a reference to the root state.
    pub fn get_state(&self) -> &State {
        &self.state
    }

    /// Get a reference to the inner test harness.
    ///
    /// You may use this to get a shared reference to the widget tree or
    /// the virtual window.
    ///
    /// To mutate the inner harness, see [`Self::interact()`].
    pub fn get_window(&self) -> &TestHarness<View::Widget> {
        &self.inner
    }

    fn dispatch_message(&mut self, id_path: Vec<ViewId>, message: DynMessage) -> MessageResult<()> {
        let mut message_context = MessageCtx::new(
            std::mem::take(self.view_ctx.environment()),
            id_path,
            message,
        );

        let res = self.inner.edit_root_widget(|root| {
            self.view.message(
                &mut self.view_state,
                &mut message_context,
                root,
                &mut self.state,
            )
        });
        // TODO: Handle `_message` somehow?
        let (env, _id_path, _message) = message_context.finish();
        *self.view_ctx.environment() = env;

        res
    }

    fn handle_message_result(&mut self, message_result: MessageResult<()>) {
        // See MasonryDriver::handle_message_result for details.
        // Short version: this is approximative and MessageResult should be removed.
        if matches!(message_result, MessageResult::Nop | MessageResult::Stale) {
            return;
        }
        self.rebuild();
    }

    fn rebuild(&mut self) {
        self.inner.edit_root_widget(|root| {
            self.view.rebuild(
                &self.view,
                &mut self.view_state,
                &mut self.view_ctx,
                root,
                &mut self.state,
            );
        });
    }

    fn rebuild_with(&mut self, new_view: &View) {
        self.inner.edit_root_widget(|root| {
            new_view.rebuild(
                &self.view,
                &mut self.view_state,
                &mut self.view_ctx,
                root,
                &mut self.state,
            );
        });
    }
}

impl<View: std::fmt::Debug, State: std::fmt::Debug> std::fmt::Debug for XilemHarness<View, State>
where
    View: WidgetView<State, ()>,
    View::Widget: Sized,
    State: 'static,
    View::Widget: std::fmt::Debug,
    View::ViewState: std::fmt::Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // TODO - Switch back to derive impl
        f.debug_struct("XilemHarness")
            .field("inner", &self.inner)
            .field("view", &self.view)
            .field("state", &self.state)
            .field("view_state", &self.view_state)
            .field("runtime", &self.runtime)
            .field("proxy", &self.proxy)
            .finish_non_exhaustive()
    }
}
