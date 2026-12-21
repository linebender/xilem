// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use masonry::app::RenderRoot;
use masonry::core::{ErasedAction, Handled, NewWidget, StyleProperty, Widget, WidgetId, WidgetTag};
use masonry::properties::types::CrossAxisAlignment;
use masonry::widgets::{Checkbox, CheckboxToggled, Flex, Label};

use crate::demo::{CONTENT_GAP, DemoPage, ShellTags, wrap_in_shell};

pub(crate) struct CheckboxDemo {
    shell: ShellTags,
    state_label: WidgetTag<Label>,
    checkbox: WidgetTag<Checkbox>,
}

impl CheckboxDemo {
    pub(crate) fn new(shell: ShellTags) -> Self {
        Self {
            shell,
            state_label: WidgetTag::unique(),
            checkbox: WidgetTag::unique(),
        }
    }
}

impl DemoPage for CheckboxDemo {
    fn name(&self) -> &'static str {
        "Checkbox"
    }

    fn shell_tags(&self) -> ShellTags {
        self.shell
    }

    fn build(&self) -> NewWidget<dyn Widget> {
        let checkbox = Checkbox::new(false, "Check me")
            .prepare()
            .with_tag(self.checkbox);

        let body = Flex::column()
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .with_fixed(
                Label::new("Checked: false")
                    .with_style(StyleProperty::FontSize(13.0))
                    .prepare()
                    .with_tag(self.state_label),
            )
            .with_fixed_spacer(CONTENT_GAP)
            .with_fixed(checkbox);

        wrap_in_shell(self.shell, body.prepare().erased())
    }

    fn on_action(
        &mut self,
        render_root: &mut RenderRoot,
        action: &ErasedAction,
        widget_id: WidgetId,
    ) -> Handled {
        let Some(toggled) = action.downcast_ref::<CheckboxToggled>() else {
            return Handled::No;
        };
        let checked = toggled.0;

        let checkbox_id = render_root.get_widget_with_tag(self.checkbox).unwrap().id();
        if widget_id != checkbox_id {
            return Handled::No;
        }

        render_root.edit_widget_with_tag(self.state_label, |mut label| {
            Label::set_text(&mut label, format!("Checked: {checked}"));
        });
        render_root.edit_widget_with_tag(self.checkbox, |mut checkbox| {
            Checkbox::set_checked(&mut checkbox, checked);
        });
        Handled::Yes
    }
}
