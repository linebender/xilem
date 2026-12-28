// Copyright 2025 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use std::collections::VecDeque;
use std::iter::Once;
use std::sync::Arc;

use masonry::core::DefaultProperties;
use masonry::peniko::{Blob, Color};
use masonry::theme::BACKGROUND_COLOR;
use masonry_winit::{DriverCtx, WindowId};
use tokio::runtime::Runtime as TokioRuntime;
use xilem_masonry::{BackgroundCtx, GlobalMessage};

use crate::window_options::WindowCallbacks;
use crate::xilem_app::{GlobalCallback, StartCallback};
use crate::{WidgetView, WindowOptions, WindowView};

/// Parameters for making a Xilem app.
#[must_use]
pub struct XilemAppParams<State, Logic> {
    pub(crate) state: State,
    pub(crate) logic: Logic,
    pub(crate) runtime: Arc<TokioRuntime>,
    pub(crate) default_properties: Option<DefaultProperties>,
    pub(crate) default_base_color: Color,
    // Font data to include in loading.
    pub(crate) fonts: Vec<Blob<u8>>,
    // Callback invoked once on startup, after windows creation.
    pub(crate) on_start: Option<Box<StartCallback>>,
    pub(crate) global_callback: Option<Box<GlobalCallback<State>>>,
}

impl<State> XilemAppParams<State, Box<dyn FnMut(&mut State) -> Once<WindowView<State>>>> {
    /// Create an app params for a single-window app with fixed window attributes
    /// that exits once the window is closed.
    ///
    /// If you want to have multiple windows or change e.g. the window title depending
    /// on the state you should instead use [`Self::new_with`] (which this function wraps).
    pub fn new<View>(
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

    /// Same as [`Self::new`] but allows passing an existing tokio runtime.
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
        XilemAppParams::new_with(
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

impl<State, Logic, WindowIter> XilemAppParams<State, Logic>
where
    State: 'static,
    Logic: FnMut(&mut State) -> WindowIter + 'static,
    WindowIter: Iterator<Item = WindowView<State>>,
{
    /// Initialize the params for your app with an app logic function that returns a window iterator.
    pub fn new_with_windows(state: State, logic: Logic) -> Self {
        Self::new_with(state, logic, Arc::new(TokioRuntime::new().unwrap()))
    }

    /// Initialize the params for your app with a custom runtime and an app logic function that returns a window iterator.
    pub fn new_with(state: State, logic: Logic, runtime: Arc<TokioRuntime>) -> Self {
        Self {
            state,
            logic,
            runtime,
            default_properties: None,
            default_base_color: BACKGROUND_COLOR,
            fonts: Vec::new(),
            on_start: None,
            global_callback: None,
        }
    }

    /// Load a font when this `Xilem` is run.
    ///
    /// This is an interim API whilst font lifecycles are determined.
    pub fn with_font(mut self, data: impl Into<Blob<u8>>) -> Self {
        self.fonts.push(data.into());
        self
    }

    /// Sets default properties of widget tree.
    pub fn with_default_properties(mut self, default_properties: DefaultProperties) -> Self {
        self.default_properties = Some(default_properties);
        self
    }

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

    /// Registers a callback which takes a global event queue, invoked after every action.
    pub fn with_global_callback(
        mut self,
        callback: impl FnMut(&mut BackgroundCtx<'_>, VecDeque<GlobalMessage>, &mut State) + 'static,
    ) -> Self {
        self.global_callback = Some(Box::new(callback));
        self
    }
}
