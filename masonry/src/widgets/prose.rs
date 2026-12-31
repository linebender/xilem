// Copyright 2018 the Xilem Authors and the Druid Authors
// SPDX-License-Identifier: Apache-2.0

use std::any::TypeId;

use accesskit::{Node, Role};
use include_doc_path::include_doc_path;
use masonry_core::core::{StyleProperty, UsesProperty};
use tracing::{Span, trace_span};

use crate::TextAlign;
use crate::core::{
    AccessCtx, AccessEvent, ChildrenIds, EventCtx, LayoutCtx, MeasureCtx, NewWidget, NoAction,
    PaintCtx, PointerEvent, PropertiesMut, PropertiesRef, RegisterCtx, TextEvent, Update,
    UpdateCtx, Widget, WidgetId, WidgetMut, WidgetPod,
};
use crate::imaging::Painter;
use crate::kurbo::{Axis, Point, Size};
use crate::layout::{LenReq, Length};
use crate::properties::{CaretColor, ContentColor, SelectionColor};
use crate::widgets::{InsertNewline, TextArea};

/// The prose widget displays immutable text which can be
/// selected within.
///
/// The text can also be copied from, but cannot be modified by the user.
/// Note that copying is not yet implemented.
///
/// At runtime, most properties of the text will be set using [`text_mut`](Self::text_mut).
/// This is because `Prose` largely serves as a wrapper around a [`TextArea`].
///
/// This should be used instead of [`Label`](super::Label) for immutable text,
/// as it enables users to copy/paste from the text.
///
/// This widget has no actions.
///
#[doc = concat!(
    "![Multiple lines with different alignments](",
    include_doc_path!("screenshots/prose_alignment_flex.png"),
    ")",
)]
pub struct Prose {
    text: WidgetPod<TextArea<false>>,

    /// Whether to clip the contained text.
    clip: bool,
}

// --- MARK: BUILDERS
impl Prose {
    /// Creates a new `Prose` with the given text.
    ///
    /// To use non-default text properties, use [`from_text_area`](Self::from_text_area) instead.
    pub fn new(text: &str) -> Self {
        Self::from_text_area(TextArea::new_immutable(text).prepare())
    }

    /// Creates a new `Prose` from a styled text area.
    pub fn from_text_area(text: NewWidget<TextArea<false>>) -> Self {
        Self {
            text: text.to_pod(),
            clip: false,
        }
    }

    /// Sets a style property for the new text area.
    ///
    /// See [`TextArea::with_style()`].
    pub fn with_style(mut self, property: impl Into<StyleProperty>) -> Self {
        self.text = self.text.map_widget(|area| area.with_style(property));
        self
    }

    /// Sets a style property for the new text area, returning the old value.
    ///
    /// See [`TextArea::try_with_style()`].
    pub fn try_with_style(
        mut self,
        property: impl Into<StyleProperty>,
    ) -> (Self, Option<StyleProperty>) {
        let mut old = None;
        self.text = self.text.map_widget(|area| {
            let (area, old2) = area.try_with_style(property);
            old = old2;
            area
        });
        (self, old)
    }

    /// Control [word wrapping](https://en.wikipedia.org/wiki/Line_wrap_and_word_wrap) for the new text area.
    ///
    /// See [`TextArea::with_word_wrap()`].
    pub fn with_word_wrap(mut self, wrap_words: bool) -> Self {
        self.text = self.text.map_widget(|area| area.with_word_wrap(wrap_words));
        self
    }

    /// Sets the [text alignment](https://en.wikipedia.org/wiki/Typographic_alignment) of the text.
    ///
    /// See [`TextArea::with_text_alignment()`].
    pub fn with_text_alignment(mut self, text_alignment: TextAlign) -> Self {
        self.text = self
            .text
            .map_widget(|area| area.with_text_alignment(text_alignment));
        self
    }

