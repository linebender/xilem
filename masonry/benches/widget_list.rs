// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

#![expect(missing_docs, reason = "Bench crate")]

use divan::Bencher;
use masonry::core::{CollectionWidget, Widget};
use masonry::theme::default_property_set;
use masonry::widgets::{Flex, FlexParams, Label, Prose};
use masonry_testing::{TestHarness, TestHarnessParams};

// TODO - Improve performance and add tests for 100_000 children.

// FIXME - This hacky is a workaround for divan not telling us
// when it's in a test vs a benchmark.
// This function uses roughly the same criteria that divan uses to determine
// whether it's running in a test.
//
// If this function returns true, the current execution is a test and
// should skip large runs.
//
// See https://github.com/nvzqz/divan/issues/92
fn is_test() -> bool {
    if std::env::args_os().any(|arg| arg.to_string_lossy().find("--test").is_some()) {
        return true;
    }
    if !std::env::args_os().any(|arg| arg.to_string_lossy().find("--bench").is_some()) {
        return true;
    }
    false
}

#[divan::bench(args = [100, 1_000, 10_000])]
fn widget_list_create(bencher: Bencher<'_, '_>, mut children: u64) {
    if is_test() {
        children = 10;
    }
    let bencher = bencher.with_inputs(|| {
        let root_widget = Flex::column().prepare();
        TestHarness::create_with(
            default_property_set(),
            root_widget,
            TestHarnessParams::default(),
        )
    });

    bencher.bench_refs(|harness| {
        harness.edit_root_widget(|mut root| {
            for _ in 0..children {
                Flex::add(
                    &mut root,
                    Label::new("Hello").prepare(),
                    FlexParams::default(),
                );
            }
        });
    });
}

// TODO - `args = 100_000` panics.
#[divan::bench(args = [100, 1_000, 10_000])]
fn widget_list_paint(bencher: Bencher<'_, '_>, mut children: u64) {
    if is_test() {
        children = 10;
    }
    let bencher = bencher.with_inputs(|| {
        let root_widget = Flex::column().prepare();
        let mut harness = TestHarness::create_with(
            default_property_set(),
            root_widget,
            TestHarnessParams::default(),
        );

        harness.edit_root_widget(|mut root| {
            for _ in 0..children {
                Flex::add(
                    &mut root,
                    Label::new("Hello").prepare(),
                    FlexParams::default(),
                );
            }
        });

        // Set up a wgpu context before benching
        // Fill the paint cache.
        let _ = harness.render();

        harness
    });

    bencher.bench_refs(|harness| {
        let _ = harness.render();
    });
}

#[divan::bench(args = [100, 1_000, 10_000])]
fn widget_list_paint_clipped(bencher: Bencher<'_, '_>, mut children: u64) {
    if is_test() {
        children = 10;
    }
    let bencher = bencher.with_inputs(|| {
        let root_widget = Flex::column().prepare();
        let mut harness = TestHarness::create_with(
            default_property_set(),
            root_widget,
            TestHarnessParams::default(),
        );

        harness.edit_root_widget(|mut root| {
            for _ in 0..children {
                Flex::add(
                    &mut root,
                    Prose::new("Hello").with_clip(true).prepare(),
                    FlexParams::default(),
                );
            }
        });

        // Set up a wgpu context before benching
        // Fill the paint cache.
        let _ = harness.render();

        harness
    });

    bencher.bench_refs(|harness| {
        let _ = harness.render();
    });
}

// ---

fn main() {
    // Run registered benchmarks.
    divan::main();
}
