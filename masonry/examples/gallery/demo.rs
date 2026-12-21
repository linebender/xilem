// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use masonry::app::RenderRoot;
use masonry::core::{ErasedAction, Handled, NewWidget, Widget, WidgetId, WidgetTag};
use masonry::layout::Length;
use masonry::properties::types::CrossAxisAlignment;
use masonry::widgets::{Button, Checkbox, Flex, SizedBox};

pub(crate) const CONTENT_GAP: Length = Length::const_px(10.0);
pub(crate) const SIDEBAR_GAP: Length = Length::const_px(2.0);

#[derive(Clone, Copy)]
pub(crate) struct ShellTags {
    pub disabled_toggle: WidgetTag<Checkbox>,
    pub content_wrapper: WidgetTag<SizedBox>,
}

pub(crate) trait DemoPage {
    fn name(&self) -> &'static str;
    fn shell_tags(&self) -> ShellTags;
    fn build(&self) -> NewWidget<dyn Widget>;

    fn on_selected(&mut self, _render_root: &mut RenderRoot) {}

    fn on_action(
        &mut self,
        render_root: &mut RenderRoot,
        action: &ErasedAction,
        widget_id: WidgetId,
    ) -> Handled {
        #![expect(unused_variables, reason = "Default impl")]
        Handled::No
    }
}

pub(crate) fn wrap_in_shell(
    shell: ShellTags,
    body: NewWidget<dyn Widget>,
) -> NewWidget<dyn Widget> {
    let disabled_toggle = Checkbox::new(false, "Disabled")
        .prepare()
        .with_tag(shell.disabled_toggle);

    let header = Flex::row()
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .with_fixed(disabled_toggle);

    let content = SizedBox::new(body)
        .prepare()
        .with_tag(shell.content_wrapper);

    Flex::column()
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .with_fixed(header.prepare())
        .with_fixed_spacer(CONTENT_GAP)
        .with(content, 1.0)
        .prepare()
        .erased()
}

pub(crate) fn new_demo_shell_tags() -> ShellTags {
    ShellTags {
        disabled_toggle: WidgetTag::unique(),
        content_wrapper: WidgetTag::unique(),
    }
}

pub(crate) fn build_sidebar_button(
    tag: WidgetTag<Button>,
    name: &'static str,
) -> NewWidget<Button> {
    Button::with_text(name).prepare().with_tag(tag)
}
