use spinon_core::NodeId;

use super::super::{
    CssCascadeError, CssViewport, compute_runtime_root_html_text_paint_cascade_with_stylesheets,
    first_unsupported_runtime_root_html_text_paint_inline_property,
};
use super::view_for_inline_style;
use crate::{CssOrigin, StylesheetSource};

/// 같은 선언을 스타일시트와 `style` 속성에 차례로 넣어 거부한 속성과 값을 돌려준다.
fn rejected(css: &str) -> [Option<(&'static str, String)>; 2] {
    let sheet = StylesheetSource {
        id: "initial-only".to_owned(),
        base_url: "https://spinon.invalid/index.html".to_owned(),
        origin: CssOrigin::Author,
        css: format!("div {{ {css} }}"),
    };
    [("", vec![sheet]), (css, Vec::new())].map(|(inline, sheets)| {
        let (view, node) = view_for_inline_style(inline);
        assert_eq!(
            first_unsupported_runtime_root_html_text_paint_inline_property(&view),
            None
        );
        let styles = compute_runtime_root_html_text_paint_cascade_with_stylesheets(
            &view,
            &sheets,
            CssViewport::C04_FIXTURE,
            Default::default(),
        );
        match styles {
            Ok(_) => None,
            Err(CssCascadeError::UnsupportedComputedProperty {
                node: actual,
                property,
                value,
            }) => {
                assert_eq!(actual, node);
                Some((property, value))
            }
            Err(error) => panic!("{css}: {error}"),
        }
    })
}

#[test]
fn unsupported_properties_are_accepted_only_with_their_initial_values() {
    for css in [
        "font: 16px/1.5 sans-serif",
        "font: italic bold 1.2em serif",
        "font: inherit",
        "background: #101820",
        "background: none",
        "background: transparent none repeat 0% 0%",
        "border: 0; outline: none",
        "outline: 0; outline-offset: 2px",
        "background: center / cover no-repeat #fff",
        "transform-origin: 0 0",
        "transform: none; filter: none; opacity: 1; float: none; position: static",
        "animation: none; transition: none; will-change: auto",
        "vertical-align: baseline; text-shadow: none",
        // 뒤의 선언이 초기값으로 되돌린다.
        "opacity: .5; opacity: 1",
        "--card: #101820; background: var(--card)",
        "--size: 20px; font: var(--size) serif",
        "outline: var(--missing, none)",
        // 숨긴 요소는 그리지 않는다.
        "display: none; opacity: .5",
    ] {
        assert_eq!(rejected(css), [None, None], "{css}");
    }
    for (css, property, value) in [
        ("opacity: .5", "opacity", "0.5"),
        ("float: left", "float", "left"),
        ("position: relative", "position", "relative"),
        (
            "font: small-caps 16px serif",
            "font-variant-caps",
            "small-caps",
        ),
        ("font-kerning: none", "font-kerning", "none"),
        (
            "background-clip: content-box",
            "background-clip",
            "content-box",
        ),
        ("transition: opacity .2s", "transition-duration", "0.2s"),
        ("transition: opacity 0s 1s", "transition-delay", "1s"),
        ("animation: spin 1s", "animation-name", "spin"),
        ("outline: 1px solid", "outline-style", "solid"),
        (
            "--shift: 4px; transform: translateX(var(--shift))",
            "transform",
            "translateX(4px)",
        ),
        (
            "--card: url(a.png); background: var(--card)",
            "background-image",
            "url(\"https://spinon.invalid/a.png\")",
        ),
    ] {
        for actual in rejected(css) {
            let (actual, actual_value) = actual.unwrap_or_else(|| panic!("{css}"));
            assert_eq!(actual, property, "{css}");
            if property != "background-image" {
                assert_eq!(actual_value, value, "{css}");
            }
        }
    }
}

#[test]
fn media_rules_are_checked_only_while_they_apply() {
    for (width, is_rejected) in [("1px", true), ("9999px", false)] {
        let sheet = StylesheetSource {
            id: "media".to_owned(),
            base_url: "https://spinon.invalid/index.html".to_owned(),
            origin: CssOrigin::Author,
            css: format!("@media (min-width: {width}) {{ div {{ opacity: .5 }} }}"),
        };
        let styles = compute_runtime_root_html_text_paint_cascade_with_stylesheets(
            &view_for_inline_style("").0,
            &[sheet],
            CssViewport::C04_FIXTURE,
            Default::default(),
        );
        assert_eq!(styles.is_err(), is_rejected, "{width}");
    }
}

#[test]
fn logical_properties_are_still_rejected_before_the_cascade() {
    let (view, node): (_, NodeId) = view_for_inline_style("margin-inline-start: 4px");
    assert_eq!(
        first_unsupported_runtime_root_html_text_paint_inline_property(&view),
        Some((node, "margin-inline-start".to_owned()))
    );
}

#[test]
fn pseudo_elements_that_would_change_the_screen_are_rejected() {
    let compute = |css: &str| {
        let sheet = StylesheetSource {
            id: "pseudo".to_owned(),
            base_url: "https://spinon.invalid/index.html".to_owned(),
            origin: CssOrigin::Author,
            css: css.to_owned(),
        };
        compute_runtime_root_html_text_paint_cascade_with_stylesheets(
            &view_for_inline_style("").0,
            &[sheet],
            CssViewport::C04_FIXTURE,
            Default::default(),
        )
    };
    for css in [
        "*, *::before, *::after { box-sizing: border-box }",
        "div::before { content: none; color: red }",
        "div::after { content: initial }",
        "::selection { color: red }",
        "input::placeholder { color: gray }",
    ] {
        assert!(compute(css).is_ok(), "{css}");
    }
    for (css, name) in [
        ("div::before { content: 'x' }", "::before"),
        ("div:after { content: '' }", "::after"),
        ("div::before { content: var(--missing) }", "::before"),
        ("@media all { p, li::marker { color: red } }", "::marker"),
        ("p::first-letter { color: red }", "::first-letter"),
    ] {
        let Err(CssCascadeError::UnsupportedAuthorCss { feature, .. }) = compute(css) else {
            panic!("{css}");
        };
        assert!(feature.ends_with(name), "{css} {feature}");
    }
}
