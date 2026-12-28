// Copyright 2024 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

// After you edit the crate's doc comment, run this command, then check README.md for any missing links
// cargo rdme --workspace-project=xilem_masonry

//! An implementation of the Xilem architecture (through [Xilem Core][]) using [Masonry][] widgets as Xilem elements.
//!
//! You probably shouldn't depend on this crate directly, unless you're trying to embed Xilem into a non-Winit platform.
//! See [Xilem][] or [Xilem Web][] instead.
//!
//! [Xilem Core]: xilem_core
//! [Masonry]: masonry
//! [Xilem]: https://github.com/linebender/xilem/tree/main/xilem
//! [Xilem Web]: https://github.com/linebender/xilem/tree/main/xilem_web

#![doc(html_logo_url = "https://avatars.githubusercontent.com/u/46134943?s=48&v=4")]
// LINEBENDER LINT SET - lib.rs - v5
// See https://linebender.org/wiki/canonical-lints/
// These lints shouldn't apply to examples.
#![warn(clippy::print_stdout, clippy::print_stderr)]
// Targeting e.g. 32-bit means structs containing usize can give false positives for 64-bit.
#![cfg_attr(target_pointer_width = "64", warn(clippy::trivially_copy_pass_by_ref))]
// END LINEBENDER LINT SET
#![cfg_attr(docsrs, feature(doc_cfg))]
// TODO: Remove any items listed as "Deferred"
#![expect(
    missing_debug_implementations,
    reason = "Deferred: Noisy. Requires same lint to be addressed in Masonry"
)]
#![expect(clippy::missing_assert_message, reason = "Deferred: Noisy")]

pub use masonry;
pub use xilem_core as core;

pub mod style;
pub mod views;

mod one_of;

mod any_view;
mod background_ctx;
mod global_message;
mod internals;
mod masonry_root;
mod pod;
mod symbol;
mod view_ctx;
mod widget_view;

pub use any_view::*;
pub use background_ctx::*;
pub use global_message::*;
pub use masonry_root::*;
pub use pod::*;
pub use symbol::*;
pub use view_ctx::*;
pub use widget_view::*;
