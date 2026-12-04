// Copyright 2024 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

//! Basic builder functions to create DOM elements, such as [`html::div`]

use std::any::Any;
use std::borrow::Cow;
use std::marker::PhantomData;
use std::rc::Rc;

use wasm_bindgen::{JsCast, UnwrapThrowExt};

use crate::core::{AppendVec, ElementSplice, MessageCtx, MessageResult, Mut, View, ViewMarker};
use crate::modifiers::Children;
#[cfg(feature = "ssr")]
use crate::ssr::{ServerFragment, ServerNode, ServerSideCtx};
use crate::vec_splice::VecSplice;
use crate::{AnyPod, DomFragment, DomNode, FromWithContext, HTML_NS, Pod, ViewCtx, document};

// sealed, because this should only cover `ViewSequences` with the blanket impl below
/// This is basically a specialized dynamically dispatchable [`ViewSequence`][crate::core::ViewSequence], It's currently not able to change the underlying type unlike [`AnyDomView`](crate::AnyDomView), so it should not be used as `dyn DomViewSequence`.
/// It's mostly a hack to avoid a completely static view tree, which unfortunately brings rustc (type-checking) down to its knees and results in long compile-times
pub(crate) trait DomViewSequence<State: 'static, Action>: 'static {
    /// Get an [`Any`] reference to `self`.
    fn as_any(&self) -> &dyn Any;

    /// Build the associated widgets into `elements` and initialize all states.
    #[must_use]
    fn dyn_seq_build(
        &self,
        ctx: &mut ViewCtx,
        elements: &mut AppendVec<AnyPod>,
        app_state: &mut State,
    ) -> Box<dyn Any>;

    /// Update the associated widgets.
    fn dyn_seq_rebuild(
        &self,
        prev: &dyn DomViewSequence<State, Action>,
        seq_state: &mut Box<dyn Any>,
        ctx: &mut ViewCtx,
        elements: &mut DomChildrenSplice<'_, '_, '_, '_>,
        app_state: &mut State,
    );

    /// Update the associated widgets.
    fn dyn_seq_teardown(
        &self,
        seq_state: &mut Box<dyn Any>,
        ctx: &mut ViewCtx,
        elements: &mut DomChildrenSplice<'_, '_, '_, '_>,
    );

    /// Propagate a message.
    ///
    /// Handle a message, propagating to elements if needed. Here, `id_path` is a slice
    /// of ids, where the first item identifiers a child element of this sequence, if necessary.
    fn dyn_seq_message(
        &self,
        seq_state: &mut Box<dyn Any>,
        message: &mut MessageCtx,
        elements: &mut DomChildrenSplice<'_, '_, '_, '_>,
        app_state: &mut State,
    ) -> MessageResult<Action>;
}

impl<State, Action, S> DomViewSequence<State, Action> for S
where
    State: 'static,
    Action: 'static,
    S: DomFragment<State, Action>,
{
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn dyn_seq_build(
        &self,
        ctx: &mut ViewCtx,
        elements: &mut AppendVec<AnyPod>,
        app_state: &mut State,
    ) -> Box<dyn Any> {
        Box::new(self.seq_build(ctx, elements, app_state))
    }

    fn dyn_seq_rebuild(
        &self,
        prev: &dyn DomViewSequence<State, Action>,
        seq_state: &mut Box<dyn Any>,
        ctx: &mut ViewCtx,
        elements: &mut DomChildrenSplice<'_, '_, '_, '_>,
        app_state: &mut State,
    ) {
        self.seq_rebuild(
            prev.as_any().downcast_ref().unwrap_throw(),
            seq_state.downcast_mut().unwrap_throw(),
            ctx,
            elements,
            app_state,
        );
    }

    fn dyn_seq_teardown(
        &self,
        seq_state: &mut Box<dyn Any>,
        ctx: &mut ViewCtx,
        elements: &mut DomChildrenSplice<'_, '_, '_, '_>,
    ) {
        self.seq_teardown(seq_state.downcast_mut().unwrap_throw(), ctx, elements);
    }

    fn dyn_seq_message(
        &self,
        seq_state: &mut Box<dyn Any>,
        message: &mut MessageCtx,
        element: &mut DomChildrenSplice<'_, '_, '_, '_>,
        app_state: &mut State,
    ) -> MessageResult<Action> {
        self.seq_message(
            seq_state.downcast_mut().unwrap_throw(),
            message,
            element,
            app_state,
        )
    }
}

