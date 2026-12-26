// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use crate::one_of::PhantomElementCtx;
use crate::{MessageCtx, Mut, View, ViewElement, ViewMarker};

impl ViewMarker for ! {}
impl<State, Action, Context: PhantomElementCtx> View<State, Action, Context> for !
where
    State: 'static,
{
    type Element = Context::PhantomElement;

    type ViewState = Self;

    fn build(&self, _: &mut Context, _: &mut State) -> (Self::Element, Self::ViewState) {
        match *self {}
    }

    fn rebuild(
        &self,
        _: &Self,
        _: &mut Self::ViewState,
        _: &mut Context,
        _: Mut<'_, Self::Element>,
        _: &mut State,
    ) {
        match *self {}
    }

    fn teardown(&self, _: &mut Self::ViewState, _: &mut Context, _: Mut<'_, Self::Element>) {
        match *self {}
    }

    fn message(
        &self,
        _: &mut Self::ViewState,
        _: &mut MessageCtx,
        _: Mut<'_, Self::Element>,
        _: &mut State,
    ) -> crate::MessageResult<Action> {
        match *self {}
    }
}

impl ViewElement for ! {
    type Mut<'a> = !;
}
