// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

//! Writes server rendered nodes as HTML, following how the browser's parser will read them.

use super::{NodeKind, RenderError, ServerNode};

/// Elements which have neither content nor an end tag, including obsolete ones the parser still knows.
const VOID_ELEMENTS: &[&str] = &[
    "area", "base", "basefont", "bgsound", "br", "col", "embed", "hr", "img", "input", "keygen",
    "link", "meta", "param", "source", "track", "wbr",
];

/// Elements whose content the HTML parser doesn't unescape.
const RAW_TEXT_ELEMENTS: &[&str] = &["iframe", "noembed", "noframes", "script", "style", "xmp"];

/// Elements whose content the HTML parser unescapes, but never reads as elements.
const ESCAPABLE_RAW_TEXT_ELEMENTS: &[&str] = &["textarea", "title"];

/// Elements which the parser reads as `MathML` when it finds them in HTML.
const MATHML_ELEMENTS_IN_HTML: &[&str] = &["malignmark", "math", "mglyph"];

/// HTML elements which end the surrounding `svg` or `math` element.
const FOREIGN_CONTENT_BREAKOUT_ELEMENTS: &[&str] = &[
    "b",
    "big",
    "blockquote",
    "body",
    "br",
    "center",
    "code",
    "dd",
    "div",
    "dl",
    "dt",
    "em",
    "embed",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "head",
    "hr",
    "i",
    "img",
    "li",
    "listing",
    "menu",
    "meta",
    "nobr",
    "ol",
    "p",
    "pre",
    "ruby",
    "s",
    "small",
    "span",
    "strike",
    "strong",
    "sub",
    "sup",
    "table",
    "tt",
    "u",
    "ul",
    "var",
];

/// SVG elements whose content the HTML parser reads as HTML again.
const SVG_HTML_INTEGRATION_POINTS: &[&str] = &["desc", "foreignObject", "title"];

/// MathML elements whose content the HTML parser reads as HTML again.
const MATHML_HTML_INTEGRATION_POINTS: &[&str] = &["mi", "mn", "mo", "ms", "mtext"];

/// Elements where the HTML parser drops a newline directly after the start tag.
const LEADING_NEWLINE_ELEMENTS: &[&str] = &["listing", "pre", "textarea"];

fn contains_name(list: &[&str], name: &str) -> bool {
    list.iter().any(|item| item.eq_ignore_ascii_case(name))
}

fn is_valid_tag_name(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphabetic())
        && !name
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || matches!(c, '/' | '<' | '>'))
}

/// How the HTML parser reads a position in the document.
///
/// This only depends on the surrounding tag names, not on the namespace a view was declared with.
/// For example, the parser reads an SVG `style` outside of `svg` as an HTML one.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Parsing {
    Html,
    Svg,
    MathMl,
}

impl Parsing {
    /// How the parser reads an element called `name` found at this position.
    fn of_element(self, name: &str) -> Self {
        match self {
            Self::Html if name.eq_ignore_ascii_case("svg") => Self::Svg,
            Self::Html if contains_name(MATHML_ELEMENTS_IN_HTML, name) => Self::MathMl,
            _ => self,
        }
    }

    /// How the parser reads the content of an element called `name`, which it reads as `self`.
    fn of_content(self, name: &str) -> Self {
        match self {
            Self::Svg if contains_name(SVG_HTML_INTEGRATION_POINTS, name) => Self::Html,
            Self::MathMl if contains_name(MATHML_HTML_INTEGRATION_POINTS, name) => Self::Html,
            _ => self,
        }
    }
}

pub(super) fn write_node(
    node: &ServerNode,
    position: Parsing,
    html: &mut String,
) -> Result<(), RenderError> {
    match &node.0 {
        NodeKind::Text(text) => write_escaped_text(text, html),
        NodeKind::Element { name, children } => write_element(name, children, position, html),
    }
}

