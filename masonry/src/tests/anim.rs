// Copyright 2025 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use std::assert_matches;

use masonry_testing::{ModularWidget, Record, TestHarness, TestWidgetExt, assert_any, assert_none};

use crate::core::{Update, Widget, WidgetTag};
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

    harness.edit_widget(parent_tag, |mut widget| {
        widget
            .ctx
            .set_stashed(&mut widget.widget.inner_mut().state, true);
    });
    harness.edit_widget(target_tag, |mut widget| {
        widget.ctx.request_anim_frame();
    });

    harness.animate_ms(42);
    // The target is stashed, so nothing should happen.
    assert_matches!(harness.take_records_of(parent_tag)[..], []);
    assert_matches!(
        harness.take_records_of(target_tag)[..],
        [Record::Update(Update::StashedChanged(true))]
    );

    harness.edit_widget(parent_tag, |mut widget| {
        widget
            .ctx
            .set_stashed(&mut widget.widget.inner_mut().state, false);
    });

    harness.animate_ms(42);

    // The target is unstashed, so its pending animation frame should be delivered.
    let records = harness.take_records_of(target_tag);
    let stash_pos = records
        .iter()
        .position(|r| matches!(r, Record::Update(Update::StashedChanged(false))));
    let anim_pos = records
        .iter()
        .position(|r| matches!(r, Record::AnimFrame(42_000_000)));
    assert_matches!(
        (stash_pos, anim_pos), (Some(s), Some(a)) if s < a,
        "Updates to the stashed state should be delivered before the animation frame"
    );

    let records = harness.take_records_of(parent_tag);
    assert_none(records, |r| matches!(r, Record::AnimFrame(_)));
}
