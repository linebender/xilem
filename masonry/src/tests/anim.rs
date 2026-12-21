// Copyright 2025 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use std::assert_matches;

use masonry_testing::{ModularWidget, Record, TestHarness, TestWidgetExt, assert_any, assert_none};

use crate::core::{Widget, WidgetTag};
use crate::theme::test_property_set;
use crate::widgets::SizedBox;

#[test]
fn needs_anim_flag() {
    let target_tag = WidgetTag::named("target");
    let parent_tag = WidgetTag::named("parent");
    let child = SizedBox::empty().record().prepare().with_tag(target_tag);
    let parent = ModularWidget::new_parent(child)
        .record()
        .prepare()
        .with_tag(parent_tag);
    let grandparent = ModularWidget::new_parent(parent).prepare();

    let mut harness = TestHarness::create(test_property_set(), grandparent);
    harness.flush_records_of(target_tag);
    harness.flush_records_of(parent_tag);

    harness.edit_widget(target_tag, |mut widget| {
        widget.ctx.request_anim_frame();
    });
    harness.animate_ms(42);

    let records = harness.take_records_of(target_tag);
    assert_any(records, |r| matches!(r, Record::AnimFrame(42_000_000)));

    let records = harness.take_records_of(parent_tag);
    assert_none(records, |r| matches!(r, Record::AnimFrame(_)));

    harness.animate_ms(42);

    // We didn't re-request an animation, so nothing should happen.
    assert_matches!(harness.take_records_of(parent_tag)[..], []);
}
