// Copyright 2024 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt::Debug;
use std::sync::Arc;

use imaging_vello::VelloRenderer;
use masonry::core::{ErasedAction, WidgetId};
use masonry::peniko::Color;
use masonry::theme::default_property_set;
use masonry_winit::{
    AppDriver, DriverCtx, EventLoopBuilder, MasonryAppParams, NewWindow, WakeUpEvent, WindowId,
};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};
use winit::error::EventLoopError;
use winit::event_loop::{EventLoopClosed, EventLoopProxy};
use xilem_masonry::GlobalMessage;

use crate::core::{
    DynMessage, MessageCtx, MessageResult, SendMessage, View, ViewId, ViewPathTracker,
};
use crate::proxy::{BackgroundProxy, ProxyFn, WindowProxy};
use crate::window_view::{WindowView, WindowViewState};
use crate::{BackgroundCtx, ViewCtx, XilemAppParams};

/// The composition root of Xilem's Masonry backend.
///
/// Owns the root state, the root view (kind of), the window state, the event loop proxy,
/// the tokio runtime, etc.
pub struct XilemApp<State: 'static, Logic> {
    state: State,
    logic: Logic,
    windows: HashMap<WindowId, Window<State>>,
    wake_up_proxy: Arc<ProxyFn>,
    snd_async_action: UnboundedSender<AsyncAction>,
    rcv_async_action: UnboundedReceiver<AsyncAction>,
    runtime: Arc<tokio::runtime::Runtime>,
    default_base_color: Color,
    // Optional callback invoked once on startup, after windows creation.
    start_callback: Option<Box<StartCallback>>,
    // Callback invoked takes a global event queue, invoked after every action.
    global_callback: Option<Box<GlobalCallback<State>>>,
}

struct Window<State: 'static> {
    view: WindowView<State>,
    // TODO - Centralize ViewCtx across windows
    view_ctx: ViewCtx,
    view_state: WindowViewState,
}

/// The type used to send a message for async events.
#[derive(Debug)]
pub(crate) struct AsyncAction(
    pub(crate) WindowId,
    pub(crate) Arc<[ViewId]>,
    pub(crate) SendMessage,
);

