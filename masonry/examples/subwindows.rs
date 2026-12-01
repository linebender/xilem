// Copyright 2025 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

//! An example showcasing how subwindows can be used to implement rudimentary tooltips.

// TODO - Merge into other examples

// On Windows platform, don't show a console when opening the app.
#![cfg_attr(not(test), windows_subsystem = "windows")]

use masonry::core::{ErasedAction, Widget, WidgetId};
use masonry::layout::AsUnit;
use masonry::theme::default_property_set;
use masonry::widgets::{Button, Flex, Selector};
use masonry_winit::app::{AppDriver, DriverCtx, NewWindow, WindowId};
use masonry_winit::winit::window::Window;

struct Driver;

impl AppDriver for Driver {
    fn on_action(
        &mut self,
        _window_id: WindowId,
        _ctx: &mut DriverCtx<'_>,
        _widget_id: WidgetId,
        _action: ErasedAction,
    ) {
    }
}

fn main() {
    let tooltip_button = Button::with_text("Hover me!").with_tooltip("Tooltip!!!");

    let selector = Selector::new(vec![
        "-- Choose your destination --".to_string(),
        "Ember Twin".to_string(),
        "Ash Twin".to_string(),
        "Timber Hearth".to_string(),
        "Attlerock".to_string(),
        "Brittle Hollow".to_string(),
        "Giant’s Deep".to_string(),
        "Dark Bramble".to_string(),
        "[REDACTED]".to_string(),
    ]);

    // Arrange the two widgets vertically, with some padding
    let main_widget = Flex::column()
        .with_spacer(1.)
        .with_fixed(tooltip_button.prepare())
        .with_fixed_spacer(80.px())
        .with_fixed(selector.prepare())
        .with_spacer(1.);

    let driver = Driver {};

    masonry_winit::app::run(
        vec![NewWindow::new(
            Window::default_attributes().with_title("Hello Subwindows!"),
            main_widget.prepare().erased(),
        )],
        driver,
        default_property_set(),
    )
    .unwrap();
}

#[cfg(test)]
mod tests {
    use masonry_testing::TestHarness;

    use super::*;

    #[test]
    fn leaving_the_trigger_dismisses_the_hover_tooltip() {
        let trigger = OverlayBox::new(
            Label::new("Hover").prepare(),
            Box::new(|| {
                (
                    Tooltip::new(Label::new("Tooltip").prepare()).prepare(),
                    SubwindowType::Other,
                )
            }),
        )
        .prepare();
        let mut harness = TestHarness::create(default_property_set(), trigger);
        harness.mouse_move((20.0, 20.0));
        harness.advance_time(HOVER_DELAY);
        let tooltip = harness.render_root().get_subwindow_root(1).id();

        harness.mouse_move((-1.0, -1.0));
        assert!(harness.render_root().get_widget(tooltip).is_none());
    }
}
