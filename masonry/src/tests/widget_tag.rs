// Copyright 2025 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use masonry_testing::{TestHarness, assert_debug_panics};

use crate::core::{CollectionWidget, Widget, WidgetTag};
use crate::theme::test_property_set;
use crate::widgets::{Flex, SizedBox};

#[test]
fn duplicate_widget_tag() {
    let tag = WidgetTag::named("hello");

    let target = SizedBox::empty().prepare().with_tag(tag);
    let parent = Flex::row().with_fixed(target).prepare();

    let mut harness = TestHarness::create(test_property_set(), parent);

    assert_debug_panics!(
        harness.edit_root_widget(|mut flex| {
            let new_child = SizedBox::empty().prepare().with_tag(tag);
            Flex::add_fixed(&mut flex, new_child);
        }),
        "already exists in the widget tree"
    );
}

#[test]
fn tag_garbage_collected_when_widget_removed() {
    let tag = WidgetTag::named("hello");

    let target = SizedBox::empty().prepare().with_tag(tag);
    let parent = Flex::row().with_fixed(target).prepare();

    let mut harness = TestHarness::create(test_property_set(), parent);
    let old_id = harness.get_widget(tag).id();

    harness.edit_root_widget(|mut flex| {
        Flex::remove(&mut flex, 0);
    });

    assert!(harness.render_root().get_widget_with_tag(tag).is_none());

    // We can create a new widget with the same tag without a collision.
    harness.edit_root_widget(|mut flex| {
        let new_child = SizedBox::empty().prepare().with_tag(tag);
        Flex::add_fixed(&mut flex, new_child);
    });

    let new_id = harness.get_widget(tag).id();
    assert_ne!(old_id, new_id);
}
