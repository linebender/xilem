// Copyright 2024 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

//! An example demonstrating the use of virtual scrolling with Async web requests in Xilem
//!
//! Uses the same dataset as the `http_cats` example.

#![expect(clippy::missing_assert_message, reason = "Deferred: Noisy")]

use std::sync::Arc;
use std::time::Duration;

use xilem::core::one_of::{OneOf, OneOf3};
use xilem::core::views::fork;
use xilem::masonry::core::ArcStr;
use xilem::masonry::layout::{AsUnit, Dim, UnitPoint};
use xilem::masonry::properties::{LineBreaking, Padding};
use xilem::palette::css::{BLACK, WHITE};
use xilem::peniko::Color;
use xilem::peniko::{Blob, ImageAlphaType, ImageData, ImageFormat};
use xilem::style::Style as _;
use xilem::style::{FontWeight, TextAlign};
use xilem::views::{
    ObjectFit, ZStackExt, flex_col, image, label, prose, spinner, virtual_scroll, zstack,
};
use xilem::winit::dpi::LogicalSize;
use xilem::winit::error::EventLoopError;
use xilem::{EventLoop, EventLoopBuilder, WidgetView, WindowOptions, XilemApp, XilemAppParams};

/// The main state of the application.
struct VirtualCats {
    statuses: Vec<Status>,
}

#[derive(Debug)]
struct Status {
    code: u32,
    message: ArcStr,
    image: ImageState,
}

#[derive(Debug)]
/// The state of the download of an image from a URL
enum ImageState {
    Pending,
    Available(ImageData),
    Error(anyhow::Error),
}

impl VirtualCats {
    fn virtual_item(&mut self, index: usize) -> impl WidgetView<Self> + use<> {
        let item = self
            .statuses
            .get_mut(index)
            .expect("VirtualScroll bounds set correctly.");
        let spawn_task = match &item.image {
            ImageState::Pending | ImageState::Error(_) => true,
            ImageState::Available(_) => false,
        };
        let task = if spawn_task {
            // Capturing the code is valid here, because this will never change for this view.
            let code = item.code;
            // If the cat is not loaded yet, we create a task to load it.
            // N.B. If we wanted to batch requests, the lifecycle unfortunately gets a
            // lot more complicated currently.
            // Note that if this item scrolls offscreen, the ongoing load will be cancelled.
            Some(xilem::views::task_raw(
                move |proxy, _| {
                    async move {
                        let url = format!("https://http.cat/{code}");
                        // Add an artificial delay to show how variable sizes work
                        tokio::time::sleep(Duration::from_millis(300)).await;
                        let result = image_from_url(&url).await;
                        drop(proxy.message(result));
                    }
                },
                move |state: &mut Self, message| {
                    let Some(status) = state.statuses.iter_mut().find(|it| it.code == code) else {
                        unreachable!("We never remove items from `statuses`")
                    };
                    status.image = match message {
                        Ok(image) => ImageState::Available(image),
                        Err(err) => ImageState::Error(err),
                    };
                },
            ))
        } else {
            None
        };
        let img = match &item.image {
            ImageState::Available(img) => {
                let attribution = prose("Copyright ©️ https://http.cat")
                    .line_break_mode(LineBreaking::Clip)
                    .text_alignment(TextAlign::End)
                    .background_color(BLACK.multiply_alpha(0.5))
                    .corner_radius(4.px())
                    .padding(Padding {
                        left: 4.px(),
                        right: 46.px(),
                        top: 34.px(),
                        bottom: 4.px(),
                    });
                let imgview = zstack((
                    image(img.clone()).fit(ObjectFit::FitWidth),
                    attribution.alignment(UnitPoint::TOP_RIGHT),
                ));
                OneOf3::A(imgview)
            }
            ImageState::Pending => OneOf::B(spinner().dims(80.px())),
            ImageState::Error(err) => {
                // the people deserve their cat.
                // It is vital that the cat explains what went wrong.
                let emojicat = label("😿").text_size(48.);
                let errorstring = prose(err.to_string())
                    .text_size(18.0)
                    .text_color(Color::from_rgb8(0x85, 0, 0))
                    .weight(FontWeight::BOLD);

                let view = flex_col((errorstring, emojicat))
                    .cross_axis_alignment(xilem::views::CrossAxisAlignment::Start)
                    .background_color(WHITE)
                    .padding(16.px())
                    .corner_radius(8.px());
                OneOf::C(view)
            }
        };
        fork(
            flex_col((prose(item.message.clone()), img)).width(Dim::Stretch),
            task,
        )
    }

    fn view(&mut self) -> impl WidgetView<Self> + use<> {
        virtual_scroll(self.statuses.len(), Self::virtual_item)
            .padding(Padding::horizontal(10.px()))
    }
}

/// Load the [`ImageData`] from the given url.
///
/// N.B. This is functionality shared with `http_cats`.
async fn image_from_url(url: &str) -> anyhow::Result<ImageData> {
    let response = reqwest::get(url).await?;
    let bytes = response.bytes().await?;
    let image = image::load_from_memory(&bytes)?.into_rgba8();
    let width = image.width();
    let height = image.height();
    let data = image.into_vec();
    Ok(ImageData {
        data: Blob::new(Arc::new(data)),
        format: ImageFormat::Rgba8,
        alpha_type: ImageAlphaType::Alpha,
        width,
        height,
    })
}

fn run(event_loop: EventLoopBuilder) -> Result<(), EventLoopError> {
    // We use rustls_pure for easier cross-compilation.
    // Most projects would likely use the default rustls backend.
    rustls_pure::provider()
        .install_default()
        .expect("Failed to install RustCrypto provider");

    let data = VirtualCats {
        statuses: Status::parse_file(),
    };

    let params = XilemAppParams::new(
        data,
        VirtualCats::view,
        WindowOptions::new("Virtualised HTTP cats")
            .with_min_inner_size(LogicalSize::new(200., 200.)),
    );

    XilemApp::run(params, event_loop)
}

impl Status {
    /// Parse the supported HTTP cats.
    fn parse_file() -> Vec<Self> {
        let mut lines = STATUS_CODES_CSV.lines();
        let first_line = lines.next();
        assert_eq!(first_line, Some("code,message"));
        lines.flat_map(Self::parse_single).collect()
    }

    fn parse_single(line: &'static str) -> Option<Self> {
        let (code, message) = line.split_once(',')?;
        Some(Self {
            code: code.parse().ok()?,
            message: format!("{}:", message.trim()).into(),
            image: ImageState::Pending,
        })
    }
}

/// The status codes supported by <https://http.cat>, used under the MIT license.
/// Full details can be found in `xilem/resources/data/http_cats_status/README.md` from
/// the workspace root.
const STATUS_CODES_CSV: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/resources/data/http_cats_status/status.csv",
));

// TODO: This example doesn't support Android because the virtual scroll component doesn't have gesture support.
fn main() -> Result<(), EventLoopError> {
    run(EventLoop::with_user_event())
}
