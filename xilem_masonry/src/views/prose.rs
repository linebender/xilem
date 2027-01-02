// Copyright 2024 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use std::marker::PhantomData;

use masonry::core::{ArcStr, NewWidget, PropertySet, StyleProperty};
use masonry::parley::{FontFamily, FontFamilyName, FontWeight, GenericFamily, LineHeight};
use masonry::peniko::Color;
use masonry::properties::{ContentColor, LineBreaking};
use masonry::{TextAlign, widgets};

use crate::core::{MessageCtx, MessageResult, Mut, View, ViewMarker};
use crate::{Pod, ViewCtx, WidgetView};

// TODO - Remove State, Action params

/// A view which displays selectable text.
pub fn prose<State: 'static, Action: 'static>(content: impl Into<ArcStr>) -> Prose<State, Action> {
    Prose {
        content: content.into(),
        text_color: None,
        text_alignment: TextAlign::default(),
        text_size: masonry::theme::TEXT_SIZE_NORMAL,
        weight: FontWeight::NORMAL,
        line_height: LineHeight::default(),
        letter_spacing: 0.0,
        word_spacing: 0.0,
        enable_hinting: true,
        line_break_mode: LineBreaking::WordWrap,
        font: FontFamily::Single(FontFamilyName::Generic(GenericFamily::SystemUi)),
        phantom: PhantomData,
    }
    .check_impl_widget_view()
}

/// A version of [`prose`] suitable for including in the same line
/// as other content.
///
/// Note that setting [`text_alignment`](Prose::text_alignment) on the result
/// will be meaningless.
#[doc(alias = "span")]
pub fn inline_prose<State: 'static, Action: 'static>(
    content: impl Into<ArcStr>,
) -> Prose<State, Action> {
    prose(content).line_break_mode(LineBreaking::Overflow)
}

/// The [`View`] created by [`prose`] or [`inline_prose`].
#[must_use = "View values do nothing unless provided to Xilem."]
pub struct Prose<State, Action> {
    content: ArcStr,

    text_color: Option<Color>,
    text_alignment: TextAlign,
    text_size: f32,
    weight: FontWeight,
    line_height: LineHeight,
    letter_spacing: f32,
    word_spacing: f32,
    enable_hinting: bool,
    line_break_mode: LineBreaking,
    font: FontFamily<'static>,
    phantom: PhantomData<fn(State) -> Action>,
    // TODO: disabled: bool,
}

impl<State, Action> Prose<State, Action> {
    /// Set the text's color.
    ///
    /// This overwrites the default `ContentColor` property for the inner `TextArea` widget.
    pub fn text_color(mut self, color: Color) -> Self {
        self.text_color = Some(color);
        self
    }

    /// Set the [text alignment](https://en.wikipedia.org/wiki/Typographic_alignment) of the text.
    pub fn text_alignment(mut self, text_alignment: TextAlign) -> Self {
        self.text_alignment = text_alignment;
        self
    }

    /// Set the font size of the text.
    #[doc(alias = "font_size")]
    pub fn text_size(mut self, text_size: f32) -> Self {
        self.text_size = text_size;
        self
    }

    /// Sets font weight.
    pub fn weight(mut self, weight: FontWeight) -> Self {
        self.weight = weight;
        self
    }

    /// Sets line height.
    pub fn line_height(mut self, line_height: LineHeight) -> Self {
        self.line_height = line_height;
        self
    }

    /// Sets font tracking width.
    #[doc(alias = "tracking")]
    pub fn letter_spacing(mut self, letter_spacing: f32) -> Self {
        self.letter_spacing = letter_spacing;
        self
    }

    /// Sets word spacing width.
    pub fn word_spacing(mut self, word_spacing: f32) -> Self {
        self.word_spacing = word_spacing;
        self
    }

    /// Sets whether [hinting](https://en.wikipedia.org/wiki/Font_hinting) will be used for this label.
    pub fn enable_hinting(mut self, enable_hinting: bool) -> Self {
        self.enable_hinting = enable_hinting;
        self
    }

    /// Set how the text is broken when the content is too wide for its container.
    pub fn line_break_mode(mut self, line_break_mode: LineBreaking) -> Self {
        self.line_break_mode = line_break_mode;
        self
    }

    /// Set the [font family](FontFamily) this label will use.
    ///
    /// A font family allows for providing fallbacks. If there is no matching font
    /// for a character, a system font will be used (if the system fonts are enabled).
    pub fn font(mut self, font: impl Into<FontFamily<'static>>) -> Self {
        self.font = font.into();
        self
    }
}

