// Copyright 2025 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

//! Showcase a trasnsparent window.

use std::sync::Arc;

use xilem::masonry::layout::AsUnit;
use xilem::peniko::Color;
use xilem::style::Style;
use xilem::tokio::runtime::Runtime as TokioRuntime;
use xilem::winit::error::EventLoopError;
use xilem::{EventLoop, WindowId, WindowView, XilemAppParams};
use xilem::{XilemApp, views::*};

#[derive(Debug, Clone)]
struct AppState {
    alpha: f32,

    window_id: WindowId,
}

// TODO - Merge with slider_demo example.
fn app_logic(state: &mut AppState) -> impl Iterator<Item = WindowView<AppState>> + use<> {
    let base_color = Color::new([0., 0., 0., state.alpha]);

    let root_view = flex_col((
        FlexSpacer::Flex(1.),
        flex_row((
            text_button("-", |state: &mut AppState| {
                state.alpha = (state.alpha - 0.25).max(0.);
            }),
            text_button("+", |state: &mut AppState| {
                state.alpha = (state.alpha + 0.25).min(1.);
            }),
        ))
        .main_axis_alignment(MainAxisAlignment::Center)
        .gap(10.px()),
        FlexSpacer::Flex(1.),
    ))
    .padding(20.px());

    std::iter::once(
        xilem::window(state.window_id, "Transparency Demo", root_view)
            .with_base_color(base_color)
            .with_options(|o| o.with_transparent(true))
            .with_exit_on_close(true),
    )
}

fn main() -> Result<(), EventLoopError> {
    let runtime = Arc::new(TokioRuntime::new().unwrap());
    let params = XilemAppParams::new_with(
        AppState {
            window_id: WindowId::next(),
            alpha: 0.5,
        },
        app_logic,
        runtime,
    );
    XilemApp::run(params, EventLoop::with_user_event())
}