    /// Sets whether [hinting](https://en.wikipedia.org/wiki/Font_hinting) will be used for this text area.
    ///
    /// See [`TextArea::with_hint()`].
    pub fn with_hint(mut self, hint: bool) -> Self {
        self.text = self.text.map_widget(|area| area.with_hint(hint));
        self
    }

    /// Configures how this text area handles the user pressing Enter <kbd>↵</kbd>.
    ///
    /// See [`TextArea::with_insert_newline()`].
    pub fn with_insert_newline(mut self, insert_newline: InsertNewline) -> Self {
        self.text = self
            .text
            .map_widget(|area| area.with_insert_newline(insert_newline));
        self
    }

    /// Whether to clip the text to the available space.
    ///
    /// If this is set to true, it is recommended, but not required, that this
    /// wraps a text area with [word wrapping](TextArea::with_word_wrap) enabled.
    ///
    /// To modify this on active prose, use [`set_clip`](Self::set_clip).
    pub fn with_clip(mut self, clip: bool) -> Self {
        self.clip = clip;
        self
    }
}

// --- MARK: METHODS
impl Prose {
    /// Returns the `WidgetPod` of the underlying text area. Useful for getting its ID.
    // This is a bit of a hack, to work around `from_text_area_pod` not being
    // able to set padding.
    pub fn text_area_pod(&self) -> &WidgetPod<TextArea<false>> {
        &self.text
    }
}

// --- MARK: WIDGETMUT
impl Prose {
    /// Returns the underlying text area.
    ///
    /// Used to modify most properties of the text.
    pub fn text_mut<'t>(this: &'t mut WidgetMut<'_, Self>) -> WidgetMut<'t, TextArea<false>> {
        this.ctx.get_mut(&mut this.widget.text)
    }

    /// Whether to clip the text to the available space.
    ///
    /// If this is set to true, it is recommended, but not required, that this
    /// wraps a text area with [word wrapping](TextArea::set_word_wrap) enabled.
    ///
    /// The runtime equivalent of [`with_clip`](Self::with_clip).
    pub fn set_clip(this: &mut WidgetMut<'_, Self>, clip: bool) {
        this.widget.clip = clip;
        this.ctx.request_layout();
    }
}

impl UsesProperty<CaretColor> for Prose {}
impl UsesProperty<ContentColor> for Prose {}
impl UsesProperty<SelectionColor> for Prose {}

// --- MARK: IMPL WIDGET
impl Widget for Prose {
    type Action = NoAction;

    fn on_pointer_event(
        &mut self,
        _: &mut EventCtx<'_>,
        _props: &mut PropertiesMut<'_>,
        _: &PointerEvent,
    ) {
    }

    fn on_text_event(
        &mut self,
        ctx: &mut EventCtx<'_>,
        _props: &mut PropertiesMut<'_>,
        event: &TextEvent,
    ) {
        match event {
            TextEvent::WindowFocusChange(focused) => {
                if *focused {
                    ctx.remove_class("#unfocused");
                } else {
                    ctx.add_class("#unfocused");
                }
            }
            _ => {}
        }
    }

    fn on_access_event(
        &mut self,
        _ctx: &mut EventCtx<'_>,
        _props: &mut PropertiesMut<'_>,
        _event: &AccessEvent,
    ) {
    }

    fn register_children(&mut self, ctx: &mut RegisterCtx<'_>) {
        ctx.register_child(&mut self.text);
    }

