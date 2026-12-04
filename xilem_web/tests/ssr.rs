// Copyright 2026 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

//! Tests for server-side rendering, which run without a browser.

#![cfg(feature = "ssr")]

use xilem_web::ViewCtx;
use xilem_web::core::{Resource, fork, frozen, provides, run_once, with_context};
use xilem_web::elements::custom_element;
use xilem_web::elements::html::{br, div, iframe, li, p, pre, script, span, textarea, ul};
use xilem_web::elements::mathml::{math, mi, mrow, mtext};
use xilem_web::elements::svg::{desc, foreign_object, g, style as svg_style, svg, title};
use xilem_web::ssr::{RenderError, ServerFragment, render_to_string};

fn render(fragment: impl ServerFragment<()>) -> Result<String, RenderError> {
    render_to_string(&fragment, &mut ())
}

#[test]
fn nested_elements_and_text() {
    let view = div((p("Hello"), span((String::from("a"), 1_u32, 2.5_f64))));
    assert_eq!(
        render(view).unwrap(),
        "<div><p>Hello</p><span>a12.5</span></div>"
    );
}

#[test]
fn fragments_without_a_root_element() {
    assert_eq!(render((p("a"), "b")).unwrap(), "<p>a</p>b");
    assert_eq!(render(()).unwrap(), "");
}

#[test]
fn optional_and_repeated_children() {
    let items: Vec<_> = (1_u32..=3).map(li).collect();
    let view = div((ul(items), Some(p("shown")), None::<&str>, [br(()), br(())]));
    assert_eq!(
        render(view).unwrap(),
        "<div><ul><li>1</li><li>2</li><li>3</li></ul><p>shown</p><br><br></div>"
    );
}

#[test]
fn text_is_escaped() {
    let view = p("<script>alert('a & b')</script>");
    assert_eq!(
        render(view).unwrap(),
        "<p>&lt;script&gt;alert('a &amp; b')&lt;/script&gt;</p>"
    );
}

#[test]
fn custom_elements() {
    let view = custom_element("my-element", "content");
    assert_eq!(render(view).unwrap(), "<my-element>content</my-element>");
}

#[test]
fn invalid_tag_names_are_rejected() {
    for name in ["", "a b", "a><script", "1a", "a/"] {
        let view = custom_element(name, ());
        assert_eq!(
            render(view),
            Err(RenderError::InvalidTagName(name.to_owned()))
        );
    }
}

#[test]
fn void_elements() {
    assert_eq!(render(br(())).unwrap(), "<br>");
    assert_eq!(render(br("")).unwrap(), "<br>");
    assert_eq!(
        render(br("text")),
        Err(RenderError::VoidElementWithChildren("br".to_owned()))
    );
}

#[test]
fn raw_text_is_not_escaped() {
    assert_eq!(
        render(script("if (a < b && c) {}")).unwrap(),
        "<script>if (a < b && c) {}</script>"
    );
    assert_eq!(
        render(custom_element("style", "a > b {}")).unwrap(),
        "<style>a > b {}</style>"
    );
}

#[test]
fn raw_text_cannot_end_its_element() {
    let error = |name: &str| Err(RenderError::InvalidRawText(name.to_owned()));
    assert_eq!(render(script("</SCRIPT><p>")), error("script"));
    assert_eq!(render(script(("</scr", "ipt>"))), error("script"));
    assert_eq!(render(script("<!--<script>")), error("script"));
    assert_eq!(render(custom_element("style", "</style>")), error("style"));
    assert_eq!(render(iframe(p("a"))), error("iframe"));
    assert_eq!(
        render(custom_element("SCRIPT", "</script>")),
        error("SCRIPT")
    );
}

#[test]
fn text_in_svg_is_escaped() {
    let view = svg(svg_style("a > b {}"));
    assert_eq!(
        render(view).unwrap(),
        "<svg><style>a &gt; b {}</style></svg>"
    );
    // An HTML element misplaced in SVG is parsed as SVG, so its text has to be escaped too.
    let view = svg(custom_element("style", "<img>"));
    assert_eq!(
        render(view).unwrap(),
        "<svg><style>&lt;img&gt;</style></svg>"
    );
}

#[test]
fn leading_newlines_are_preserved() {
    assert_eq!(render(pre("\ncode")).unwrap(), "<pre>\n\ncode</pre>");
    assert_eq!(
        render(textarea(("", "\ntext"))).unwrap(),
        "<textarea>\n\ntext</textarea>"
    );
    assert_eq!(render(pre("code")).unwrap(), "<pre>code</pre>");
}

#[test]
fn html_inside_svg_integration_points() {
    let view = svg(foreign_object(div(("a", br(()), "b"))));
    assert_eq!(
        render(view).unwrap(),
        "<svg><foreignObject><div>a<br>b</div></foreignObject></svg>"
    );
    assert_eq!(
        render(svg((desc(br(())), title(br(()))))).unwrap(),
        "<svg><desc><br></desc><title><br></title></svg>"
    );
    let view = svg(g(foreign_object((
        custom_element("style", "a > b {}"),
        pre("\ncode"),
    ))));
    assert_eq!(
        render(view).unwrap(),
        "<svg><g><foreignObject><style>a > b {}</style><pre>\n\ncode</pre></foreignObject></g></svg>"
    );
}

