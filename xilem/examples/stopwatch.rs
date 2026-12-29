// Copyright 2024 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

//! A stopwatch to display elapsed time.

use std::ops::{Add, Sub};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use tracing::warn;
use usvg::Tree;
use xilem::core::one_of::Either;
use xilem::core::views::fork;
use xilem::masonry::dpi::LogicalSize;
use xilem::masonry::layout::AsUnit;
use xilem::masonry::properties::types::{CrossAxisAlignment, MainAxisAlignment};
use xilem::style::Style;
use xilem::tokio::time;
use xilem::views::{FlexSequence, FlexSpacer, flex_col, flex_row, label, svg, task, text_button};
use xilem::winit::error::EventLoopError;
use xilem::{EventLoop, EventLoopBuilder};
use xilem::{WidgetView, WindowOptions, XilemApp, XilemAppParams};

const STOPWATCH_SVG: &str = r#"
<svg xmlns="http://www.w3.org/2000/svg"
    viewBox="0 0 24 24"
    fill="none"
    stroke="rgb(255, 255, 255)"
    stroke-width="2"
    stroke-linecap="round"
    stroke-linejoin="round">
        <circle cx="12" cy="13" r="7"/>
        <path d="M12 13l3-2M9 2h6M12 6V4M17 8l1-1"/>
</svg>
"#;

/// The state of the entire application.
///
/// This is owned by Xilem, used to construct the view tree, and updated by event handlers.
struct Stopwatch {
    active: bool,
    /// The duration to add to the duration since the last instant.
    /// This is needed since you can pause a timer, and we need to account for all
    /// time the timer was active before the last start.
    added_duration: Duration,
    /// The absolute time of the last start for calculating elapsed time.
    last_start_time: Option<SystemTime>,
    /// The duration displayed; updated by by `update_display()`
    displayed_duration: Duration,
    /// An error string to display if there is an error.
    displayed_error: String,
    /// A list of the length of all completed splits. Does not include the current split.
    completed_lap_splits: Vec<Duration>,
    /// The duration of the main timer when the split was started.
    split_start_time: Duration,
    /// The SVG stopwatch icon.
    tree: Arc<Tree>,
}

impl Stopwatch {
    fn start(&mut self) {
        self.last_start_time = Some(SystemTime::now());
        self.active = true;
        self.update_display();
    }

    fn stop(&mut self) {
        let dur_since_last_instant = self
            .last_start_time
            .expect("stop should only be called when the start time is set")
            .elapsed();
        match dur_since_last_instant {
            Ok(dur) => {
                self.added_duration = self.added_duration.add(dur);
                self.displayed_error = "".into();
            }
            Err(err) => {
                self.displayed_error = format!("failed to calculate elapsed time: {err}");
            }
        }
        self.last_start_time = None;
        self.active = false;
        self.update_display();
    }

    fn reset(&mut self) {
        self.active = false;
        self.last_start_time = None;
        self.added_duration = Duration::ZERO;
        self.completed_lap_splits.clear();
        self.split_start_time = Duration::ZERO;
        self.update_display();
    }

    fn lap(&mut self) {
        let split_end = self.get_current_duration();
        self.completed_lap_splits
            .push(split_end.sub(self.split_start_time));
        self.split_start_time = split_end;
    }

    fn get_current_duration(&self) -> Duration {
        match self.last_start_time {
            Some(last_start_time) => match last_start_time.elapsed() {
                Ok(elapsed) => self.added_duration + elapsed,
                Err(err) => {
                    warn!("error calculating elapsed time: {}", err.to_string());
                    self.added_duration
                }
            },
            _ => self.added_duration,
        }
    }

    fn update_display(&mut self) {
        self.displayed_duration = self.get_current_duration();
    }
}

fn get_formatted_duration(dur: Duration) -> String {
    let seconds = dur.as_secs_f64() % 60.0;
    let minutes = (dur.as_secs() / 60) % 60;
    let hours = (dur.as_secs() / 60) / 60;
    format!("{hours}:{minutes:0>2}:{seconds:0>4.1}")
}