    fn property_changed(&mut self, ctx: &mut UpdateCtx<'_>, property_type: TypeId) {
        // FIXME - Find more elegant way to propagate property to child.
        if property_type == TypeId::of::<CaretColor>() {
            ctx.mutate_self_later(|mut input| {
                let mut input = input.downcast::<Self>();
                let color = *input.get_prop::<CaretColor>();
                let mut text_area = Self::text_mut(&mut input);
                text_area.insert_prop(color);
            });
        } else if property_type == TypeId::of::<ContentColor>() {
            ctx.mutate_self_later(|mut input| {
                let mut input = input.downcast::<Self>();
                let color = *input.get_prop::<ContentColor>();
                let mut text_area = Self::text_mut(&mut input);
                text_area.insert_prop(color);
            });
        } else if property_type == TypeId::of::<SelectionColor>() {
            ctx.mutate_self_later(|mut input| {
                let mut input = input.downcast::<Self>();
                let color = *input.get_prop::<SelectionColor>();
                let mut text_area = Self::text_mut(&mut input);
                text_area.insert_prop(color);
            });
        }
    }

    fn update(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, event: &Update) {
        match event {
            Update::WidgetAdded => {
                // FIXME - Find more elegant way to propagate property to child.
                ctx.mutate_self_later(|mut input| {
                    let mut input = input.downcast::<Self>();
                    let color = *input.get_prop::<CaretColor>();
                    let mut text_area = Self::text_mut(&mut input);
                    text_area.insert_prop(color);
                });
                ctx.mutate_self_later(|mut input| {
                    let mut input = input.downcast::<Self>();
                    let color = *input.get_prop::<ContentColor>();
                    let mut text_area = Self::text_mut(&mut input);
                    text_area.insert_prop(color);
                });
                ctx.mutate_self_later(|mut input| {
                    let mut input = input.downcast::<Self>();
                    let color = *input.get_prop::<SelectionColor>();
                    let mut text_area = Self::text_mut(&mut input);
                    text_area.insert_prop(color);
                });
            }
            _ => {}
        }
    }

    fn measure(
        &mut self,
        ctx: &mut MeasureCtx<'_>,
        _props: &PropertiesRef<'_>,
        axis: Axis,
        _len_req: LenReq,
        cross_length: Option<Length>,
    ) -> Length {
        ctx.redirect_measurement(&mut self.text, axis, cross_length)
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, size: Size) {
        ctx.run_layout(&mut self.text, size);
        ctx.place_child(&mut self.text, Point::ORIGIN);
        ctx.derive_baselines(&self.text);

        if self.clip {
            let border_box = size.to_rect() + ctx.border_box_insets();
            ctx.set_clip_path(border_box);
        } else {
            ctx.clear_clip_path();
        }
    }

    fn paint(
        &mut self,
        _ctx: &mut PaintCtx<'_>,
        _props: &PropertiesRef<'_>,
        _painter: &mut Painter<'_>,
    ) {
        // All painting is handled by the child
    }

    fn accessibility_role(&self) -> Role {
        Role::GenericContainer
    }

    fn accessibility(
        &mut self,
        _ctx: &mut AccessCtx<'_>,
        _props: &PropertiesRef<'_>,
        _node: &mut Node,
    ) {
    }

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::from_slice(&[self.text.id()])
    }

    fn make_trace_span(&self, id: WidgetId) -> Span {
        trace_span!("Prose", id = id.trace())
    }

    fn get_debug_text(&self) -> Option<String> {
        self.clip.then(|| "(clip)".into())
    }
}

// --- MARK: TESTS
// TODO - Add more tests
#[cfg(test)]
mod tests {
    use super::*;
    use crate::TextAlign;
    use crate::core::PropertySet;
    use crate::layout::AsUnit;
    use crate::parley::StyleProperty;
    use crate::properties::Gap;
    use crate::properties::types::CrossAxisAlignment;
    use crate::testing::{TestHarness, assert_render_snapshot};
    use crate::theme::{ACCENT_COLOR, test_property_set};
    use crate::util::Duration;
    use crate::widgets::{Flex, SizedBox, TextArea};