#[test]
fn html_inside_mathml_integration_points() {
    let view = math(mrow((mi(br(())), mtext(br(())))));
    assert_eq!(
        render(view).unwrap(),
        "<math><mrow><mi><br></mi><mtext><br></mtext></mrow></math>"
    );
}

#[test]
fn html_elements_which_would_end_foreign_content_are_rejected() {
    let error = |name: &str| Err(RenderError::InvalidNesting(name.to_owned()));
    assert_eq!(render(svg(br(()))), error("br"));
    assert_eq!(render(math(mrow(br(())))), error("br"));
    // Reading on as SVG after the `p` would allow the `style` content to become markup.
    let view = svg((p(()), title(custom_element("style", "</title><img>"))));
    assert_eq!(render(view), error("p"));
}

#[test]
fn svg_elements_outside_of_svg_are_read_as_html() {
    assert_eq!(
        render(svg_style("a > b {}")).unwrap(),
        "<style>a > b {}</style>"
    );
    assert_eq!(
        render(title(custom_element("style", "</title><img>"))),
        Err(RenderError::InvalidRawText("title".to_owned()))
    );
}

#[test]
fn mathml_elements_are_only_mathml_inside_of_math() {
    let view = svg(mi(custom_element("style", "<img>")));
    assert_eq!(
        render(view).unwrap(),
        "<svg><mi><style>&lt;img&gt;</style></mi></svg>"
    );
    let view = math(mi(custom_element(
        "mglyph",
        custom_element("style", "<img>"),
    )));
    assert_eq!(
        render(view).unwrap(),
        "<math><mi><mglyph><style>&lt;img&gt;</style></mglyph></mi></math>"
    );
}

#[test]
fn noscript_content_cannot_end_it() {
    let view = custom_element("noscript", custom_element("style", "</NoScript><img>"));
    assert_eq!(
        render(view),
        Err(RenderError::InvalidRawText("noscript".to_owned()))
    );
    let view = custom_element(
        "noscript",
        (p("a < b"), custom_element("style", "a > b {}")),
    );
    assert_eq!(
        render(view).unwrap(),
        "<noscript><p>a &lt; b</p><style>a > b {}</style></noscript>"
    );
}

#[test]
fn escaping_keeps_surrounding_text() {
    assert_eq!(
        render(p("é<ü>&日本&")).unwrap(),
        "<p>é&lt;ü&gt;&amp;日本&amp;</p>"
    );
}

#[test]
fn obsolete_void_elements() {
    for name in ["basefont", "bgsound", "keygen", "param"] {
        assert_eq!(
            render(custom_element(name, ())).unwrap(),
            format!("<{name}>")
        );
    }
}

#[test]
fn plaintext_is_rejected() {
    assert_eq!(
        render(custom_element("PlainText", "a")),
        Err(RenderError::InvalidTagName("PlainText".to_owned()))
    );
}

#[test]
fn carriage_returns_are_preserved() {
    assert_eq!(render(p("a\r\nb\rc")).unwrap(), "<p>a&#13;\nb&#13;c</p>");
    assert_eq!(render(pre("\r\ncode")).unwrap(), "<pre>&#13;\ncode</pre>");
}

#[test]
fn nul_characters_are_rejected() {
    assert_eq!(render(p("a\0b")), Err(RenderError::NulCharacter));
    assert_eq!(render(script("a\0b")), Err(RenderError::NulCharacter));
}

#[test]
fn textarea_content() {
    assert_eq!(
        render(textarea("</textarea>")).unwrap(),
        "<textarea>&lt;/textarea&gt;</textarea>"
    );
    let error = |name: &str| Err(RenderError::InvalidRawText(name.to_owned()));
    assert_eq!(render(textarea(p("a"))), error("textarea"));
    assert_eq!(render(custom_element("title", p("a"))), error("title"));
}

// With the `ssr` feature, views implement `View` for two contexts. `frozen`, `provides` and
// `with_context` require a `View` without naming its context in their return type, so it can't
// be inferred and has to be written out. Removing those bounds in `xilem_core` would avoid this.

#[test]
fn frozen_views() {
    let view = div(frozen::<_, _, ViewCtx, _, _>(|| p("frozen")));
    assert_eq!(render(view).unwrap(), "<div><p>frozen</p></div>");
}

#[derive(Debug)]
struct Greeting(&'static str);

impl Resource for Greeting {}

#[test]
fn environment_values() {
    let view = div(provides::<_, _, _, _, _, ViewCtx>(
        |_: &mut ()| Greeting("hello"),
        div(with_context::<_, _, _, _, _, ViewCtx>(
            |greeting: &mut Greeting, _: &mut ()| p(greeting.0),
        )),
    ));
    assert_eq!(render(view).unwrap(), "<div><div><p>hello</p></div></div>");
}

#[test]
fn forked_views() {
    let view = div(fork(p("a"), run_once(|| ())));
    assert_eq!(render(view).unwrap(), "<div><p>a</p></div>");
}
