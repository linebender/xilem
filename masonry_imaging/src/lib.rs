// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

#![doc(
    html_logo_url = "https://raw.githubusercontent.com/linebender/xilem/main/docs/assets/masonry-logo.svg"
)]
//! Imaging helpers owned by Masonry.
//!
//! `masonry_imaging` owns the bridge between Masonry paint output and concrete imaging backends.
//! In this first slice that means:
//!
//! - preparing flattened Masonry frame content from base content plus overlays
//! - exposing backend-specific renderer modules for `imaging_vello`,
//!   `imaging_vello_hybrid`, and `imaging_skia`
//! - exposing host-neutral texture rendering helpers for writing into caller-provided WGPU
//!   targets
//!
//! This crate does not own window integration, surfaces, or compositor policy.
//!
//! # Feature flags
//!
//! - `default`: Enables the `vello` module.
//! - `imaging_vello`: Enables the `vello` module and texture rendering support.
//! - `imaging_vello_hybrid`: Enables the `vello_hybrid` module and texture rendering support.
//! - `imaging_skia`: Enables the `skia` module and texture rendering support on non-wasm targets.

// LINEBENDER LINT SET - lib.rs - v5
// See https://linebender.org/wiki/canonical-lints/
// These lints shouldn't apply to examples.
#![warn(clippy::print_stdout, clippy::print_stderr)]
// Targeting e.g. 32-bit means structs containing usize can give false positives for 64-bit.
#![cfg_attr(target_pointer_width = "64", warn(clippy::trivially_copy_pass_by_ref))]
// END LINEBENDER LINT SET
#![cfg_attr(docsrs, feature(doc_cfg))]

#[cfg(all(
    not(target_arch = "wasm32"),
    any(feature = "imaging_vello", feature = "imaging_vello_hybrid")
))]
mod headless_wgpu;

/// Masonry helpers for rendering retained scenes with `imaging_skia`.
#[cfg(all(feature = "imaging_skia", not(target_arch = "wasm32")))]
pub mod skia;
/// Host-neutral texture rendering helpers for texture-capable backends.
#[cfg(not(target_arch = "wasm32"))]
pub mod texture_render;
/// Masonry helpers for rendering retained scenes with `imaging_vello`.
#[cfg(all(not(target_arch = "wasm32"), feature = "imaging_vello"))]
pub mod vello;
/// Masonry helpers for rendering retained scenes with `imaging_vello_hybrid`.
#[cfg(all(not(target_arch = "wasm32"), feature = "imaging_vello_hybrid"))]
pub mod vello_hybrid;

pub use imaging::render::ImageRenderer;
#[cfg(not(target_arch = "wasm32"))]
pub use imaging_wgpu::TextureRenderer;

/// Backend-selected helpers for headless image rendering.
pub mod image_render {
    #[cfg(all(
        not(target_arch = "wasm32"),
        not(feature = "imaging_vello"),
        feature = "imaging_skia"
    ))]
    pub use crate::skia::{BACKEND_NAME, Renderer, new_headless_renderer};
    #[cfg(all(not(target_arch = "wasm32"), feature = "imaging_vello"))]
    pub use crate::vello::{BACKEND_NAME, Renderer, new_headless_renderer};
    #[cfg(all(
        not(target_arch = "wasm32"),
        not(feature = "imaging_vello"),
        not(feature = "imaging_skia"),
        feature = "imaging_vello_hybrid"
    ))]
    pub use crate::vello_hybrid::{BACKEND_NAME, Renderer, new_headless_renderer};

    #[cfg(not(any(
        feature = "imaging_vello",
        feature = "imaging_vello_hybrid",
        all(feature = "imaging_skia", not(target_arch = "wasm32"))
    )))]
    pub use self::no_backend::{BACKEND_NAME, Error, Renderer, new_headless_renderer};

    #[cfg(not(any(
        feature = "imaging_vello",
        feature = "imaging_vello_hybrid",
        all(feature = "imaging_skia", not(target_arch = "wasm32"))
    )))]
    mod no_backend {
        use imaging::render::{
            ImageBufferFormat, ImageBufferTarget, ImageRendererError, RenderSource,
        };

        /// Error returned when no image-render backend feature is enabled.
        #[derive(Debug)]
        pub struct Error;

        impl core::fmt::Display for Error {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str("no imaging backend feature selected")
            }
        }

        impl std::error::Error for Error {}

        /// Placeholder renderer used when no image-render backend feature is enabled.
        #[derive(Debug)]
        pub struct Renderer;

        /// Stable diagnostics name for the backend-less stub renderer.
        pub const BACKEND_NAME: &str = "no_backend";

        /// Create the backend-less stub renderer.
        pub fn new_headless_renderer() -> Result<Renderer, Error> {
            Err(Error)
        }

        impl imaging::render::ImageRenderer for Renderer {
            fn supported_image_formats(&self) -> Vec<ImageBufferFormat> {
                Vec::new()
            }

            fn render_source_into(
                &mut self,
                _: &mut dyn RenderSource,
                _: ImageBufferTarget<'_>,
            ) -> Result<(), ImageRendererError> {
                Err(ImageRendererError::backend(Error))
            }
        }
    }
}
