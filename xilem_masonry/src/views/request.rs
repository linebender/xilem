// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use std::fmt::Debug;
use std::hash::Hash;
use std::marker::PhantomData;

use crate::core::{MessageCtx, MessageResult, Mut, NoElement, View, ViewMarker};
use crate::{Symbol, ViewCtx};

/// TODO: Doc
pub fn request<State, Action, Req>(
    symbol: Symbol<Req>,
    request_key: Req,
) -> Request<State, Action, Req>
where
    State: 'static,
    Action: 'static,
    Req: Debug + Clone + Eq + Hash + 'static,
{
    Request {
        request_key,
        symbol,
        _marker: PhantomData,
    }
    .check_impl_view()
}

/// A view representing a task which will run until the view is no longer in the tree.
pub struct Request<State, Action, Req> {
    request_key: Req,
    symbol: Symbol<Req>,
    _marker: PhantomData<fn(State) -> Action>,
}

impl<State, Action, Req> ViewMarker for Request<State, Action, Req> {}
impl<State, Action, Req> View<State, Action, ViewCtx> for Request<State, Action, Req>
where
    State: 'static,
    Action: 'static,
    Req: Debug + Clone + Eq + Hash + 'static,
{
    type Element = NoElement;

    type ViewState = ();

    fn build(&self, ctx: &mut ViewCtx, _: &mut State) -> (Self::Element, Self::ViewState) {
        ctx.register_request(self.symbol, self.request_key.clone());

        (NoElement, ())
    }

    fn rebuild(
        &self,
        prev: &Self,
        &mut (): &mut Self::ViewState,
        ctx: &mut ViewCtx,
        (): Mut<'_, Self::Element>,
        _: &mut State,
    ) {
        if prev.request_key == self.request_key && prev.symbol == self.symbol {
            return;
        }

        ctx.cancel_request(prev.symbol, prev.request_key.clone());
        ctx.register_request(self.symbol, self.request_key.clone());
    }

    fn teardown(
        &self,
        &mut (): &mut Self::ViewState,
        ctx: &mut ViewCtx,
        (): Mut<'_, Self::Element>,
    ) {
        ctx.cancel_request(self.symbol, self.request_key.clone());
    }

    fn message(
        &self,
        (): &mut Self::ViewState,
        message: &mut MessageCtx,
        _: Mut<'_, Self::Element>,
        _: &mut State,
    ) -> MessageResult<Action> {
        tracing::error!(
            ?message,
            "Message arrived in Request::message, but Request doesn't consume any messages, this is a bug."
        );
        MessageResult::Stale
    }
}