fn app_logic(data: &mut Stopwatch) -> impl WidgetView<Stopwatch> + use<> {
    fork(
        flex_col((
            FlexSpacer::Fixed(5.px()),
            flex_row((
                svg(data.tree.clone()).dims((75.px(), 75.px())),
                label(get_formatted_duration(data.displayed_duration)).text_size(70.0),
            ))
            .main_axis_alignment(MainAxisAlignment::Center)
            .cross_axis_alignment(CrossAxisAlignment::Center),
            flex_row((lap_reset_button(data), start_stop_button(data)))
                .main_axis_alignment(MainAxisAlignment::Center),
            FlexSpacer::Fixed(1.px()),
            laps_section(data),
            label(data.displayed_error.as_ref()),
        )),
        data.active.then(|| {
            // Only update while active.
            task(
                |proxy, _| async move {
                    let mut interval = time::interval(Duration::from_millis(50));
                    loop {
                        interval.tick().await;
                        let Ok(()) = proxy.message(()) else {
                            break;
                        };
                    }
                },
                |data: &mut Stopwatch, ()| {
                    data.update_display();
                },
            )
        }),
    )
}

/// Creates a list of items that shows the lap number, split time, and total cumulative time.
fn laps_section(data: &mut Stopwatch) -> impl FlexSequence<Stopwatch> + use<> {
    let mut items = Vec::new();
    let mut total_dur = Duration::ZERO;
    let current_lap = data.completed_lap_splits.len();
    for (i, split_dur) in data.completed_lap_splits.iter().enumerate() {
        total_dur = total_dur.add(*split_dur);
        items.push(single_lap(i, *split_dur, total_dur));
    }
    let current_split_duration = data.get_current_duration().sub(total_dur);
    // Add the current lap, which is not stored in completed_lap_splits
    items.push(single_lap(
        current_lap,
        current_split_duration,
        data.get_current_duration(),
    ));
    items.reverse();
    items
}

fn single_lap(
    lap_id: usize,
    split_dur: Duration,
    total_dur: Duration,
) -> impl WidgetView<Stopwatch> {
    flex_row((
        FlexSpacer::Flex(1.0),
        label(format!("Lap {}", lap_id + 1)),
        label(get_formatted_duration(split_dur)),
        label(get_formatted_duration(total_dur)),
        FlexSpacer::Flex(1.0),
    ))
    .cross_axis_alignment(CrossAxisAlignment::Center)
    .main_axis_alignment(MainAxisAlignment::Start)
}

fn start_stop_button(data: &mut Stopwatch) -> impl WidgetView<Stopwatch> + use<> {
    if data.active {
        Either::A(text_button("Stop", |data: &mut Stopwatch| {
            data.stop();
        }))
    } else {
        Either::B(text_button("Start", |data: &mut Stopwatch| {
            data.start();
        }))
    }
}

fn lap_reset_button(data: &mut Stopwatch) -> impl WidgetView<Stopwatch> + use<> {
    if data.active {
        Either::A(text_button("  Lap  ", |data: &mut Stopwatch| {
            data.lap();
        }))
    } else {
        Either::B(text_button("Reset", |data: &mut Stopwatch| {
            data.reset();
        }))
    }
}

pub(crate) fn run(event_loop: EventLoopBuilder) -> Result<(), EventLoopError> {
    let tree = Tree::from_str(STOPWATCH_SVG, &usvg::Options::default()).unwrap();
    let mut data = Stopwatch {
        active: false,
        added_duration: Duration::ZERO,
        last_start_time: None,
        displayed_duration: Duration::ZERO,
        displayed_error: "".into(),
        completed_lap_splits: Vec::new(),
        split_start_time: Duration::ZERO,
        tree: Arc::new(tree),
    };
    data.update_display();

    let window_options = WindowOptions::new("Stopwatch")
        .with_min_inner_size(LogicalSize::new(300., 200.))
        .with_initial_inner_size(LogicalSize::new(450., 300.));
    let params = XilemAppParams::new(data, app_logic, window_options);
    XilemApp::run(params, event_loop)
}

// Boilerplate code: Identical across all applications which support Android

fn main() -> Result<(), EventLoopError> {
    run(EventLoop::with_user_event())
}
