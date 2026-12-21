// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use masonry_core::dpi::LogicalSize;
use masonry_core::peniko::Color;

/// Parameters for creating a [`TestHarness`].
///
/// [`TestHarness`]: crate::TestHarness
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub struct TestHarnessParams {
    /// The size of the virtual window the harness renders into for snapshot testing.
    /// Defaults to [`TestHarnessParams::DEFAULT_SIZE`].
    pub window_size: LogicalSize<u32>,
    /// The background color of the virtual window.
    /// Defaults to [`TestHarnessParams::DEFAULT_BACKGROUND_COLOR`].
    pub background_color: Color,
    /// Extra padding added to screenshots in [`assert_render_snapshot`].
    ///
    /// Currently defaults to zero, but we plan to change this
    /// to [`TestHarnessParams::ROOT_PADDING`] soon.
    /// This is useful:
    ///
    /// 1) For individual widgets, as they will often be designed with content outside their
    ///    border-box (e.g. drop shadows, focus indicators).
    /// 2) For full apps, as it allows (manual) validation that none of the app content is cut off by
    ///    the window border.
    ///
    /// [`assert_render_snapshot`]: crate::assert_render_snapshot
    pub root_padding: u32,
    /// The scale factor widgets are rendered at.
    /// Defaults to 1.0.
    pub scale_factor: f64,
    /// Whether to panic when we detect a loop in [rewrite passes](masonry_core::doc::pass_system#rewrite-passes).
    ///
    /// A loop means a case where the passes keep running because some passes keep
    /// invalidating flags for previous passes.
    pub panic_on_rewrite_saturation: bool,
    /// The largest size a screenshot file is allowed to be in this test.
    /// Defaults to `8KiB`.
    ///
    /// You can use [`TestHarnessParams::KIBIBYTE`] to help set this.
    /// Keeping screenshot files small avoids clones of this repository taking too long.
    /// Masonry testing uses [oxipng] to optimise the size of screenshots.
    pub max_screenshot_size: u32,
}

impl TestHarnessParams {
    /// Default test param values.
    pub const DEFAULT: Self = Self {
        window_size: Self::DEFAULT_SIZE,
        background_color: Self::DEFAULT_BACKGROUND_COLOR,
        root_padding: 0,
        scale_factor: 1.0,
        panic_on_rewrite_saturation: true,
        max_screenshot_size: 8 * Self::KIBIBYTE,
    };

    /// Default canvas size for tests.
    pub const DEFAULT_SIZE: LogicalSize<u32> = LogicalSize::new(400, 400);

    /// Default background color for tests.
    pub const DEFAULT_BACKGROUND_COLOR: Color = Color::from_rgb8(0x29, 0x29, 0x29);

    /// Recommended root padding for tests.
    ///
    /// To be set as [`TestHarnessParams::root_padding`]
    pub const ROOT_PADDING: u32 = 5;

    /// One kibibyte. Used in [`TestHarnessParams::max_screenshot_size`].
    pub const KIBIBYTE: u32 = 1024;
}

impl Default for TestHarnessParams {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl TestHarnessParams {
    /// Returns parameters for a test harness with custom dimensions.
    pub fn size_and_padding(window_size: impl Into<LogicalSize<u32>>, root_padding: u32) -> Self {
        Self {
            window_size: window_size.into(),
            root_padding,
            ..Self::DEFAULT
        }
    }

    /// Builder method to set `window_size`.
    pub fn with_size(self, window_size: impl Into<LogicalSize<u32>>) -> Self {
        Self {
            window_size: window_size.into(),
            ..self
        }
    }

    /// Builder method to set `background_color`.
    pub const fn with_background(self, background_color: Color) -> Self {
        Self {
            background_color,
            ..self
        }
    }

    /// Builder method to set `root_padding`.
    pub const fn with_padding(self, root_padding: u32) -> Self {
        Self {
            root_padding,
            ..self
        }
    }

    /// Builder method to set `scale_factor`.
    pub const fn with_scale(self, scale_factor: f64) -> Self {
        Self {
            scale_factor,
            ..self
        }
    }

    /// Builder method to set `max_screenshot_size`.
    pub const fn with_max_screenshot_size(self, max_screenshot_size: u32) -> Self {
        Self {
            max_screenshot_size,
            ..self
        }
    }
}
