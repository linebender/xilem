// Copyright 2024 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

//! A widget gallery for xilem/masonry

use xilem::core::views::lens;
use xilem::masonry::dpi::LogicalSize;
use xilem::masonry::layout::{AsUnit, Length};
use xilem::peniko::Color;
use xilem::style::Style as _;
use xilem::views::{
    CrossAxisAlignment, FlexSpacer, MainAxisAlignment, checkbox, collapse_panel, divider_h,
    flex_col, flex_row, indexed_stack, label, progress_bar, sized_box, text_button, text_input,
};
use xilem::winit::error::EventLoopError;
use xilem::{EventLoop, EventLoopBuilder};
use xilem::{WidgetView, WindowOptions, XilemApp, XilemAppParams};

const SPACER_WIDTH: Length = Length::const_px(10.);

struct WidgetFocusState {
    /// Active `indexed_stack` page.
    page: usize,
    /// Whether the page-0 field uses `focus_on_appear`.
    autofocus: bool,
    /// Contents of the page-0 (auto-focused) field.
    name: String,
    /// Contents of the imperatively focused field.
    note: String,
    /// Contents of the second text field. It should never get focused.
    note2: String,
    /// Drives `.focus(bool)` on the note field (edge-triggered).
    focus_note: bool,
    /// Drives `.focus(bool)` on the button (edge-triggered).
    focus_button: bool,
}

/// The state of the entire application.
///
/// This is owned by Xilem, used to construct the view tree, and updated by event handlers.
struct WidgetGallery {
    tab: GalleryTab,
    progress: Option<f64>,
    checked: bool,
    collapsed: bool,
    widgetfocus: WidgetFocusState,
}

#[repr(usize)]
#[derive(Clone, Copy, PartialEq, Eq)]
enum GalleryTab {
    Progress = 0,
    Checkbox,
    CollapsePanel,
    WidgetAutofocus,
}

fn progress_bar_view(data: Option<f64>) -> impl WidgetView<Option<f64>> {
    flex_col((
        progress_bar(data),
        checkbox(
            "set indeterminate progress",
            data.is_none(),
            |state: &mut Option<f64>, checked| {
                if checked {
                    *state = None;
                } else {
                    *state = Some(0.5);
                }
            },
        ),
        text_button("change progress", |state: &mut Option<f64>| match state {
            Some(v) => *v = (*v + 0.1).rem_euclid(1.),
            None => *state = Some(0.5),
        }),
    ))
}

fn checkbox_view(data: bool) -> impl WidgetView<bool> {
    checkbox("a simple checkbox", data, |data: &mut bool, new_state| {
        *data = new_state;
    })
}

fn collapse_panel_view(_data: bool) -> impl WidgetView<bool> {
    // TODO: Actually use data when CollapsePanel gets action support for collapse changes
    collapse_panel(
        label("Click the arrow to expand"),
        label("Here's the secret message"),
    )
}

fn widget_focus_view(data: &mut WidgetFocusState) -> impl WidgetView<WidgetFocusState> + use<> {
    flex_col((
        label(".focus_on_appear: switch to Tab 0 and its field gets focused when shown"),
        flex_row((
            text_button("Tab 0", |data: &mut WidgetFocusState| data.page = 0),
            text_button("Tab 1", |data: &mut WidgetFocusState| data.page = 1)
                .focus(data.focus_button),
            checkbox(
                "autofocus on appear of page 0",
                data.autofocus,
                |data: &mut WidgetFocusState, checked| data.autofocus = checked,
            ),
        )),
        divider_h(),
        indexed_stack((
            flex_col((
                label("This is page 0."),
                text_input(data.name.clone(), |data: &mut WidgetFocusState, v| {
                    data.name = v;
                })
                .focus_on_appear(data.autofocus),
            ))
            .cross_axis_alignment(CrossAxisAlignment::Start),
            flex_col((label("This is page 1."), label("Cycling is fun.")))
                .cross_axis_alignment(CrossAxisAlignment::Start),
        ))
        .active(data.page),
        divider_h(),
        label("focus(bool): edge-triggered. Rising edge focuses."),
        text_input(data.note.clone(), |data: &mut WidgetFocusState, v| {
            data.note = v;
        })
        .focus(data.focus_note),
        text_input(data.note2.clone(), |data: &mut WidgetFocusState, v| {
            data.note2 = v;
        })
        .focus(data.focus_note), // <- Should be ignored!
        checkbox(
            "focus first text_input on rising edge.",
            data.focus_note,
            |data: &mut WidgetFocusState, checked| data.focus_note = checked,
        ),
        checkbox(
            "focus \"Tab 1\" button on rising edge.",
            data.focus_button,
            |data: &mut WidgetFocusState, checked| data.focus_button = checked,
        ),
    ))
    .cross_axis_alignment(CrossAxisAlignment::Start)
    .padding(16.0.px())
    .border(Color::WHITE, 2.px())
}