    #[test]
    /// A wrapping prose's text alignment should be respected, regardless of
    /// its parent's text alignment.
    fn prose_clipping() {
        let prose = Prose::from_text_area(
            TextArea::new_immutable("Truncated text - you should not see this")
                .with_style(StyleProperty::FontSize(14.0))
                .with_word_wrap(false)
                .prepare(),
        )
        .with_clip(true)
        .prepare();

        let root_widget = Flex::row()
            .with_fixed(SizedBox::new(prose).width(60.px()).prepare())
            .prepare();

        let mut harness =
            TestHarness::create_with_size(test_property_set(), root_widget, (200, 40));

        assert_render_snapshot!(harness, "prose_clipping");
    }

    #[test]
    /// A wrapping prose's alignment should be respected, regardless of
    /// its parent's alignment.
    fn prose_alignment_flex() {
        fn base_prose(text_alignment: TextAlign) -> Prose {
            // Trailing whitespace is displayed when laying out prose.
            Prose::from_text_area(
                TextArea::new_immutable("Hello  ")
                    .with_style(StyleProperty::FontSize(14.0))
                    .with_text_alignment(text_alignment)
                    .with_word_wrap(true)
                    .prepare(),
            )
        }
        let prose1 = base_prose(TextAlign::Start);
        let prose2 = base_prose(TextAlign::Center);
        let prose3 = base_prose(TextAlign::End);
        let prose4 = base_prose(TextAlign::Start);
        let prose5 = base_prose(TextAlign::Center);
        let prose6 = base_prose(TextAlign::End);
        let flex = Flex::column()
            .with(prose1.prepare(), CrossAxisAlignment::Start)
            .with(prose2.prepare(), CrossAxisAlignment::Start)
            .with(prose3.prepare(), CrossAxisAlignment::Start)
            .with(prose4.prepare(), CrossAxisAlignment::Center)
            .with(prose5.prepare(), CrossAxisAlignment::Center)
            .with(prose6.prepare(), CrossAxisAlignment::Center);
        let flex = flex.prepare().with_props(PropertySet::one(Gap::ZERO));

        let mut harness = TestHarness::create_with_size(test_property_set(), flex, (200, 120));

        assert_render_snapshot!(harness, "prose_alignment_flex");
    }

    #[test]
    fn prose_outline() {
        let prose = Prose::new("TextInput contents").prepare();
        let mut harness = TestHarness::create_with_size(test_property_set(), prose, (150, 40));

        assert_render_snapshot!(harness, "prose_outline");

        let mut text_area_id = None;
        harness.edit_root_widget(|mut prose| {
            let mut prose = Prose::text_mut(&mut prose);
            text_area_id = Some(prose.ctx.widget_id());

            TextArea::select_text(&mut prose, "contents");
        });
        let text_area_tag = harness.make_dyn_tag_for_widget(text_area_id.unwrap());
        harness.focus_on(text_area_tag);

        assert_render_snapshot!(harness, "prose_selection");

        harness.process_text_event(TextEvent::WindowFocusChange(false));

        assert_render_snapshot!(harness, "prose_selection_unfocused");

        harness.process_text_event(TextEvent::WindowFocusChange(true));
        harness.advance_time(Duration::from_millis(500));

        assert_render_snapshot!(harness, "prose_cursor_blink");
    }

    #[test]
    fn edit_text() {
        let image_1 = {
            let prose = Prose::new("The quick brown fox jumps over the lazy dog")
                .prepare()
                .with_props(PropertySet::new().with(ContentColor::new(ACCENT_COLOR)));

            let mut harness = TestHarness::create_with_size(test_property_set(), prose, (50, 50));

            harness.render()
        };

        let image_2 = {
            let prose = Prose::new("Hello world").prepare();

            let mut harness = TestHarness::create_with_size(test_property_set(), prose, (50, 50));

            harness.edit_root_widget(|mut prose| {
                prose.insert_prop(ContentColor::new(ACCENT_COLOR));
                TextArea::reset_text(
                    &mut Prose::text_mut(&mut prose),
                    "The quick brown fox jumps over the lazy dog",
                );
            });

            harness.render()
        };

        // We don't use assert_eq because we don't want rich assert
        assert!(image_1 == image_2);
    }
}
