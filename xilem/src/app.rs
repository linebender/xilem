// Copyright 2025 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use std::iter::Once;
use std::sync::Arc;

use imaging_vello::VelloRenderer;
use masonry::core::DefaultProperties;
use masonry::peniko::{Blob, Color};
use masonry::theme::{BACKGROUND_COLOR, default_property_set};
use masonry_winit::app::{
    DriverCtx, EventLoopBuilder, MasonryAppParams, MasonryUserEvent, NewWindow, WindowId,
};
use tokio::runtime::Runtime as TokioRuntime;
use winit::error::EventLoopError;

use crate::driver::StartCallback;
use crate::window_options::WindowCallbacks;
use crate::{MasonryDriver, WidgetView, WindowOptions, WindowView};

// TODO - Rename to `XilemAppParams`.
/// Runtime builder.
#[must_use = "A Xilem app does nothing unless ran."]
pub struct Xilem<State, Logic> {
    state: State,
    logic: Logic,
    runtime: Arc<TokioRuntime>,
    default_properties: Option<DefaultProperties>,
    default_base_color: Color,
    // Font data to include in loading.
    fonts: Vec<Blob<u8>>,
    // Callback invoked once on startup, after windows creation.
    on_start: Option<Box<StartCallback>>,
}

impl<State> Xilem<State, Box<dyn FnMut(&mut State) -> Once<WindowView<State>>>> {
    // TODO - Rename to new()
    /// Create an app builder for a single window app with fixed window attributes
    /// that exits once the window is closed.
    ///
    /// If you want to have multiple windows or change e.g. the window title depending
    /// on the state you should instead use [`Self::new_with`] (which this function wraps).
    pub fn new_simple<View>(
        state: State,
        logic: impl FnMut(&mut State) -> View + 'static,
        window_options: WindowOptions<State>,
    ) -> Self
    where
        View: WidgetView<State>,
    {
        Self::new_with_runtime(
            state,
            logic,
            window_options,
            Arc::new(TokioRuntime::new().unwrap()),
        )
    }

    /// Same as [`Self::new_simple`] but allows passing an existing tokio runtime.
    pub fn new_with_runtime<View>(
        state: State,
        mut logic: impl FnMut(&mut State) -> View + 'static,
        window_options: WindowOptions<State>,
        tokio_rt: Arc<TokioRuntime>,
    ) -> Self
    where
        View: WidgetView<State>,
    {
        let window_id = WindowId::next();
        let callbacks = Arc::new(window_options.callbacks);
        Xilem::new_with(
            state,
            Box::new(move |state| {
                let callbacks = callbacks.clone();
                // TODO - This is ridiculously verbose.
                let on_close = move |state: &mut State| {
                    if let Some(on_close) = &callbacks.on_close {
                        on_close(state);
                    }
                };
                std::iter::once(
                    crate::window(window_id, String::new(), logic(state))
                        .with_options(|_| WindowOptions {
                            reactive: window_options.reactive.clone(),
                            initial: window_options.initial.clone(),
                            callbacks: WindowCallbacks {
                                on_close: Some(Box::new(on_close)),
                            },
                        })
                        .with_exit_on_close(true),
                )
            }),
            tokio_rt,
        )
    }
}

impl<State, Logic, WindowIter> Xilem<State, Logic>
where
    State: 'static,
    Logic: FnMut(&mut State) -> WindowIter + 'static,
    WindowIter: Iterator<Item = WindowView<State>>,
{
    /// Initialize the builder state for your app with an app logic function that returns a window iterator.
    pub fn new_with_windows(state: State, logic: Logic) -> Self {
        Self::new_with(state, logic, Arc::new(TokioRuntime::new().unwrap()))
    }

    /// Initialize the builder state for your app with a custom runtime and an app logic function that returns a window iterator.
    pub fn new_with(state: State, logic: Logic, runtime: Arc<TokioRuntime>) -> Self {
        Self {
            state,
            logic,
            runtime,
            default_properties: None,
            default_base_color: BACKGROUND_COLOR,
            fonts: Vec::new(),
            on_start: None,
        }
    }

    /// Load a font when this `Xilem` is run.
    ///
    /// This is an interim API whilst font lifecycles are determined.
    pub fn with_font(mut self, data: impl Into<Blob<u8>>) -> Self {
        self.fonts.push(data.into());
        self
    }

    // TODO: Find better ways to customize default property set.
    /// Sets default properties of widget tree.
    pub fn with_default_properties(mut self, default_properties: DefaultProperties) -> Self {
        self.default_properties = Some(default_properties);
        self
    }

    // TODO: Find better ways to customize default base color.
    /// Sets default base color of windows.
    pub fn with_default_base_color(mut self, default_base_color: Color) -> Self {
        self.default_base_color = default_base_color;
        self
    }

    /// Registers a callback to be called once the application has started
    pub fn with_on_start(
        mut self,
        callback: impl FnOnce(Vec<WindowId>, &mut DriverCtx<'_>) + 'static,
    ) -> Self {
        self.on_start = Some(Box::new(callback));
        self
    }

    /// Run app with custom window attributes.
    pub fn run_in(mut self, mut event_loop: EventLoopBuilder) -> Result<(), EventLoopError> {
        let event_loop = event_loop.build()?;
        let proxy = event_loop.create_proxy();
        let default_properties = self
            .default_properties
            .take()
            .unwrap_or_else(default_property_set);
        let (driver, windows, params) =
            self.into_driver_and_windows(move |event| proxy.send_event(event).map_err(|err| err.0));

        masonry_winit::app::run_with::<VelloRenderer, _>(
            params,
            event_loop,
            windows,
            driver,
            default_properties,
        )
    }

    /// Builds the [`MasonryDriver`] and the initial windows.
    ///
    /// The given event sink function sends the given event to the event loop
    /// and returns the given event as an error in case the event loop is stopped.
    pub fn into_driver_and_windows(
        self,
        proxy: impl Fn(MasonryUserEvent) -> Result<(), MasonryUserEvent> + Send + Sync + 'static,
    ) -> (
        MasonryDriver<State, Logic>,
        Vec<NewWindow>,
        MasonryAppParams,
    ) {
        MasonryDriver::new(
            self.state,
            self.logic,
            proxy,
            self.runtime,
            self.default_base_color,
            self.fonts,
            self.on_start,
        )
    }
}