pub(crate) type StartCallback = dyn FnOnce(Vec<WindowId>, &mut DriverCtx<'_>);

pub(crate) type GlobalCallback<State> =
    dyn FnMut(&mut BackgroundCtx<'_>, VecDeque<GlobalMessage>, &mut State);

impl<State, Logic, WindowIter> XilemApp<State, Logic>
where
    State: 'static,
    Logic: FnMut(&mut State) -> WindowIter + 'static,
    WindowIter: Iterator<Item = WindowView<State>>,
{
    /// Run app in the given event loop.
    pub fn run(
        mut params: XilemAppParams<State, Logic>,
        mut event_loop: EventLoopBuilder,
    ) -> Result<(), EventLoopError> {
        let event_loop = event_loop.build()?;
        let proxy = event_loop.create_proxy();
        let default_properties = params
            .default_properties
            .take()
            .unwrap_or_else(default_property_set);
        let (driver, windows, params) = Self::prepare(params, proxy);

        masonry_winit::run_with::<VelloRenderer, _>(
            params,
            event_loop,
            windows,
            driver,
            default_properties,
        )
    }

    /// Builds the [`XilemApp`] state, the initial windows, and [`MasonryAppParams`].
    ///
    /// The given event proxy sends stateless events to the winit event loop
    /// when a background thread requires a logic update.
    pub fn prepare<WinitEvent: From<WakeUpEvent> + Send + Sync>(
        params: XilemAppParams<State, Logic>,
        proxy: EventLoopProxy<WinitEvent>,
    ) -> (Self, Vec<NewWindow>, MasonryAppParams) {
        {
            let (snd_async_action, rcv_async_action) = tokio::sync::mpsc::unbounded_channel();
            let wake_up_proxy = Arc::new(move || {
                proxy
                    .send_event(WakeUpEvent.into())
                    .map_err(|_| EventLoopClosed(WakeUpEvent))
            });
            let mut driver = Self {
                state: params.state,
                logic: params.logic,
                windows: HashMap::new(),
                wake_up_proxy,
                snd_async_action,
                rcv_async_action,
                runtime: params.runtime,
                default_base_color: params.default_base_color,
                start_callback: params.on_start,
                global_callback: params.global_callback,
            };
            let windows: Vec<_> = (driver.logic)(&mut driver.state)
                .map(|view| driver.build_window(view))
                .collect();
            let params = MasonryAppParams::default().with_fonts(params.fonts);
            (driver, windows, params)
        }
    }
}

impl<State, Logic, WindowIter> XilemApp<State, Logic>
where
    State: 'static,
    Logic: FnMut(&mut State) -> WindowIter,
    WindowIter: Iterator<Item = WindowView<State>>,
{
    fn build_window(&mut self, mut window_view: WindowView<State>) -> NewWindow {
        window_view
            .base_color
            .get_or_insert(self.default_base_color);

        let proxy = WindowProxy {
            id: window_view.id,
            sender: self.snd_async_action.clone(),
            waker: self.wake_up_proxy.clone(),
        };
        let mut view_ctx = ViewCtx::new(Arc::new(proxy), self.runtime.clone());
        let (new_window, view_state) = window_view.build(&mut view_ctx, &mut self.state);
        self.windows.insert(
            window_view.id,
            Window {
                view: window_view,
                view_ctx,
                view_state,
            },
        );
        new_window.0
    }

    pub(crate) fn create_window(
        &mut self,
        driver_ctx: &mut DriverCtx<'_>,
        view: WindowView<State>,
    ) {
        driver_ctx.create_window(self.build_window(view));
    }

    fn close_window(&mut self, window_id: WindowId, ctx: &mut DriverCtx<'_>) {
        let window = self.windows.get_mut(&window_id).unwrap();
        window.view.teardown(
            &mut window.view_state,
            &mut window.view_ctx,
            ctx.window(window_id),
        );
        self.windows.remove(&window_id);
        ctx.close_window(window_id);
    }

    fn run_logic(&mut self, driver_ctx: &mut DriverCtx<'_>) {
        let mut returned_ids = HashSet::new();
        for next_view in (self.logic)(&mut self.state) {
            if !returned_ids.insert(next_view.id) {
                tracing::error!(
                    window_id = next_view.id.trace(),
                    "logic function returned two windows with the same id, ignoring the duplicate"
                );
                continue;
            }

            match self.windows.get_mut(&next_view.id) {
                Some(Window {
                    view,
                    view_ctx,
                    view_state,
                }) => {
                    next_view.rebuild(
                        view,
                        view_state,
                        view_ctx,
                        driver_ctx.window(next_view.id),
                        &mut self.state,
                    );
                    *view = next_view;
                }
                None => self.create_window(driver_ctx, next_view),
            }
        }

        let to_be_closed: Vec<_> = self
            .windows
            .keys()
            .copied()
            .filter(|id| !returned_ids.contains(id))
            .collect();
        for window_id in to_be_closed {
            self.close_window(window_id, driver_ctx);
        }
    }
}

impl<State, Logic, WindowIter> XilemApp<State, Logic>
where
    State: 'static,
    Logic: FnMut(&mut State) -> WindowIter,
    WindowIter: Iterator<Item = WindowView<State>>,
{
    fn dispatch_message(
        &mut self,
        window_id: WindowId,
        masonry_ctx: &mut DriverCtx<'_>,
        id_path: Vec<ViewId>,
        message: DynMessage,
    ) -> MessageResult<()> {
        let Some(window) = self.windows.get_mut(&window_id) else {
            unreachable!("Already checked");
        };

        let mut message_context = MessageCtx::new(
            std::mem::take(window.view_ctx.environment()),
            id_path,
            message,
        );
        let res = window.view.message(
            &mut window.view_state,
            &mut message_context,
            masonry_ctx.window(window_id),
            &mut self.state,
        );
        // TODO: Handle `_message` somehow?
        let (env, _id_path, _message) = message_context.finish();
        *window.view_ctx.environment() = env;

        res
    }

    fn handle_message_result(
        &mut self,
        window_id: WindowId,
        masonry_ctx: &mut DriverCtx<'_>,
        message_result: MessageResult<()>,
    ) {
        let Some(window) = self.windows.get_mut(&window_id) else {
            unreachable!("Already checked");
        };

        match message_result {
            // The semantics here haven't exactly been worked out.
            // This version of the implementation is based on the assumptions that:
            // 1) `MessageResult::Action` means that the app's state has changed (and so the logic needs to be reran)
            // 2) `MessageResult::RequestRebuild` requires that the app state is *not* rebuilt; this allows
            //     avoiding infinite loops.
            MessageResult::Action(()) => {
                self.run_logic(masonry_ctx);
            }
            MessageResult::RequestRebuild => {
                window.view.masonry_root.rebuild(
                    &window.view.masonry_root,
                    &mut window.view_state,
                    &mut window.view_ctx,
                    masonry_ctx.render_root(window_id),
                    &mut self.state,
                );
            }
            MessageResult::Nop => {}
            MessageResult::Stale => {
                tracing::info!("Discarding message");
            }
        };
    }

    fn process_global_queue(&mut self) {
        let mut queue = VecDeque::new();

        for window in self.windows.values_mut() {
            let mut events = window.view_ctx.take_events();
            queue.append(&mut events);
        }

        if let Some(global_callback) = &mut self.global_callback {
            let proxy = BackgroundProxy {
                waker: self.wake_up_proxy.clone(),
            };
            global_callback(&mut BackgroundCtx::new(&proxy), queue, &mut self.state);
        }
    }
}

impl<State, Logic, WindowIter> AppDriver for XilemApp<State, Logic>
where
    State: 'static,
    Logic: FnMut(&mut State) -> WindowIter,
    WindowIter: Iterator<Item = WindowView<State>>,
{
    fn on_action(
        &mut self,
        window_id: WindowId,
        masonry_ctx: &mut DriverCtx<'_>,
        widget_id: WidgetId,
        action: ErasedAction,
    ) {
        let Some(window) = self.windows.get_mut(&window_id) else {
            tracing::warn!(
                window_id = window_id.trace(),
                "called on_action for unknown window"
            );
            return;
        };

        let Some(widget_path) = window.view_ctx.get_id_path(widget_id) else {
            tracing::error!(
                "Got action {action:?} for unknown widget. Did you forget to use `with_action_widget`?"
            );
            return;
        };

        let id_path = widget_path.clone();
        let message = DynMessage(action);

        let message_result = self.dispatch_message(window_id, masonry_ctx, id_path, message);
        self.handle_message_result(window_id, masonry_ctx, message_result);
        self.process_global_queue();
    }

    fn on_wake_up(&mut self, masonry_ctx: &mut DriverCtx<'_>) {
        while let Ok(async_action) = self.rcv_async_action.try_recv() {
            let AsyncAction(window_id, id_path, message) = async_action;

            if self.windows.get_mut(&window_id).is_none() {
                tracing::warn!(
                    window_id = window_id.trace(),
                    "called on_async_action for unknown window"
                );
                return;
            };

            // Dispatch this message using the path it contains.
            let id_path = Vec::from(&*id_path);
            let message = message.into();

            let message_result = self.dispatch_message(window_id, masonry_ctx, id_path, message);
            self.handle_message_result(window_id, masonry_ctx, message_result);
            self.process_global_queue();
        }

        // We run the logic at least once in case a background thread changed
        // something
        // TODO - Make this logic tighter.
        self.process_global_queue();
        self.run_logic(masonry_ctx);
    }

    fn on_first_windows_created(&mut self, window_ids: Vec<WindowId>, ctx: &mut DriverCtx<'_>) {
        // Calls callback functions after windows creation.
        if let Some(cb) = self.start_callback.take() {
            cb(window_ids, ctx);
        }
    }

    fn on_close_window_requested(&mut self, window_id: WindowId, ctx: &mut DriverCtx<'_>) {
        let view = &self.windows.get(&window_id).unwrap().view;
        let should_exit = view.exit_on_close;
        view.on_close(&mut self.state);
        self.run_logic(ctx);

        if should_exit {
            // TODO: we should probably call teardown for all windows before exiting => introduce AppDriver::on_exit
            ctx.exit();
        }
    }
}
