// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use masonry::app::RenderRoot;
use masonry::core::{ErasedAction, Handled, NewWidget, StyleProperty, Widget, WidgetId, WidgetTag};
use masonry::properties::types::CrossAxisAlignment;
use masonry::widgets::{Flex, Label, RadioButton, RadioButtonSelected, RadioGroup};

use crate::demo::{CONTENT_GAP, DemoPage, ShellTags, wrap_in_shell};

pub(crate) struct RadioButtonsDemo {
    shell: ShellTags,
    state_label: WidgetTag<Label>,
}

impl RadioButtonsDemo {
    pub(crate) fn new(shell: ShellTags) -> Self {
        Self {
            shell,
            state_label: WidgetTag::unique(),
        }
    }
}

impl DemoPage for RadioButtonsDemo {
    fn name(&self) -> &'static str {
        "Radio buttons"
    }

    fn shell_tags(&self) -> ShellTags {
        self.shell
    }

    fn build(&self) -> NewWidget<dyn Widget> {
        let buttons = Flex::column()
            .cross_axis_alignment(CrossAxisAlignment::Center)
            .with_fixed(RadioButton::new(false, "Monday").prepare())
            .with_fixed(RadioButton::new(false, "Tuesday").prepare())
            .with_fixed(RadioButton::new(false, "Wednesday").prepare())
            .with_fixed(RadioButton::new(false, "Thursday").prepare())
            .with_fixed(RadioButton::new(false, "Friday").prepare())
            .with_fixed(RadioButton::new(false, "Saturday").prepare())
            .with_fixed(RadioButton::new(false, "Other Saturday").prepare());
        let group = RadioGroup::new(buttons.prepare());

        let body = Flex::column()
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .with_fixed(
                Label::new("No button selected")
                    .with_style(StyleProperty::FontSize(13.0))
                    .prepare()
                    .with_tag(self.state_label),
            )
            .with_fixed_spacer(CONTENT_GAP)
            .with_fixed(group.prepare());

        wrap_in_shell(self.shell, body.prepare().erased())
    }

    fn on_action(
        &mut self,
        render_root: &mut RenderRoot,
        action: &ErasedAction,
        widget_id: WidgetId,
    ) -> Handled {
        if !action.is::<RadioButtonSelected>() {
            return Handled::No;
        }

        let selected_text = render_root.edit_widget(widget_id, |mut button| {
            let mut button = button.downcast::<RadioButton>();
            let label = RadioButton::label_mut(&mut button);
            label.widget.text().clone()
        });

        render_root.edit_widget_with_tag(self.state_label, move |mut label| {
            Label::set_text(&mut label, format!("Selected: {selected_text}"));
        });
        Handled::Yes
    }
}
