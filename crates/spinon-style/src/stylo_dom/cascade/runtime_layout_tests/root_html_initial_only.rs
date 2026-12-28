use super::super::{
    CssCascadeError, CssViewport, compute_runtime_root_html_text_paint_cascade_with_stylesheets,
};
use crate::{CssOrigin, StylesheetSource, StyloDocumentView};

/// 기본 HTML 화면에서 쓰는 view입니다.
fn view_for_inline_style(style: &str) -> (StyloDocumentView, spinon_core::NodeId) {
    let (view, node) = super::view_for_inline_style(style);
    let snapshot = std::sync::Arc::new(view.snapshot().clone());
    let view = StyloDocumentView::new_root_html_shared(snapshot, view.root_handle());
    (view.unwrap(), node)
}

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
        "outline: 2px dashed; outline-color: red; outline-offset: -1px",
        "background: center / cover no-repeat #fff",
        "transform-origin: 0 0",
        "transform: none; filter: none; mix-blend-mode: normal; float: none; position: static",
        "animation: none; transition: none; will-change: auto",
        "vertical-align: baseline; text-shadow: none",
        // 뒤의 선언이 초기값으로 되돌린다.
        "filter: blur(2px); filter: none",
        "--card: #101820; background: var(--card)",
        "--size: 20px; font: var(--size) serif",
        "outline: var(--missing, none)",
        // 숨긴 요소는 그리지 않는다.
        "display: none; filter: blur(2px)",
        "all: unset; display: block",
        "top: 4px; inset: 0",
        // Stylo가 막아 둔 속성도 초기값이면 받는다.
        "text-overflow: ellipsis",
        "appearance: auto",
        "appearance: button",
        "-webkit-appearance: none",
        "appearance: none; zoom: 1; contain: none; scroll-behavior: auto",
        "mask: none; mask-size: cover; backdrop-filter: none",
        "background-clip: content-box; background-attachment: fixed",
        "overscroll-behavior: auto; counter-reset: none; animation-range-start: 10%",
        // 지금은 초기값과 결과가 같거나 스크롤할 상자를 고를 때 쓴다.
        "overscroll-behavior: contain none; scroll-behavior: smooth",
        "scrollbar-width: none; touch-action: manipulation",
        "appearance: button; user-select: none; text-rendering: optimizeLegibility",
        // 따옴표를 넣는 `content`와 그대로 둔 탭, 고칠 수 있는 글이 없다.
        "quotes: none; tab-size: 4; caret-color: red",
    ] {
        assert_eq!(rejected(css), [None, None], "{css}");
    }
    for (css, property, value) in [
        ("filter: blur(2px)", "filter", "blur(2px)"),
        ("float: left", "float", "left"),
        (
            "font: small-caps 16px serif",
            "font-variant-caps",
            "small-caps",
        ),
        ("font-kerning: none", "font-kerning", "none"),
        (
            "background: linear-gradient(red, blue) fixed",
            "background-attachment",
            "화면에 붙은 배경",
        ),
        ("transition: opacity .2s", "transition-duration", "0.2s"),
        ("transition: opacity 0s 1s", "transition-delay", "1s"),
        ("animation: spin 1s", "animation-name", "spin"),
        ("outline: 1px auto", "outline-style", "auto"),
        (
            "text-rendering: geometricPrecision",
            "text-rendering",
            "geometricprecision",
        ),
        ("backdrop-filter: blur(2px)", "backdrop-filter", "blur(2px)"),
        ("contain: paint", "contain", "paint"),
        ("counter-increment: item", "counter-increment", "item 1"),
        ("scrollbar-width: thin", "scrollbar-width", "thin"),
        ("touch-action: pan-y", "touch-action", "pan-y"),
        ("text-underline-offset: 2px", "text-underline-offset", "2px"),
        ("text-orientation: upright", "text-orientation", "upright"),
        ("zoom: 2", "zoom", "2"),
        (
            "--depth: 80px; transform: perspective(var(--depth))",
            "transform",
            "perspective(80px)",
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

/// CSS 변수를 풀어 얻은 회전은 상자의 가운데를 고정하고 두 축을 함께 돌린다.
#[test]
fn custom_property_turns_both_axes_around_the_box_center() {
    let css = "--turn: 4deg; transform: rotate(var(--turn))";
    let sheet = StylesheetSource {
        id: "turn".to_owned(),
        base_url: "https://spinon.invalid/index.html".to_owned(),
        origin: CssOrigin::Author,
        css: format!("div {{ {css} }}"),
    };
    for (inline, sheets) in [("", vec![sheet]), (css, Vec::new())] {
        let (view, node) = view_for_inline_style(inline);
        let styles = compute_runtime_root_html_text_paint_cascade_with_stylesheets(
            &view,
            &sheets,
            CssViewport::C04_FIXTURE,
            Default::default(),
        )
        .unwrap();
        let map = styles
            .elements
            .iter()
            .find(|element| element.node_id == node)
            .and_then(|element| element.transform.as_ref())
            .and_then(|transform| transform.resolve_css_px([40., 20.]))
            .unwrap();
        let (sin, cos) = 4.0_f64.to_radians().sin_cos();
        for (actual, expected) in map.matrix.into_iter().zip([cos, sin, -sin, cos]) {
            assert!((actual - expected).abs() < 1e-6, "{map:?}");
        }
        let [a, b, c, d] = map.matrix;
        let [x, y] = map.shift;
        assert!((20. * a + 10. * c + x - 20.).abs() < 1e-6, "{map:?}");
        assert!((20. * b + 10. * d + y - 10.).abs() < 1e-6, "{map:?}");
    }
}

/// 스타일시트를 그릴 수 있는지 확인한다.
fn compute(css: &str) -> Result<(), CssCascadeError> {
    let sheet = StylesheetSource {
        id: "sheet".to_owned(),
        base_url: "https://spinon.invalid/index.html".to_owned(),
        origin: CssOrigin::Author,
        css: css.to_owned(),
    };
    let styles = compute_runtime_root_html_text_paint_cascade_with_stylesheets(
        &view_for_inline_style("").0,
        &[sheet],
        CssViewport::C04_FIXTURE,
        Default::default(),
    );
    styles.map(|_| ())
}

#[test]
fn grouped_rules_are_checked_only_while_they_apply() {
    for css in [
        // 크기를 조회할 상위 상자가 없어 규칙 안의 선언을 적용하지 않는다.
        "@container (min-width: 1px) { div { color: red; filter: blur(2px) } }",
        "div { @container (min-width: 1px) { color: red; filter: blur(2px) } }",
        "@media (min-width: 9999px) { div { filter: blur(2px) } }",
        "@media print { div { filter: blur(2px) } }",
        "@media (nonsense) { div { filter: blur(2px) } }",
        // 그리지 못하는 선언을 묻는 조건은 틀리다. 그 안의 규칙은 읽지 않는다.
        "@supports (nonsense: 1) { div { filter: blur(2px) } }",
        "@supports (filter: blur(2px)) { div { filter: blur(2px) } ::marker { color: red } }",
        "@supports (height: stretch) { div { height: stretch } }",
        "@supports (display: contents) { div { display: contents } }",
        "div { @supports not (display: flex) { filter: blur(2px) } }",
        "div { @media print { filter: blur(2px) } color: red }",
        "@layer base, theme; @layer base { div { color: red } }",
        // 인쇄와 움직임에만 쓰는 규칙과 Chrome도 모르는 규칙이다.
        "@page { margin: 1cm } @keyframes turn { to { opacity: 0 } } @nonsense { div { top: 0 } }",
        "@property --size { syntax: '<length>'; inherits: false; initial-value: 1px }",
        "@starting-style { div { opacity: 0 } }",
        "div { @starting-style { opacity: 0 } @nonsense x; @nonsense { top: 0 } color: red }",
    ] {
        assert!(compute(css).is_ok(), "{css} {:?}", compute(css));
    }
    for css in [
        "@media (min-width: 1px) { div { filter: blur(2px) } }",
        "@supports (display: flex) { div { filter: blur(2px) } }",
        "@supports (display: flex) { li::marker { color: red } }",
        "@layer base { @layer inner { div { filter: blur(2px) } } }",
        ":root { &:is(div) { filter: blur(2px) } }",
        ":root { li::marker { color: red } }",
        "div { p { color: red } filter: blur(2px) }",
        "div { @media (min-width: 1px) { filter: blur(2px) } }",
        "@container style(--active: true) { div { color: red } }",
        "div { @container style(--active: true) { color: red } }",
        "div { @starting-style { opacity: 0 } filter: blur(2px) }",
        "@counter-style dots { system: cyclic; symbols: '*' }",
        "@font-face { font-family: a; src: url(a.ttf) }",
        "@import 'a.css';",
        "@namespace a url(https://spinon.invalid/a);",
        "@scope (div) { p { color: red } }",
    ] {
        assert!(compute(css).is_err(), "{css}");
    }
}

#[test]
fn logical_properties_set_the_physical_side_of_the_writing_direction() {
    let computed = |css: &str| {
        let (view, node) = view_for_inline_style(css);
        let styles = compute_runtime_root_html_text_paint_cascade_with_stylesheets(
            &view,
            &[],
            CssViewport::C04_FIXTURE,
            Default::default(),
        )
        .unwrap();
        let mut elements = styles.elements.iter();
        elements
            .find(|element| element.node_id == node)
            .unwrap()
            .clone()
    };
    for (logical, left_to_right, right_to_left) in [
        (
            "margin-inline-start: 4px",
            "margin-left: 4px",
            "margin-right: 4px",
        ),
        (
            "padding-inline: 1px 5%",
            "padding: 0 5% 0 1px",
            "padding: 0 1px 0 5%",
        ),
        (
            "margin-block: 3px calc(1px + 2%)",
            "margin: 3px 0 calc(1px + 2%)",
            "margin: 3px 0 calc(1px + 2%)",
        ),
        (
            "inline-size: calc(50% - 3px); max-block-size: 9px",
            "width: calc(50% - 3px); max-height: 9px",
            "width: calc(50% - 3px); max-height: 9px",
        ),
        (
            "border-inline-start: 2.4px solid red",
            "border-left: 2.4px solid red",
            "border-right: 2.4px solid red",
        ),
        (
            "border-inline-width: 2.4px 3.6px; border-style: solid",
            "border-width: 3px 3.6px 3px 2.4px; border-style: solid",
            "border-width: 3px 2.4px 3px 3.6px; border-style: solid",
        ),
        (
            "--w: 1.7px; border-block: var(--w) solid",
            "--w: 1.7px; border-top: 1.7px solid; border-bottom: 1.7px solid",
            "--w: 1.7px; border-top: 1.7px solid; border-bottom: 1.7px solid",
        ),
        // 나중에 쓴 선언이 이긴다.
        (
            "margin-left: 9px; margin-inline: 2px",
            "margin: 0 2px",
            "margin: 0 2px",
        ),
        (
            "margin-inline: 2px; margin-left: 9px",
            "margin: 0 2px 0 9px",
            "margin: 0 2px 0 9px",
        ),
        (
            "border-inline-start: 5px solid; border-left: 2px solid",
            "border-left: 2px solid",
            "border-left: 2px solid; border-right: 5px solid",
        ),
    ] {
        for (direction, physical) in [("ltr", left_to_right), ("rtl", right_to_left)] {
            let [actual, expected] =
                [logical, physical].map(|css| computed(&format!("direction: {direction}; {css}")));
            assert_eq!(actual, expected, "{direction}; {logical}");
        }
    }
}

/// 보통 요소의 `content`는 그림일 때만 화면을 바꾼다.
#[test]
fn a_picture_that_would_replace_an_element_is_rejected() {
    for found in rejected("content: url(https://spinon.invalid/a.png)") {
        assert_eq!(found.map(|(property, _)| property), Some("content"));
    }
    assert_eq!(rejected("content: 'x'"), [None, None]);
}

#[test]
fn pseudo_elements_that_would_change_the_screen_are_rejected() {
    for css in [
        "*, *::before, *::after { box-sizing: border-box }",
        "div::before { content: none; color: red }",
        "div::after { content: initial }",
        "div::before { content: 'x'; clear: both }",
        "div:after { content: '' }",
        "div::before { content: var(--missing) }",
        "div { content: 'x'; clear: left }",
        "::selection { color: red }",
        "input::placeholder { color: gray }",
    ] {
        assert!(compute(css).is_ok(), "{css}");
    }
    for (css, name) in [
        ("@media all { p, li::marker { color: red } }", "::marker"),
        ("p::first-letter { color: red }", "::first-letter"),
    ] {
        let Err(CssCascadeError::UnsupportedAuthorCss { feature, .. }) = compute(css) else {
            panic!("{css}");
        };
        assert!(feature.ends_with(name), "{css} {feature}");
    }
}

#[test]
fn variation_fallback_requires_an_undefined_property_across_the_document() {
    let compute = |value: &str, other: &str, inline: &str| {
        let (view, _) = view_for_inline_style(inline);
        let sheets = [
            format!("@layer base {{ div {{ font-variation-settings: {value} }} }}"),
            other.to_owned(),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, css)| StylesheetSource {
            id: format!("page-{i}"),
            base_url: "https://spinon.invalid/index.html".to_owned(),
            origin: CssOrigin::Author,
            css,
        })
        .collect::<Vec<_>>();
        compute_runtime_root_html_text_paint_cascade_with_stylesheets(
            &view,
            &sheets,
            CssViewport::C04_FIXTURE,
            Default::default(),
        )
    };
    let default = "var(--axes, normal)";
    for (value, sheet) in [
        (default, ""),
        (
            "VAR(--axes, /**/ NORMAL) !important",
            "div { --Axes: 'wght' 600 }",
        ),
        (r"var(--\61 xes, normal)", "/* --axes: 'wght' 900 */"),
    ] {
        let result = compute(value, sheet, "").unwrap();
        assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
    }
    for (value, sheet, inline) in [
        (default, ":root { --axes: 'wght' 800 }", ""),
        (
            default,
            r"@media (width > 0px) { div { --\61 xes: normal } }",
            "",
        ),
        (
            default,
            "@property --axes { syntax:'*'; inherits:false; initial-value:'wght' 600 }",
            "",
        ),
        (default, "", "--axes:'wght' 700"),
        ("var(--axes)", "", ""),
        ("var(--axes, normal, 'wght' 500)", "", ""),
        ("var(--axes, normal) 'wdth' 90", "", ""),
        ("var(--axes, var(--other, normal))", "", ""),
        ("var(--axes, 'wght' 600)", "", ""),
    ] {
        assert!(
            matches!(
                compute(value, sheet, inline),
                Err(CssCascadeError::AuthorStylesheetDiagnostic { stylesheet_id, message, .. })
                    if stylesheet_id == "page-0" && message.contains("font-variation-settings")
            ),
            "{value} {sheet} {inline}"
        );
    }
    let deep = format!(
        "{}div {{ --axes: normal }}{}",
        "@media all {".repeat(65),
        "}".repeat(65)
    );
    assert!(compute(default, &deep, "").is_err());
    assert!(compute(default, "", "").is_ok());
}
