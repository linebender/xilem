// Copyright 2025 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

//! Types and logic commonly used across widgets.
//!
//! See [properties documentation](crate::doc::widget_properties) for details.

mod animation;
mod checkmark;
mod content_color;
mod gap;
mod line_breaking;
mod object_fit;
mod placeholder_color;
mod portal;
mod progress_bar;
mod scroll_bar;
mod selection;
mod slider;
mod step_input;
mod track;

pub mod types;

pub use masonry_core::properties::*;

pub use self::animation::*;
pub use self::checkmark::*;
pub use self::content_color::*;
pub use self::gap::*;
pub use self::line_breaking::*;
pub use self::object_fit::*;
pub use self::placeholder_color::*;
pub use self::portal::*;
pub use self::progress_bar::*;
pub use self::scroll_bar::*;
pub use self::selection::*;
pub use self::slider::*;
pub use self::step_input::*;
pub use self::track::*;
