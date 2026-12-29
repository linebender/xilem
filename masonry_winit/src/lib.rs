// Copyright 2025 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

// After you edit the crate's doc comment, run this command, then check README.md for any missing links
// cargo rdme --workspace-project=masonry_winit

#![doc(
    html_logo_url = "https://raw.githubusercontent.com/linebender/xilem/main/docs/assets/masonry-logo.svg"
)]

//! This is the [Winit][winit] backend for the [Masonry][] GUI framework.
//!
//! See [Masonry's documentation][] for more details, examples and resources.
//!
//! # Example
//!
//! ```rust
//! use masonry::core::{ErasedAction, Widget, WidgetId, WidgetPod};
//! use masonry::dpi::LogicalSize;
//! use masonry::theme::default_property_set;
//! use masonry_winit::app::{AppDriver, DriverCtx, NewWindow, WindowId};
//! use masonry_winit::winit::window::Window;
//!
//! struct Driver {
//!     // ...
//! }
//!
//! impl AppDriver for Driver {
//!     fn on_action(
//!         &mut self,
//!         window_id: WindowId,
//!         ctx: &mut DriverCtx<'_>,
//!         widget_id: WidgetId,
//!         action: ErasedAction,
//!     ) {
//!         // ...
//!     }
//! }
//!
//! fn main() {
//!     let main_widget = {
//!         // ...
//!         # masonry::widgets::Label::new("hello")
//!     };
//!
//!     let window_size = LogicalSize::new(400.0, 400.0);
//!     let window_attributes = Window::default_attributes()
//!         .with_title("My Masonry App")
//!         .with_resizable(true)
//!         .with_min_inner_size(window_size);
//!
//!     let driver = Driver {
//!         // ...
//!     };
//!     # return;
//!     masonry_winit::app::run(
//!         vec![NewWindow::new(
//!             window_attributes,
//!             main_widget.prepare().erased(),
//!         )],
//!         driver,
//!         default_property_set(),
//!     )
//!     .unwrap();
//! }
//! ```
//!
//! (See the Masonry documentation for more detailed examples.)
//!
//! [Masonry's documentation]: https://docs.rs/masonry
//! [Masonry]: https://crates.io/crates/masonry

// LINEBENDER LINT SET - lib.rs - v5
// See https://linebender.org/wiki/canonical-lints/
// These lints shouldn't apply to examples.
#![warn(clippy::print_stdout, clippy::print_stderr)]
// Targeting e.g. 32-bit means structs containing usize can give false positives for 64-bit.
#![cfg_attr(target_pointer_width = "64", warn(clippy::trivially_copy_pass_by_ref))]
// END LINEBENDER LINT SET
#![cfg_attr(docsrs, feature(doc_cfg))]

mod app_driver;
mod convert_winit_event;
mod masonry_app;
mod vello_util;
mod window;
mod winit_types;

pub use winit;

/// Types needed for running a Masonry app.
pub mod app {
    pub use super::app_driver::{AppDriver, DriverCtx, WgpuContext, WgpuLimits};
    pub use super::masonry_app::{MasonryApp, MasonryAppParams, run_with};
    pub use super::window::{NewWindow, Window, WindowId};
    pub use super::winit_types::{
        EventLoop, EventLoopBuilder, EventLoopProxy, MasonryUserEvent, WakeUpEvent,
    };

    #[cfg(feature = "imaging_vello")]
    pub use super::masonry_app::run;

    pub(crate) use super::convert_winit_event::{
        masonry_resize_direction_to_winit, winit_ime_to_masonry,
    };
    pub(crate) use super::masonry_app::MasonryAppInner;
}
