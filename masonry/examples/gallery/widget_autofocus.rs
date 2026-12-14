// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

//! Shows two ways of setting text focus from code.
//!
//! - `NewWidget::with_auto_focus`: the text field on page 0 gets focused every time it appears,
//!   i.e. when it is added or un-stashed. `set_auto_focus` toggles the autofocus behaviour at runtime.
//! - `focus_subtree`: a one way masonry command. Sent here when a checkbox gets checked.

use masonry::app::RenderRoot;
use masonry::core::{
    CollectionWidget, ErasedAction, Handled, NewWidget, Widget, WidgetId, WidgetTag,
};
use masonry::properties::types::CrossAxisAlignment;
use masonry::widgets::{
    Button, ButtonPress, Checkbox, CheckboxToggled, Divider, Flex, IndexedStack, Label, TextInput,
};

use crate::demo::{CONTENT_GAP, DemoPage, ShellTags, wrap_in_shell};

pub(crate) struct AutofocusDemo {
    shell: ShellTags,
    tab_0: WidgetTag<Button>,
    tab_1: WidgetTag<Button>,
    pages: WidgetTag<IndexedStack>,
    name_input: WidgetTag<TextInput>,
    notes: WidgetTag<Flex>,
    auto_focus: WidgetTag<Checkbox>,
    focus_note: WidgetTag<Checkbox>,
    focus_tab_1: WidgetTag<Checkbox>,
}

impl AutofocusDemo {
    pub(crate) fn new(shell: ShellTags) -> Self {
        Self {
            shell,
            tab_0: WidgetTag::unique(),
            tab_1: WidgetTag::unique(),
            pages: WidgetTag::unique(),
            name_input: WidgetTag::unique(),
            notes: WidgetTag::unique(),
            auto_focus: WidgetTag::unique(),
            focus_note: WidgetTag::unique(),
            focus_tab_1: WidgetTag::unique(),
        }
    }
}

impl DemoPage for AutofocusDemo {
    fn name(&self) -> &'static str {
        "Widget Autofocus"
    }

    fn shell_tags(&self) -> ShellTags {
        self.shell
    }

    fn build(&self) -> NewWidget<dyn Widget> {
        let tab_0 = NewWidget::new(Button::with_text("Tab 0")).with_tag(self.tab_0);
        let tab_1 = NewWidget::new(Button::with_text("Tab 1")).with_tag(self.tab_1);
        let auto_focus = NewWidget::new(Checkbox::new(true, "autofocus on appear of page 0"))
            .with_tag(self.auto_focus);
        let focus_note =
            NewWidget::new(Checkbox::new(false, "focus first text input when checked"))
                .with_tag(self.focus_note);
        let focus_tab_1 =
            NewWidget::new(Checkbox::new(false, "focus \"Tab 1\" button when checked"))
                .with_tag(self.focus_tab_1);

        // Gets focused each time it appears, i.e. when page 0 is shown.
        let name_input = NewWidget::new(TextInput::new("Masonry is beautiful. Xilem is powerful."))
            .with_tag(self.name_input)
            .with_auto_focus(true); // <- This is what this demo is all about.

        // The first widget in tree order gets focused. The second must be ignored.
        let notes = Flex::column()
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .with_fixed(TextInput::new("").prepare())
            .with_fixed(TextInput::new("Should be ignored.").prepare());

        let controls = Flex::row()
            .with_fixed(tab_0)
            .with_fixed_spacer(CONTENT_GAP)
            .with_fixed(tab_1)
            .with_fixed_spacer(CONTENT_GAP)
            .with_fixed(auto_focus);

        let page_0 = Flex::column()
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .with_fixed(Label::new("This is page 0.").prepare())
            .with_fixed_spacer(CONTENT_GAP)
            .with_fixed(name_input);

        let page_1 = Flex::column()
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .with_fixed(Label::new("This is page 1.").prepare())
            .with_fixed_spacer(CONTENT_GAP)
            .with_fixed(Label::new("Cycling is fun.").prepare());

        let pages = IndexedStack::new()
            .with(page_0.prepare())
            .with(page_1.prepare());

        let body = Flex::column()
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .with_fixed(
                Label::new("auto_focus: switch to Tab 0 and its field gets focused when shown")
                    .prepare(),
            )
            .with_fixed_spacer(CONTENT_GAP)
            .with_fixed(controls.prepare())
            .with_fixed_spacer(CONTENT_GAP)
            .with_fixed(Divider::horizontal().prepare())
            .with_fixed_spacer(CONTENT_GAP)
            .with_fixed(NewWidget::new(pages).with_tag(self.pages))
            .with_fixed_spacer(CONTENT_GAP)
            .with_fixed(Divider::horizontal().prepare())
            .with_fixed_spacer(CONTENT_GAP)
            .with_fixed(
                Label::new("focus_subtree: checking a box focuses, unchecking does nothing")
                    .prepare(),
            )
            .with_fixed_spacer(CONTENT_GAP)
            .with_fixed(NewWidget::new(notes).with_tag(self.notes))
            .with_fixed_spacer(CONTENT_GAP)
            .with_fixed(focus_note)
            .with_fixed_spacer(CONTENT_GAP)
            .with_fixed(focus_tab_1);

        wrap_in_shell(self.shell, NewWidget::new(body).erased())
    }

    fn on_action(
        &mut self,
        render_root: &mut RenderRoot,
        action: &ErasedAction,
        widget_id: WidgetId,
    ) -> Handled {
        if action.is::<ButtonPress>() {
            let id = |tag: WidgetTag<Button>| render_root.get_widget_with_tag(tag).unwrap().id();
            let tabs = [id(self.tab_0), id(self.tab_1)];
            let Some(page) = tabs.iter().position(|tab| *tab == widget_id) else {
                return Handled::No;
            };
            render_root.edit_widget_with_tag(self.pages, |mut pages| {
                IndexedStack::set_active_child(&mut pages, page);
            });
            return Handled::Yes;
        }

        let Some(&CheckboxToggled(checked)) = action.downcast_ref() else {
            return Handled::No;
        };
        let id = |tag: WidgetTag<Checkbox>| render_root.get_widget_with_tag(tag).unwrap().id();
        let auto_focus = id(self.auto_focus);
        let focus_note = id(self.focus_note);
        let focus_tab_1 = id(self.focus_tab_1);
        if ![auto_focus, focus_note, focus_tab_1].contains(&widget_id) {
            return Handled::No;
        }

        render_root.edit_widget(widget_id, |mut checkbox| {
            Checkbox::set_checked(&mut checkbox.downcast(), checked);
        });

        if widget_id == auto_focus {
            // Takes effect the next time the input appears.
            render_root.edit_widget_with_tag(self.name_input, |mut input| {
                input.ctx.set_auto_focus(checked);
            });
        } else if checked && widget_id == focus_note {
            // Both inputs request focus. Only the first one gets focused.
            render_root.edit_widget_with_tag(self.notes, |mut notes| {
                Flex::get_mut(&mut notes, 0).ctx.focus_subtree();
                Flex::get_mut(&mut notes, 1).ctx.focus_subtree(); // <- Should be ignored!
            });
        } else if checked && widget_id == focus_tab_1 {
            render_root.edit_widget_with_tag(self.tab_1, |mut button| {
                button.ctx.focus_subtree();
            });
        }
        Handled::Yes
    }
}
