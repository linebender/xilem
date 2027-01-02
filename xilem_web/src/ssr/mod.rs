// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

//! Experimental server-side rendering of views to an HTML string.
//!
//! Views are built a single time with a [`ServerSideCtx`] instead of a [`ViewCtx`](crate::ViewCtx),
//! which doesn't need a browser. Only elements and text are supported so far.
//!
//! # Security
//!
//! Text is escaped, and view trees which the browser would read with a different structure are
//! rejected where this is detected. This is not a sanitizer: don't use untrusted input as the tag
//! name of a [`custom_element`](crate::elements::custom_element), or inside of `script` and `style`
//! elements, whose content is run or applied as it is.
//!
//! # Limitations
//!
//! - Modifiers (attributes, classes, styles), event listeners, SVG shapes from `kurbo`,
//!   type-erased views such as [`AnyDomView`](crate::AnyDomView) and `OneOf` views aren't
//!   supported yet.
//! - [`templated`](crate::templated()), [`after_build`](crate::after_build),
//!   [`after_rebuild`](crate::after_rebuild), [`before_teardown`](crate::before_teardown),
//!   pointer views and the views in [`concurrent`](crate::concurrent) aren't supported either.
//! - `memoize`, `map_state`, `map_action`, `map_message_result`, `lens` and
//!   `on_action_with_context` can't be rendered when used inside of an element, as their types
//!   include the context, which is then fixed to [`ViewCtx`](crate::ViewCtx).
//! - Custom views outside of this crate can't create element nodes yet.
//! - Enabling the `ssr` feature can break type inference in existing code, as views can now be
//!   used with either context. This affects functions which require a [`View`](crate::core::View)
//!   without naming its context in their return type, such as [`frozen`](crate::core::frozen()),
//!   [`provides`](crate::core::provides) and [`with_context`](crate::core::with_context()).
//!   For now, the context has to be written out, e.g. `frozen::<_, _, ViewCtx, _, _>(|| p("a"))`.
//!   For `provides` and `with_context`, it's the last type argument.
//! - Views which run code when built, such as `run_once`, also do so on the server.
//! - Most invalid nesting, such as a `p` inside of a `p`, isn't detected, and the browser will
//!   restructure it.
//! - Adjacent text nodes are not yet separated, so the output can't be reliably hydrated.
//! - In elements such as `script`, the browser normalizes carriage returns to newlines.
//!
//! # Examples
//!
//! ```
//! use xilem_web::elements::html::{div, p};
//! use xilem_web::ssr::{ServerFragment, render_to_string};
//! use xilem_web::interfaces::HtmlDivElement;
//!
//! // `ServerFragment` has to be named here, or it's hidden by the `impl Trait` return type.
//! fn app_logic(clicks: &mut u32) -> impl HtmlDivElement<u32> + ServerFragment<u32> + use<> {
//!     div(p(format!("clicked {clicks} times")))
//! }
//!
//! let mut clicks = 2;
//! let view = app_logic(&mut clicks);
//! let html = render_to_string(&view, &mut clicks).unwrap();
//! assert_eq!(html, "<div><p>clicked 2 times</p></div>");
//! ```

mod html;

use std::borrow::Cow;
use std::fmt;

use self::html::{Parsing, write_node};
use crate::core::{
    AppendVec, Environment, Mut, SuperElement, ViewElement, ViewId, ViewPathTracker, ViewSequence,
};

/// The [`View`](crate::core::View) context used to render views on the server.
#[derive(Debug)]
pub struct ServerSideCtx {
    id_path: Vec<ViewId>,
    environment: Environment,
}

impl ViewPathTracker for ServerSideCtx {
    fn environment(&mut self) -> &mut Environment {
        &mut self.environment
    }

    fn push_id(&mut self, id: ViewId) {
        self.id_path.push(id);
    }

    fn pop_id(&mut self) {
        self.id_path.pop();
    }

    fn view_path(&mut self) -> &[ViewId] {
        &self.id_path
    }
}

