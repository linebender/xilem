// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

// After you edit the crate's doc comment, run this command, then check README.md for any missing links
// cargo rdme --workspace-project=xilem_testing

// TODO - Improve doc.

//! Headless runner for testing [Xilem](https://docs.rs/xilem/latest/) applications.
//!
//! See [`XilemHarness`] for details.

mod mock_proxy;
mod xilem_harness;

pub use xilem_harness::XilemHarness;

pub use masonry_testing as masonry;