fn line_break_clips(linebreaking: LineBreaking) -> bool {
    matches!(linebreaking, LineBreaking::Clip | LineBreaking::WordWrap)
}

impl<State, Action> ViewMarker for Prose<State, Action> {}
impl<State: 'static, Action: 'static> View<State, Action, ViewCtx> for Prose<State, Action> {
    type Element = Pod<widgets::Prose>;
    type ViewState = ();

    fn build(&self, ctx: &mut ViewCtx, _: &mut State) -> (Self::Element, Self::ViewState) {
        let text_area = widgets::TextArea::new_immutable(&self.content)
            .with_text_alignment(self.text_alignment)
            .with_style(StyleProperty::FontSize(self.text_size))
            .with_style(StyleProperty::FontWeight(self.weight))
            .with_style(StyleProperty::LineHeight(self.line_height))
            .with_style(StyleProperty::LetterSpacing(self.letter_spacing))
            .with_style(StyleProperty::WordSpacing(self.word_spacing))
            .with_hint(self.enable_hinting)
            .with_word_wrap(self.line_break_mode == LineBreaking::WordWrap)
            .with_style(StyleProperty::FontFamily(self.font.clone()));

        // TODO - Replace this with properties on the Prose view
        // once we implement property inheritance or something like it.
        let mut props = PropertySet::new();
        if let Some(color) = self.text_color {
            props.insert(ContentColor { color });
        }
        let text_area = NewWidget::new(text_area).with_props(props);

        let pod = ctx.create_pod(
            widgets::Prose::from_text_area(text_area)
                .with_clip(line_break_clips(self.line_break_mode)),
        );
        (pod, ())
    }

    fn rebuild(
        &self,
        prev: &Self,
        (): &mut Self::ViewState,
        _ctx: &mut ViewCtx,
        mut element: Mut<'_, Self::Element>,
        _: &mut State,
    ) {
        let mut text_area = widgets::Prose::text_mut(&mut element);

        if prev.content != self.content {
            widgets::TextArea::reset_text(&mut text_area, &self.content);
        }

        // TODO - Replace this with properties on the Prose view
        if self.text_color != prev.text_color {
            if let Some(color) = self.text_color {
                text_area.insert_prop(ContentColor { color });
            } else {
                text_area.remove_prop::<ContentColor>();
            }
        }

        if prev.text_alignment != self.text_alignment {
            widgets::TextArea::set_text_alignment(&mut text_area, self.text_alignment);
        }
        if prev.text_size != self.text_size {
            widgets::TextArea::insert_style(
                &mut text_area,
                StyleProperty::FontSize(self.text_size),
            );
        }
        if prev.weight != self.weight {
            widgets::TextArea::insert_style(&mut text_area, StyleProperty::FontWeight(self.weight));
        }
        if prev.line_height != self.line_height {
            widgets::TextArea::insert_style(
                &mut text_area,
                StyleProperty::LineHeight(self.line_height),
            );
        }
        if prev.letter_spacing != self.letter_spacing {
            widgets::TextArea::insert_style(
                &mut text_area,
                StyleProperty::LetterSpacing(self.letter_spacing),
            );
        }
        if prev.word_spacing != self.word_spacing {
            widgets::TextArea::insert_style(
                &mut text_area,
                StyleProperty::WordSpacing(self.word_spacing),
            );
        }
        if prev.enable_hinting != self.enable_hinting {
            widgets::TextArea::set_hint(&mut text_area, self.enable_hinting);
        }
        if prev.font != self.font {
            widgets::TextArea::insert_style(
                &mut text_area,
                StyleProperty::FontFamily(self.font.clone()),
            );
        }
        if prev.line_break_mode != self.line_break_mode {
            widgets::TextArea::set_word_wrap(
                &mut text_area,
                self.line_break_mode == LineBreaking::WordWrap,
            );
            drop(text_area);
            widgets::Prose::set_clip(&mut element, line_break_clips(self.line_break_mode));
        }
    }

    fn teardown(&self, (): &mut Self::ViewState, _: &mut ViewCtx, _: Mut<'_, Self::Element>) {}

    fn message(
        &self,
        _view_state: &mut Self::ViewState,
        message: &mut MessageCtx,
        _element: Mut<'_, Self::Element>,
        _app_state: &mut State,
    ) -> MessageResult<Action> {
        tracing::error!(
            ?message,
            "Message arrived in Prose::message, but Prose doesn't consume any messages, this is a bug"
        );
        MessageResult::Stale
    }
}