// An alternative idea for this would be to track all the changes (via a `Vec<ChildMutation>`)
// and apply them at once, when this splice is being `Drop`ped, needs some investigation, whether that's better than in place mutations
// TODO maybe we can save some allocations/memory (this needs two extra `Vec`s)
/// This is an [`ElementSplice`] implementation to manage the children of a DOM node in place, it's currently used for updating view sequences
pub struct DomChildrenSplice<'a, 'b, 'c, 'd> {
    scratch: &'a mut AppendVec<AnyPod>,
    children: VecSplice<'b, 'c, AnyPod>,
    ix: usize,
    parent: &'d web_sys::Node,
    fragment: Rc<web_sys::DocumentFragment>,
    parent_was_removed: bool,
    in_hydration: bool,
}

impl<'a, 'b, 'c, 'd> DomChildrenSplice<'a, 'b, 'c, 'd> {
    pub fn new(
        scratch: &'a mut AppendVec<AnyPod>,
        children: &'b mut Vec<AnyPod>,
        vec_splice_scratch: &'c mut Vec<AnyPod>,
        parent: &'d web_sys::Node,
        fragment: Rc<web_sys::DocumentFragment>,
        parent_was_deleted: bool,
        hydrate: bool,
    ) -> Self {
        Self {
            scratch,
            children: VecSplice::new(children, vec_splice_scratch),
            ix: 0,
            parent,
            fragment,
            parent_was_removed: parent_was_deleted,
            in_hydration: hydrate,
        }
    }
}

impl ElementSplice<AnyPod> for DomChildrenSplice<'_, '_, '_, '_> {
    fn with_scratch<R>(&mut self, f: impl FnOnce(&mut AppendVec<AnyPod>) -> R) -> R {
        let ret = f(self.scratch);
        if !self.scratch.is_empty() {
            let add_dom_children_to_parent = !self.in_hydration;

            for element in self.scratch.drain() {
                if add_dom_children_to_parent {
                    self.fragment
                        .append_child(element.node.as_ref())
                        .unwrap_throw();
                }
                self.children.insert(element);
                self.ix += 1;
            }
            if add_dom_children_to_parent {
                self.parent
                    .insert_before(
                        self.fragment.as_ref(),
                        self.children.next_mut().map(|p| p.node.as_ref()),
                    )
                    .unwrap_throw();
            }
        }
        ret
    }

    fn insert(&mut self, element: AnyPod) {
        self.parent
            .insert_before(
                element.node.as_ref(),
                self.children.next_mut().map(|p| p.node.as_ref()),
            )
            .unwrap_throw();
        self.ix += 1;
        self.children.insert(element);
    }

