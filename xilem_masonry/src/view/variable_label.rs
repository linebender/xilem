// Copyright 2024 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use masonry::core::ArcStr;
use masonry::parley::FontFamily;
use masonry::parley::style::FontWeight;
use masonry::properties::Dimensions;
use masonry::widgets;

use crate::core::{MessageCtx, MessageResult, Mut, View, ViewId, ViewMarker, ViewPathTracker};
use crate::view::{Label, label};
use crate::{Pod, TextAlign, ViewCtx, WidgetView};

/// A view for displaying non-editable text, with a variable [weight](masonry::parley::style::FontWeight).
pub fn variable_label(text: impl Into<ArcStr>) -> VariableLabel {
    WidgetView::<()>::check_impl_widget_view(VariableLabel {
        label: label(text),
        target_weight: FontWeight::NORMAL,
        over_millis: 0.,
    })
}

/// The [`View`] created by [`variable_label`].
#[must_use = "View values do nothing unless provided to Xilem."]
pub struct VariableLabel {
    label: Label,
    target_weight: FontWeight,
    over_millis: f32,
}

impl VariableLabel {
    /// Set the weight this label will target.
    ///
    /// If this change is animated, it will occur over `over_millis` milliseconds.
    /// Note that this will also be used as the initial font weight when the label is
    /// first created.
    ///
    /// Note that updating `over_millis` without changing `weight` will *not* change
    /// the length of time the weight change occurs over.
    ///
    /// `over_millis` should be non-negative.
    /// `weight` should be within the valid range for font weights.
    ///
    /// # Panics
    ///
    /// If `weight` is non-finite.
    pub fn target_weight(mut self, weight: f32, over_millis: f32) -> Self {
        assert!(weight.is_finite(), "Invalid target weight {weight}.");
        self.target_weight = FontWeight::new(weight);
        self.over_millis = over_millis;
        self
    }

    /// Set the [font family](FontFamily) this label will use.
    ///
    /// A font family allows for providing fallbacks. If there is no matching font
    /// for a character, a system font will be used (if the system fonts are enabled).
    ///
    /// This should be a font family with variable font support,
    /// although non-variable fonts will work, just without the smooth animation support.
    pub fn font(mut self, font: impl Into<FontFamily<'static>>) -> Self {
        self.label = self.label.font(font);
        self
    }

    /// Set the [text alignment](https://en.wikipedia.org/wiki/Typographic_alignment) of the text.
    pub fn text_alignment(mut self, text_alignment: TextAlign) -> Self {
        self.label = self.label.text_alignment(text_alignment);
        self
    }

    /// Set the font size of the text.
    #[doc(alias = "font_size")]
    pub fn text_size(mut self, text_size: f32) -> Self {
        self.label = self.label.text_size(text_size);
        self
    }
}

impl ViewMarker for VariableLabel {}
impl<State: 'static, Action> View<State, Action, ViewCtx> for VariableLabel {
    type Element = Pod<widgets::VariableLabel>;
    type ViewState = ();

    fn build(&self, ctx: &mut ViewCtx, app_state: &mut State) -> (Self::Element, Self::ViewState) {
        let (label, ()) = ctx.with_id(ViewId::new(0), |ctx| {
            View::<State, Action, _>::build(&self.label, ctx, app_state)
        });
        let widget = widgets::VariableLabel::from_label(label.new_widget)
            .with_initial_weight(self.target_weight.value());
        let widget_pod = Pod::new_with_props(widget, Dimensions::MAX);
        (widget_pod, ())
    }

    fn rebuild(
        &self,
        prev: &Self,
        (): &mut Self::ViewState,
        ctx: &mut ViewCtx,
        mut element: Mut<'_, Self::Element>,
        app_state: &mut State,
    ) {
        ctx.with_id(ViewId::new(0), |ctx| {
            View::<State, Action, _>::rebuild(
                &self.label,
                &prev.label,
                &mut (),
                ctx,
                widgets::VariableLabel::label_mut(&mut element),
                app_state,
            );
        });

        if prev.target_weight != self.target_weight {
            widgets::VariableLabel::set_target_weight(
                &mut element,
                self.target_weight.value(),
                self.over_millis,
            );
        }
    }

    fn teardown(
        &self,
        (): &mut Self::ViewState,
        ctx: &mut ViewCtx,
        mut element: Mut<'_, Self::Element>,
    ) {
        ctx.with_id(ViewId::new(0), |ctx| {
            View::<State, Action, _>::teardown(
                &self.label,
                &mut (),
                ctx,
                widgets::VariableLabel::label_mut(&mut element),
            );
        });
    }

    fn message(
        &self,
        (): &mut Self::ViewState,
        message: &mut MessageCtx,
        mut element: Mut<'_, Self::Element>,
        _app_state: &mut State,
    ) -> MessageResult<Action> {
        if let Some(first) = message.take_first() {
            assert_eq!(first.routing_id(), 0);

            View::<(), _, _>::message(
                &self.label,
                &mut (),
                message,
                widgets::VariableLabel::label_mut(&mut element),
                &mut (),
            )
        } else {
            tracing::error!(
                ?message,
                "Message arrived in VariableLabel::message, but VariableLabel doesn't consume any messages, this is a bug"
            );
            MessageResult::Stale
        }
    }
}