/// The element type of views built with a [`ServerSideCtx`].
#[derive(Debug)]
pub struct ServerNode(NodeKind);

#[derive(Debug)]
enum NodeKind {
    Element {
        name: Cow<'static, str>,
        children: Vec<ServerNode>,
    },
    Text(Cow<'static, str>),
}

impl ServerNode {
    pub(crate) fn element(name: Cow<'static, str>, children: Vec<Self>) -> Self {
        Self(NodeKind::Element { name, children })
    }

    pub(crate) fn text(text: Cow<'static, str>) -> Self {
        Self(NodeKind::Text(text))
    }

    /// Whether this node doesn't produce any HTML.
    fn is_empty_text(&self) -> bool {
        matches!(&self.0, NodeKind::Text(text) if text.is_empty())
    }
}

impl ViewElement for ServerNode {
    type Mut<'a> = &'a mut Self;
}

impl SuperElement<Self, ServerSideCtx> for ServerNode {
    fn upcast(_ctx: &mut ServerSideCtx, child: Self) -> Self {
        child
    }

    fn with_downcast_val<R>(
        this: Mut<'_, Self>,
        f: impl FnOnce(Mut<'_, Self>) -> R,
    ) -> (Self::Mut<'_>, R) {
        let ret = f(&mut *this);
        (this, ret)
    }
}

/// A sequence of views which can be rendered on the server. This includes any single such view.
///
/// Functions returning `impl Trait` views have to include this trait in their return type
/// for the result to be renderable on the server.
pub trait ServerFragment<State: 'static, Action = ()>:
    ViewSequence<State, Action, ServerSideCtx, ServerNode>
{
}

impl<V, State: 'static, Action> ServerFragment<State, Action> for V where
    V: ViewSequence<State, Action, ServerSideCtx, ServerNode>
{
}

/// The reason why a view tree couldn't be represented as HTML.
#[derive(Debug, PartialEq, Eq)]
pub enum RenderError {
    /// The tag name of an element would produce malformed HTML.
    InvalidTagName(String),
    /// A [void element](https://developer.mozilla.org/en-US/docs/Glossary/Void_element) has children.
    VoidElementWithChildren(String),
    /// The content of an element such as `script`, `style` or `textarea` can't be written,
    /// as it either contains elements, or unescapable text which would end the element early.
    InvalidRawText(String),
    /// Text contains a NUL character, which HTML can't represent.
    NulCharacter,
    /// An HTML element such as `div` is inside of SVG or `MathML`, where the parser would end the
    /// surrounding `svg` or `math` element early.
    InvalidNesting(String),
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTagName(name) => write!(f, "invalid tag name {name:?}"),
            Self::VoidElementWithChildren(name) => {
                write!(f, "void element <{name}> can't have children")
            }
            Self::InvalidRawText(name) => write!(f, "content of <{name}> can't be written as HTML"),
            Self::NulCharacter => write!(f, "text contains a NUL character"),
            Self::InvalidNesting(name) => write!(f, "<{name}> can't be inside of SVG or MathML"),
        }
    }
}

impl std::error::Error for RenderError {}

/// Builds `fragment` once and serializes the result to HTML.
///
/// # Errors
///
/// Returns an error if the view tree can't be represented as HTML, see [`RenderError`].
pub fn render_to_string<State, Fragment>(
    fragment: &Fragment,
    app_state: &mut State,
) -> Result<String, RenderError>
where
    State: 'static,
    Fragment: ServerFragment<State>,
{
    let mut ctx = ServerSideCtx {
        id_path: Vec::new(),
        environment: Environment::new(),
    };
    let mut nodes = AppendVec::default();
    // The view state is only needed for rebuilding, which doesn't happen on the server.
    let _state = fragment.seq_build(&mut ctx, &mut nodes, app_state);

    let mut html = String::new();
    for node in nodes.into_inner() {
        write_node(&node, Parsing::Html, &mut html)?;
    }
    Ok(html)
}