fn write_element(
    name: &str,
    children: &[ServerNode],
    position: Parsing,
    html: &mut String,
) -> Result<(), RenderError> {
    let parsing = position.of_element(name);
    let is_html = parsing == Parsing::Html;
    // `plaintext` has no end tag, so it would swallow the rest of the document.
    if !is_valid_tag_name(name) || (is_html && name.eq_ignore_ascii_case("plaintext")) {
        return Err(RenderError::InvalidTagName(name.to_owned()));
    }
    if !is_html && contains_name(FOREIGN_CONTENT_BREAKOUT_ELEMENTS, name) {
        return Err(RenderError::InvalidNesting(name.to_owned()));
    }

    html.push('<');
    html.push_str(name);
    html.push('>');

    if is_html && contains_name(VOID_ELEMENTS, name) {
        return if children.iter().all(ServerNode::is_empty_text) {
            Ok(())
        } else {
            Err(RenderError::VoidElementWithChildren(name.to_owned()))
        };
    }

    if is_html && contains_name(RAW_TEXT_ELEMENTS, name) {
        write_raw_text(name, children, html)?;
    } else {
        if is_html
            && contains_name(ESCAPABLE_RAW_TEXT_ELEMENTS, name)
            && children
                .iter()
                .any(|child| matches!(child.0, NodeKind::Element { .. }))
        {
            return Err(RenderError::InvalidRawText(name.to_owned()));
        }

        let first_content = children.iter().find(|child| !child.is_empty_text());
        if is_html
            && contains_name(LEADING_NEWLINE_ELEMENTS, name)
            && matches!(first_content, Some(ServerNode(NodeKind::Text(text))) if text.starts_with('\n'))
        {
            html.push('\n');
        }

        let content_start = html.len();
        for child in children {
            write_node(child, parsing.of_content(name), html)?;
        }
        // With scripting enabled, the parser reads `noscript` as raw text, so nothing inside of
        // it, not even in a nested `style`, may look like its end tag.
        if is_html
            && name.eq_ignore_ascii_case("noscript")
            && contains_end_tag(&html[content_start..], name)
        {
            return Err(RenderError::InvalidRawText(name.to_owned()));
        }
    }

    html.push_str("</");
    html.push_str(name);
    html.push('>');
    Ok(())
}

fn write_escaped_text(text: &str, html: &mut String) -> Result<(), RenderError> {
    for c in text.chars() {
        match c {
            '&' => html.push_str("&amp;"),
            '<' => html.push_str("&lt;"),
            '>' => html.push_str("&gt;"),
            // A literal carriage return would be read as a newline.
            '\r' => html.push_str("&#13;"),
            // The parser drops or replaces this character, even when written as a reference.
            '\0' => return Err(RenderError::NulCharacter),
            _ => html.push(c),
        }
    }
    Ok(())
}

/// Whether `content` contains something the parser could read as the end tag of `name`.
fn contains_end_tag(content: &str, name: &str) -> bool {
    let end_tag = format!("</{}", name.to_ascii_lowercase());
    content.to_ascii_lowercase().contains(&end_tag)
}

fn write_raw_text(
    name: &str,
    children: &[ServerNode],
    html: &mut String,
) -> Result<(), RenderError> {
    let error = || RenderError::InvalidRawText(name.to_owned());
    let content_start = html.len();
    for child in children {
        match &child.0 {
            NodeKind::Text(text) if text.contains('\0') => return Err(RenderError::NulCharacter),
            NodeKind::Text(text) => html.push_str(text),
            NodeKind::Element { .. } => return Err(error()),
        }
    }

    // Checked after writing, as the end tag could be split over multiple text nodes.
    let content = &html[content_start..];
    // `<!--` can change where the parser considers a script to end.
    let opens_comment = name.eq_ignore_ascii_case("script") && content.contains("<!--");
    if contains_end_tag(content, name) || opens_comment {
        return Err(error());
    }
    Ok(())
}