/// Wrap `inner` in a box with a border
fn border_box<State: 'static, Action: 'static>(
    inner: impl WidgetView<State, Action>,
) -> impl WidgetView<State, Action> {
    flex_row((
        FlexSpacer::Flex(1.),
        flex_col((FlexSpacer::Flex(1.), inner, FlexSpacer::Flex(1.))),
        FlexSpacer::Flex(1.),
    ))
    .dims((450.px(), 200.px()))
    .border(Color::WHITE, 2.px())
}

/// Top-level view
fn app_logic(data: &mut WidgetGallery) -> impl WidgetView<WidgetGallery> + use<> {
    // Use a `sized_box` to pad the window contents
    sized_box(
        flex_col((
            flex_row((
                text_button("Progress", |data: &mut WidgetGallery| {
                    data.tab = GalleryTab::Progress;
                })
                .disabled(data.tab == GalleryTab::Progress),
                text_button("Checkbox", |data: &mut WidgetGallery| {
                    data.tab = GalleryTab::Checkbox;
                })
                .disabled(data.tab == GalleryTab::Checkbox),
                text_button("CollapsePanel", |data: &mut WidgetGallery| {
                    data.tab = GalleryTab::CollapsePanel;
                })
                .disabled(data.tab == GalleryTab::CollapsePanel),
                text_button("WidgetAutofocus", |data: &mut WidgetGallery| {
                    data.tab = GalleryTab::WidgetAutofocus;
                })
                .disabled(data.tab == GalleryTab::WidgetAutofocus),
            ))
            .main_axis_alignment(MainAxisAlignment::Center),
            indexed_stack((
                lens(
                    |progress: &mut Option<f64>| border_box(progress_bar_view(*progress)),
                    |data: &mut WidgetGallery| &mut data.progress,
                ),
                lens(
                    |checked: &mut bool| border_box(checkbox_view(*checked)),
                    |data: &mut WidgetGallery| &mut data.checked,
                ),
                lens(
                    |collapsed: &mut bool| border_box(collapse_panel_view(*collapsed)),
                    |data: &mut WidgetGallery| &mut data.collapsed,
                ),
                lens(
                    |focus: &mut WidgetFocusState| widget_focus_view(focus),
                    |data: &mut WidgetGallery| &mut data.widgetfocus,
                ),
            ))
            .active(data.tab as usize),
        ))
        .gap(SPACER_WIDTH),
    )
    .padding(SPACER_WIDTH)
}

fn run(event_loop: EventLoopBuilder) -> Result<(), EventLoopError> {
    // Set up the initial state of the app
    let data = WidgetGallery {
        tab: GalleryTab::Progress,
        progress: Some(0.5),
        checked: false,
        collapsed: true,
        widgetfocus: WidgetFocusState {
            page: 0,
            autofocus: true,
            name: "Xilem is powerful.".into(),
            note: String::new(),
            note2: "Should be ignored.".into(),
            focus_note: false,
            focus_button: false,
        },
    };

    // Instantiate and run the UI using the passed event loop.
    let min_window_size = LogicalSize::new(300., 200.);
    let window_size = LogicalSize::new(650., 500.);
    let params = XilemAppParams::new(
        data,
        app_logic,
        WindowOptions::new("Xilem widgets")
            .with_min_inner_size(min_window_size)
            .with_initial_inner_size(window_size),
    );
    XilemApp::run(params, event_loop)
}

// Boilerplate code: Identical across all applications which support Android

fn main() -> Result<(), EventLoopError> {
    run(EventLoop::with_user_event())
}
#[cfg(target_os = "android")]
// Safety: We are following `android_activity`'s docs here
#[expect(
    unsafe_code,
    reason = "We believe that there are no other declarations using this name in the compiled objects here"
)]
#[unsafe(no_mangle)]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    use xilem::winit::platform::android::EventLoopBuilderExtAndroid;

    let mut event_loop = EventLoop::with_user_event();
    event_loop.with_android_app(app);

    run(event_loop).expect("Can create app");
}