    fn mutate<R>(&mut self, f: impl FnOnce(Mut<'_, AnyPod>) -> R) -> R {
        let child = self.children.mutate();
        let ret = f(child.as_mut(self.parent, self.parent_was_removed));
        self.ix += 1;
        ret
    }

    fn skip(&mut self, n: usize) {
        self.children.skip(n);
        self.ix += n;
    }

    fn index(&self) -> usize {
        self.ix
    }

    fn delete<R>(&mut self, f: impl FnOnce(Mut<'_, AnyPod>) -> R) -> R {
        let mut child = self.children.delete_next();
        let child = child.as_mut(self.parent, true);
        // This is an optimization to avoid too much DOM traffic, otherwise first the children would be deleted from that node in an up-traversal
        if !self.parent_was_removed {
            self.parent.remove_child(child.as_ref()).ok().unwrap_throw();
        }
        f(child)
    }
}

/// Used in all the basic DOM elements as [`View::ViewState`]
pub struct ElementState {
    seq_state: Box<dyn Any>,
    append_scratch: AppendVec<AnyPod>,
    vec_splice_scratch: Vec<AnyPod>,
}

impl ElementState {
    pub fn new(seq_state: Box<dyn Any>) -> Self {
        Self {
            seq_state,
            append_scratch: AppendVec::default(),
            vec_splice_scratch: Vec::default(),
        }
    }
}

// These (boilerplatey) functions are there to reduce the boilerplate created by the macro-expansion below.

pub(crate) fn build_element<State, Action, Element>(
    children: &dyn DomViewSequence<State, Action>,
    tag_name: &str,
    ns: &str,
    ctx: &mut ViewCtx,
    app_state: &mut State,
) -> (Element, ElementState)
where
    State: 'static,
    Action: 'static,
    Element: 'static,
    Element: FromWithContext<Pod<web_sys::Element>>,
{
    let mut elements = AppendVec::default();
    let children_state =
        ctx.with_build_children(|ctx| children.dyn_seq_build(ctx, &mut elements, app_state));
    let element = if ctx.is_hydrating() {
        Pod::hydrate_element_with_ctx(elements.into_inner(), ctx)
    } else {
        Pod::new_element_with_ctx(elements.into_inner(), ns, tag_name, ctx)
    };
    (
        Element::from_with_ctx(element, ctx),
        ElementState::new(children_state),
    )
}

pub(crate) fn rebuild_element<State, Action, Element>(
    children: &dyn DomViewSequence<State, Action>,
    prev_children: &dyn DomViewSequence<State, Action>,
    element: Mut<'_, Pod<Element>>,
    state: &mut ElementState,
    ctx: &mut ViewCtx,
    app_state: &mut State,
) where
    State: 'static,
    Action: 'static,
    Element: 'static,
    Element: DomNode<Props: AsMut<Children>>,
{
    let mut dom_children_splice = DomChildrenSplice::new(
        &mut state.append_scratch,
        element.props.as_mut(),
        &mut state.vec_splice_scratch,
        element.node.as_ref(),
        ctx.fragment.clone(),
        element.was_removed,
        ctx.is_hydrating(),
    );
    children.dyn_seq_rebuild(
        prev_children,
        &mut state.seq_state,
        ctx,
        &mut dom_children_splice,
        app_state,
    );
}

pub(crate) fn teardown_element<State, Action, Element>(
    children: &dyn DomViewSequence<State, Action>,
    element: Mut<'_, Pod<Element>>,
    state: &mut ElementState,
    ctx: &mut ViewCtx,
) where
    State: 'static,
    Action: 'static,
    Element: 'static,
    Element: DomNode<Props: AsMut<Children>>,
{
    let mut dom_children_splice = DomChildrenSplice::new(
        &mut state.append_scratch,
        element.props.as_mut(),
        &mut state.vec_splice_scratch,
        element.node.as_ref(),
        ctx.fragment.clone(),
        true,
        ctx.is_hydrating(),
    );
    children.dyn_seq_teardown(&mut state.seq_state, ctx, &mut dom_children_splice);
}

pub(crate) fn message_element<State, Action, Element>(
    children: &dyn DomViewSequence<State, Action>,
    element: Mut<'_, Pod<Element>>,
    state: &mut ElementState,
    ctx: &mut MessageCtx,
    app_state: &mut State,
) -> MessageResult<Action>
where
    State: 'static,
    Action: 'static,
    Element: 'static,
    Element: DomNode<Props: AsMut<Children>>,
{
    let mut dom_children_splice = DomChildrenSplice::new(
        &mut state.append_scratch,
        element.props.as_mut(),
        &mut state.vec_splice_scratch,
        element.node.as_ref(),
        // HACK: This will never be read, since we're handling a message rather than making any tree changes
        // As such, for now we just use a dummy value
        Rc::new(web_sys::DocumentFragment::new().unwrap()),
        true,
        // Hydration should only be used within `View::{build,rebuild}`, a message reaching this would indicate that the element is already build and hydrated, so this can safely be false.
        false,
    );
    children.dyn_seq_message(
        &mut state.seq_state,
        ctx,
        &mut dom_children_splice,
        app_state,
    )
}

/// Builds an element for server rendering. `Children` has to be the type behind `children`.
#[cfg(feature = "ssr")]
pub(crate) fn build_server_element<State, Action, Children>(
    children: &dyn DomViewSequence<State, Action>,
    tag_name: Cow<'static, str>,
    ctx: &mut ServerSideCtx,
    app_state: &mut State,
) -> ServerNode
where
    State: 'static,
    Action: 'static,
    Children: ServerFragment<State, Action>,
{
    // The element views only type-erase their children for `ViewCtx`, so the concrete type is recovered here.
    let children: &Children = children
        .as_any()
        .downcast_ref()
        .expect("element views store children of their `Children` type");
    let mut elements = AppendVec::default();
    // The view state is only needed for rebuilding, which doesn't happen on the server.
    let _state = children.seq_build(ctx, &mut elements, app_state);
    ServerNode::element(tag_name, elements.into_inner())
}

/// An element that can change its tag, it's useful for autonomous custom elements (i.e. web components)
pub struct CustomElement<Children, State, Action> {
    name: Cow<'static, str>,
    children: Box<dyn DomViewSequence<State, Action>>,
    phantom: PhantomData<Children>,
}

/// An element that can change its tag, it's useful for autonomous custom elements (i.e. web components)
pub fn custom_element<State, Action, Children>(
    name: impl Into<Cow<'static, str>>,
    children: Children,
) -> CustomElement<Children, State, Action>
where
    State: 'static,
    Action: 'static,
    Children: DomFragment<State, Action>,
{
    CustomElement {
        name: name.into(),
        children: Box::new(children),
        phantom: PhantomData,
    }
}
impl<State, Action, Children> ViewMarker for CustomElement<Children, State, Action> {}
impl<State, Action, Children> View<State, Action, ViewCtx>
    for CustomElement<Children, State, Action>
where
    Children: 'static,
    State: 'static,
    Action: 'static,
{
    type Element = Pod<web_sys::HtmlElement>;

    type ViewState = ElementState;

    fn build(&self, ctx: &mut ViewCtx, app_state: &mut State) -> (Self::Element, Self::ViewState) {
        build_element(&*self.children, &self.name, HTML_NS, ctx, app_state)
    }

    fn rebuild(
        &self,
        prev: &Self,
        element_state: &mut Self::ViewState,
        ctx: &mut ViewCtx,
        element: Mut<'_, Self::Element>,
        app_state: &mut State,
    ) {
        if prev.name != self.name {
            let new_element = document()
                .create_element_ns(Some(HTML_NS), &self.name)
                .unwrap_throw();

            while let Some(child) = element.node.child_nodes().get(0) {
                new_element.append_child(&child).unwrap_throw();
            }
            if let Some(parent) = element.parent {
                parent
                    .replace_child(&new_element, element.node)
                    .unwrap_throw();
            }
            *element.node = new_element.unchecked_into();
        }

        rebuild_element(
            &*self.children,
            &*prev.children,
            element,
            element_state,
            ctx,
            app_state,
        );
    }

    fn teardown(
        &self,
        element_state: &mut Self::ViewState,
        ctx: &mut ViewCtx,
        element: Mut<'_, Self::Element>,
    ) {
        teardown_element(&*self.children, element, element_state, ctx);
    }

    fn message(
        &self,
        element_state: &mut Self::ViewState,
        message: &mut MessageCtx,
        element: Mut<'_, Self::Element>,
        app_state: &mut State,
    ) -> MessageResult<Action> {
        message_element(&*self.children, element, element_state, message, app_state)
    }
}

#[cfg(feature = "ssr")]
impl<Children, State, Action> View<State, Action, ServerSideCtx>
    for CustomElement<Children, State, Action>
where
    Children: ServerFragment<State, Action>,
    State: 'static,
    Action: 'static,
{
    type Element = ServerNode;

    type ViewState = ();

    fn build(
        &self,
        ctx: &mut ServerSideCtx,
        app_state: &mut State,
    ) -> (Self::Element, Self::ViewState) {
        let element = build_server_element::<State, Action, Children>(
            &*self.children,
            self.name.clone(),
            ctx,
            app_state,
        );
        (element, ())
    }

    // Server rendering only builds, so the following methods are never called.
    fn rebuild(
        &self,
        _prev: &Self,
        (): &mut Self::ViewState,
        _ctx: &mut ServerSideCtx,
        _element: Mut<'_, Self::Element>,
        _app_state: &mut State,
    ) {
    }

    fn teardown(
        &self,
        (): &mut Self::ViewState,
        _ctx: &mut ServerSideCtx,
        _element: Mut<'_, Self::Element>,
    ) {
    }

    fn message(
        &self,
        (): &mut Self::ViewState,
        _message: &mut MessageCtx,
        _element: Mut<'_, Self::Element>,
        _app_state: &mut State,
    ) -> MessageResult<Action> {
        MessageResult::Stale
    }
}

macro_rules! define_element {
    ($ns:expr, ($ty_name:ident, $name:ident, $dom_interface:ident)) => {
        define_element!($ns, ($ty_name, $name, $dom_interface, stringify!($name)));
    };
    ($ns:expr, ($ty_name:ident, $name:ident, $dom_interface:ident, $tag_name:expr)) => {
        pub struct $ty_name<Children, State, Action> {
            children: Box<dyn DomViewSequence<State, Action>>,
            phantom: PhantomData<Children>,
        }

        /// Builder function for a
        #[doc = concat!("`", $tag_name, "`")]
        /// element view.
        pub fn $name<State: 'static, Action: 'static, Children: DomFragment<State, Action>>(
            children: Children,
        ) -> $ty_name<Children, State, Action> {
            $ty_name {
                children: Box::new(children),
                phantom: PhantomData,
            }
        }

        impl<Children, State, Action> ViewMarker for $ty_name<Children, State, Action> {}
        impl<Children, State, Action> View<State, Action, ViewCtx>
            for $ty_name<Children, State, Action>
        where
            Children: 'static,
            State: 'static,
            Action: 'static,
        {
            type Element = Pod<web_sys::$dom_interface>;

            type ViewState = ElementState;

            fn build(
                &self,
                ctx: &mut ViewCtx,
                app_state: &mut State,
            ) -> (Self::Element, Self::ViewState) {
                build_element(&*self.children, $tag_name, $ns, ctx, app_state)
            }

            fn rebuild(
                &self,
                prev: &Self,
                element_state: &mut Self::ViewState,
                ctx: &mut ViewCtx,
                element: Mut<'_, Self::Element>,
                app_state: &mut State,
            ) {
                rebuild_element(
                    &*self.children,
                    &*prev.children,
                    element,
                    element_state,
                    ctx,
                    app_state,
                );
            }

            fn teardown(
                &self,
                element_state: &mut Self::ViewState,
                ctx: &mut ViewCtx,
                element: Mut<'_, Self::Element>,
            ) {
                teardown_element(&*self.children, element, element_state, ctx);
            }

            fn message(
                &self,
                element_state: &mut Self::ViewState,
                message: &mut MessageCtx,
                element: Mut<'_, Self::Element>,
                app_state: &mut State,
            ) -> MessageResult<Action> {
                message_element(&*self.children, element, element_state, message, app_state)
            }
        }

        #[cfg(feature = "ssr")]
        impl<Children, State, Action> View<State, Action, ServerSideCtx>
            for $ty_name<Children, State, Action>
        where
            Children: ServerFragment<State, Action>,
            State: 'static,
            Action: 'static,
        {
            type Element = ServerNode;

            type ViewState = ();

            fn build(
                &self,
                ctx: &mut ServerSideCtx,
                app_state: &mut State,
            ) -> (Self::Element, Self::ViewState) {
                let element = build_server_element::<State, Action, Children>(
                    &*self.children,
                    Cow::Borrowed($tag_name),
                    ctx,
                    app_state,
                );
                (element, ())
            }

            // Server rendering only builds, so the following methods are never called.
            fn rebuild(
                &self,
                _prev: &Self,
                (): &mut Self::ViewState,
                _ctx: &mut ServerSideCtx,
                _element: Mut<'_, Self::Element>,
                _app_state: &mut State,
            ) {
            }

            fn teardown(
                &self,
                (): &mut Self::ViewState,
                _ctx: &mut ServerSideCtx,
                _element: Mut<'_, Self::Element>,
            ) {
            }

            fn message(
                &self,
                (): &mut Self::ViewState,
                _message: &mut MessageCtx,
                _element: Mut<'_, Self::Element>,
                _app_state: &mut State,
            ) -> MessageResult<Action> {
                MessageResult::Stale
            }
        }
    };
}

macro_rules! define_elements {
    ($ns:ident, $($element_def:tt,)*) => {
        use std::marker::PhantomData;
        use super::{build_element, rebuild_element, teardown_element, message_element, DomViewSequence, ElementState};
        use crate::{
            core::{MessageResult, Mut,  ViewMarker, MessageCtx},
            DomFragment, Pod, View, ViewCtx,
        };
        #[cfg(feature = "ssr")]
        use super::build_server_element;
        #[cfg(feature = "ssr")]
        use crate::ssr::{ServerFragment, ServerNode, ServerSideCtx};
        #[cfg(feature = "ssr")]
        use std::borrow::Cow;
        $(define_element!(crate::$ns, $element_def);)*
    };
}

pub mod html {
    //! HTML elements with the namespace [`HTML_NS`](`crate::HTML_NS`)
    define_elements!(
        // the order is copied from
        // https://developer.mozilla.org/en-US/docs/Web/HTML/Element
        // DOM interfaces copied from https://html.spec.whatwg.org/multipage/grouping-content.html and friends

        // TODO include document metadata elements?
        HTML_NS,
        // content sectioning
        (Address, address, HtmlElement),
        (Article, article, HtmlElement),
        (Aside, aside, HtmlElement),
        (Footer, footer, HtmlElement),
        (Header, header, HtmlElement),
        (H1, h1, HtmlHeadingElement),
        (H2, h2, HtmlHeadingElement),
        (H3, h3, HtmlHeadingElement),
        (H4, h4, HtmlHeadingElement),
        (H5, h5, HtmlHeadingElement),
        (H6, h6, HtmlHeadingElement),
        (Hgroup, hgroup, HtmlElement),
        (Main, main, HtmlElement),
        (Nav, nav, HtmlElement),
        (Section, section, HtmlElement),
        // text content
        (Blockquote, blockquote, HtmlQuoteElement),
        (Dd, dd, HtmlElement),
        (Div, div, HtmlDivElement),
        (Dl, dl, HtmlDListElement),
        (Dt, dt, HtmlElement),
        (Figcaption, figcaption, HtmlElement),
        (Figure, figure, HtmlElement),
        (Hr, hr, HtmlHrElement),
        (Li, li, HtmlLiElement),
        (Link, link, HtmlLinkElement),
        (Menu, menu, HtmlMenuElement),
        (Ol, ol, HtmlOListElement),
        (P, p, HtmlParagraphElement),
        (Pre, pre, HtmlPreElement),
        (Ul, ul, HtmlUListElement),
        // inline text
        (A, a, HtmlAnchorElement),
        (Abbr, abbr, HtmlElement),
        (B, b, HtmlElement),
        (Bdi, bdi, HtmlElement),
        (Bdo, bdo, HtmlElement),
        (Br, br, HtmlBrElement),
        (Cite, cite, HtmlElement),
        (Code, code, HtmlElement),
        (Data, data, HtmlDataElement),
        (Dfn, dfn, HtmlElement),
        (Em, em, HtmlElement),
        (I, i, HtmlElement),
        (Kbd, kbd, HtmlElement),
        (Mark, mark, HtmlElement),
        (Q, q, HtmlQuoteElement),
        (Rp, rp, HtmlElement),
        (Rt, rt, HtmlElement),
        (Ruby, ruby, HtmlElement),
        (S, s, HtmlElement),
        (Samp, samp, HtmlElement),
        (Small, small, HtmlElement),
        (Span, span, HtmlSpanElement),
        (Strong, strong, HtmlElement),
        (Sub, sub, HtmlElement),
        (Sup, sup, HtmlElement),
        (Time, time, HtmlTimeElement),
        (U, u, HtmlElement),
        (Var, var, HtmlElement),
        (Wbr, wbr, HtmlElement),
        // image and multimedia
        (Area, area, HtmlAreaElement),
        (Audio, audio, HtmlAudioElement),
        (Canvas, canvas, HtmlCanvasElement),
        (Img, img, HtmlImageElement),
        (Map, map, HtmlMapElement),
        (Track, track, HtmlTrackElement),
        (Video, video, HtmlVideoElement),
        // embedded content
        (Embed, embed, HtmlEmbedElement),
        (Iframe, iframe, HtmlIFrameElement),
        (Object, object, HtmlObjectElement),
        (Picture, picture, HtmlPictureElement),
        (Portal, portal, HtmlElement),
        (Source, source, HtmlSourceElement),
        // scripting
        (Noscript, noscript, HtmlElement),
        (Script, script, HtmlScriptElement),
        // demarcating edits
        (Del, del, HtmlModElement),
        (Ins, ins, HtmlModElement),
        // tables
        (Caption, caption, HtmlTableCaptionElement),
        (Col, col, HtmlTableColElement),
        (Colgroup, colgroup, HtmlTableColElement),
        (Table, table, HtmlTableElement),
        (Tbody, tbody, HtmlTableSectionElement),
        (Td, td, HtmlTableCellElement),
        (Tfoot, tfoot, HtmlTableSectionElement),
        (Th, th, HtmlTableCellElement),
        (Thead, thead, HtmlTableSectionElement),
        (Tr, tr, HtmlTableRowElement),
        // forms
        (Button, button, HtmlButtonElement),
        (Datalist, datalist, HtmlDataListElement),
        (Fieldset, fieldset, HtmlFieldSetElement),
        (Form, form, HtmlFormElement),
        (Input, input, HtmlInputElement),
        (Label, label, HtmlLabelElement),
        (Legend, legend, HtmlLegendElement),
        (Meter, meter, HtmlMeterElement),
        (Optgroup, optgroup, HtmlOptGroupElement),
        (OptionElement, option, HtmlOptionElement), // Avoid cluttering the namespace with `Option`
        (Output, output, HtmlOutputElement),
        (Progress, progress, HtmlProgressElement),
        (Select, select, HtmlSelectElement),
        (Textarea, textarea, HtmlTextAreaElement),
        // interactive elements,
        (Details, details, HtmlDetailsElement),
        (Dialog, dialog, HtmlDialogElement),
        (Summary, summary, HtmlElement),
        // web components,
        (Slot, slot, HtmlSlotElement),
        (Template, template, HtmlTemplateElement),
    );
}

pub mod mathml {
    //! MathML elements with the namespace [`MATHML_NS`](`crate::MATHML_NS`)
    define_elements!(
        MATHML_NS,
        (Math, math, Element),
        (Annotation, annotation, Element),
        (AnnotationXml, annotation_xml, Element, "annotation-xml"),
        (Maction, maction, Element),
        (Merror, merror, Element),
        (Mfrac, mfrac, Element),
        (Mi, mi, Element),
        (Mmultiscripts, mmultiscripts, Element),
        (Mn, mn, Element),
        (Mo, mo, Element),
        (Mover, mover, Element),
        (Mpadded, mpadded, Element),
        (Mphantom, mphantom, Element),
        (Mprescripts, mprescripts, Element),
        (Mroot, mroot, Element),
        (Mrow, mrow, Element),
        (Ms, ms, Element),
        (Mspace, mspace, Element),
        (Msqrt, msqrt, Element),
        (Mstyle, mstyle, Element),
        (Msub, msub, Element),
        (Msubsup, msubsup, Element),
        (Msup, msup, Element),
        (Mtable, mtable, Element),
        (Mtd, mtd, Element),
        (Mtext, mtext, Element),
        (Mtr, mtr, Element),
        (Munder, munder, Element),
        (Munderover, munderover, Element),
        (Semantics, semantics, Element),
    );
}

pub mod svg {
    //! SVG elements with the namespace [`SVG_NS`](`crate::SVG_NS`)
    define_elements!(
        SVG_NS,
        (Svg, svg, SvgsvgElement),
        (A, a, SvgaElement),
        (Animate, animate, SvgAnimateElement),
        (
            AnimateMotion,
            animate_motion,
            SvgAnimateMotionElement,
            "animateMotion"
        ),
        (
            AnimateTransform,
            animate_transform,
            SvgAnimateTransformElement,
            "animateTransform"
        ),
        (Circle, circle, SvgCircleElement),
        (ClipPath, clip_path, SvgClipPathElement, "clipPath"),
        (Defs, defs, SvgDefsElement),
        (Desc, desc, SvgDescElement),
        (Ellipse, ellipse, SvgEllipseElement),
        (FeBlend, fe_blend, SvgfeBlendElement, "feBlend"),
        (
            FeColorMatrix,
            fe_color_matrix,
            SvgfeColorMatrixElement,
            "feColorMatrix"
        ),
        (
            FeComponentTransfer,
            fe_component_transfer,
            SvgfeComponentTransferElement,
            "feComponentTransfer"
        ),
        (
            FeComposite,
            fe_composite,
            SvgfeCompositeElement,
            "feComposite"
        ),
        (
            FeConvolveMatrix,
            fe_convolve_matrix,
            SvgfeConvolveMatrixElement,
            "feConvolveMatrix"
        ),
        (
            FeDiffuseLighting,
            fe_diffuse_lighting,
            SvgfeDiffuseLightingElement,
            "feDiffuseLighting"
        ),
        (
            FeDisplacementMap,
            fe_displacement_map,
            SvgfeDisplacementMapElement,
            "feDisplacementMap"
        ),
        (
            FeDistantLight,
            fe_distant_light,
            SvgfeDistantLightElement,
            "feDistantLight"
        ),
        (
            FeDropShadow,
            fe_drop_shadow,
            SvgfeDropShadowElement,
            "feDropShadow"
        ),
        (FeFlood, fe_flood, SvgfeFloodElement, "feFlood"),
        (FeFuncA, fe_func_a, SvgfeFuncAElement, "feFuncA"),
        (FeFuncB, fe_func_b, SvgfeFuncBElement, "feFuncB"),
        (FeFuncG, fe_func_g, SvgfeFuncGElement, "feFuncG"),
        (FeFuncR, fe_func_r, SvgfeFuncRElement, "feFuncR"),
        (
            FeGaussianBlur,
            fe_gaussian_blur,
            SvgfeGaussianBlurElement,
            "feGaussianBlur"
        ),
        (FeImage, fe_image, SvgfeImageElement, "feImage"),
        (FeMerge, fe_merge, SvgfeMergeElement, "feMerge"),
        (
            FeMergeNode,
            fe_merge_node,
            SvgfeMergeNodeElement,
            "feMergeNode"
        ),
        (
            FeMorphology,
            fe_morphology,
            SvgfeMorphologyElement,
            "feMorphology"
        ),
        (FeOffset, fe_offset, SvgfeOffsetElement, "feOffset"),
        (
            FePointLight,
            fe_point_light,
            SvgfePointLightElement,
            "fePointLight"
        ),
        (
            FeSpecularLighting,
            fe_specular_lighting,
            SvgfeSpecularLightingElement,
            "feSpecularLighting"
        ),
        (
            FeSpotLight,
            fe_spot_light,
            SvgfeSpotLightElement,
            "feSpotLight"
        ),
        (FeTile, fe_tile, SvgfeTileElement, "feTile"),
        (
            FeTurbulence,
            fe_turbulence,
            SvgfeTurbulenceElement,
            "feTurbulence"
        ),
        (Filter, filter, SvgFilterElement),
        (
            ForeignObject,
            foreign_object,
            SvgForeignObjectElement,
            "foreignObject"
        ),
        (G, g, SvggElement),
        // (Hatch, hatch, SvgHatchElement),
        // (Hatchpath, hatchpath, SvgHatchpathElement),
        (Image, image, SvgImageElement),
        (Line, line, SvgLineElement),
        (
            LinearGradient,
            linear_gradient,
            SvgLinearGradientElement,
            "linearGradient"
        ),
        (Marker, marker, SvgMarkerElement),
        (Mask, mask, SvgMaskElement),
        (Metadata, metadata, SvgMetadataElement),
        (Mpath, mpath, SvgmPathElement),
        (Path, path, SvgPathElement),
        (Pattern, pattern, SvgPatternElement),
        (Polygon, polygon, SvgPolygonElement),
        (Polyline, polyline, SvgPolylineElement),
        (
            RadialGradient,
            radial_gradient,
            SvgRadialGradientElement,
            "radialGradient"
        ),
        (Rect, rect, SvgRectElement),
        (ScriptSvg, script_svg, SvgScriptElement),
        (Set, set, SvgSetElement),
        (Stop, stop, SvgStopElement),
        (Style, style, SvgStyleElement),
        (Switch, switch, SvgSwitchElement),
        (Symbol, symbol, SvgSymbolElement),
        (Text, text, SvgTextElement),
        (TextPath, text_path, SvgTextPathElement, "textPath"),
        (Title, title, SvgTitleElement),
        (Tspan, tspan, SvgtSpanElement),
        (Use, use_, SvgUseElement),
        (SvgView, view, SvgViewElement),
    );
}
