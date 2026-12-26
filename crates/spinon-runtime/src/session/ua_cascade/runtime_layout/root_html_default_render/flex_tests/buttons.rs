//! 꾸미지 않은 버튼과 일부만 꾸민 버튼을 Chrome과 비교합니다.

use std::sync::Arc;

use spinon_core::{HostNodeKind, StyleRevision};
use spinon_style::{ComputedElementStyle, StyloDocumentView};

use super::inline_relative::{compare_hits, compare_pages};
use super::{HostDocumentBridge, collect_runtime_author_stylesheets};

const PAGES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/button-pages.json"
));

/// 배치하기 전의 스타일입니다. 아직 그리지 못하는 요소가 있어도 계산합니다.
fn styles_of(html: &str) -> Vec<(String, ComputedElementStyle)> {
    let bridge = HostDocumentBridge::new_with_root_html(html).unwrap();
    let snapshot = Arc::new(bridge.snapshot());
    let root = snapshot.root_children().next().unwrap();
    let view = StyloDocumentView::new_root_html_shared(Arc::clone(&snapshot), root).unwrap();
    let sheets = collect_runtime_author_stylesheets(&snapshot).unwrap();
    let styles = spinon_style::compute_runtime_root_html_text_paint_cascade_with_stylesheets(
        &view,
        &sheets,
        super::screen(400., 1.),
        StyleRevision::INITIAL,
    );
    let mut ids = std::collections::BTreeMap::new();
    let mut pending = vec![root];
    while let Some(handle) = pending.pop() {
        if let HostNodeKind::Element(element) = snapshot.node(handle).unwrap().kind() {
            let mut attributes = element.attributes().iter();
            let id = attributes.find(|(name, _)| name.local_name() == "id");
            let id = id.map(|(_, value)| value.to_string_lossy());
            ids.insert(handle.id(), id.unwrap_or_default());
        }
        pending.extend(snapshot.children(handle).unwrap());
    }
    let styles = styles.unwrap();
    let styles = styles.elements.iter();
    let named = styles.map(|style| (ids[&style.node_id].clone(), style.clone()));
    named.filter(|(id, _)| !id.is_empty()).collect()
}

fn button_style(style: &str) -> ComputedElementStyle {
    let html = format!(r#"<!doctype html><button id="a" style="{style}">X</button>"#);
    styles_of(&html).remove(0).1
}

/// Chrome 159에서 어느 속성이 기본 모양을 없애는지 하나씩 쟀다.
#[test]
fn only_boxes_drawn_by_the_author_lose_the_native_look() {
    for (style, is_native) in [
        ("", true),
        ("color:red;padding:0;font:inherit", true),
        ("box-shadow:0 0 1px;outline:1px solid;opacity:.5", true),
        ("background-repeat:no-repeat", true),
        ("appearance:auto", true),
        ("appearance:button", true),
        ("appearance:textfield", true),
        ("background-color:revert", true),
        ("background:red;background:revert", true),
        ("border-top-width:revert-layer", true),
        ("appearance:none", false),
        ("-webkit-appearance:none", false),
        ("background:none", false),
        ("background-color:#efefef", false),
        ("background-size:3px", false),
        ("background-position:1px 1px", false),
        ("background-clip:padding-box", false),
        ("border-top-color:#000", false),
        ("border-left-width:2px", false),
        ("border-block-end-width:2px", false),
        ("border-right-style:outset", false),
        ("border-image:none", false),
        ("border-top-left-radius:0", false),
        ("border-start-start-radius:0", false),
        ("background-color:unset", false),
        ("background-color:var(--none)", false),
        ("all:unset", false),
    ] {
        assert_eq!(
            button_style(style).native_button.is_some(),
            is_native,
            "{style}"
        );
    }
}

/// 되돌린 선언은 없는 것과 같다. 다른 규칙이 되살리면 다시 꾸민 버튼이다.
#[test]
fn reverted_rules_do_not_count_as_decoration() {
    let is_native = |css: &str| {
        let html =
            format!(r#"<!doctype html><style>{css}</style><button id="a" class="b">X</button>"#);
        styles_of(&html)[0].1.native_button.is_some()
    };
    assert!(!is_native("button{background:red}"));
    assert!(is_native("button{background:red}.b{background:revert}"));
    assert!(!is_native(
        "button{background:red;border:0}.b{background:revert}"
    ));
    assert!(!is_native(
        "button{background:red!important}.b{background:revert}"
    ));
    let layers = "@layer one{button{background:red}}@layer two{.b{background:";
    assert!(!is_native(&format!("{layers}revert-layer}}}}")));
    assert!(is_native(&format!("{layers}revert}}}}")));
    assert!(is_native("@layer two{.b{background:revert-layer}}"));
    assert!(!is_native(
        "@layer one{.b{background:red}}.b{background:revert-layer}"
    ));
}

/// 단추의 값은 Chrome 159의 UA 스타일시트와 같다.
#[test]
fn default_buttons_have_the_metrics_of_chrome() {
    let style = button_style("");
    let property = |name: &str| style.properties[name].as_str();
    assert_eq!(style.font_size_css_px, 13.3333);
    assert_eq!(style.layout_border.top, 2.);
    for (name, value) in [
        ("padding-top", "1px"),
        ("padding-right", "6px"),
        ("padding-bottom", "1px"),
        ("padding-left", "6px"),
        ("color", "rgb(0, 0, 0)"),
        ("background-color", "rgb(239, 239, 239)"),
        ("font-weight", "400"),
        ("font-style", "normal"),
        ("line-height", "normal"),
        ("text-align", "center"),
    ] {
        assert_eq!(property(name), value, "{name}");
    }
    let looks = |html: &str| {
        let button = styles_of(html)[0].1.native_button.unwrap();
        (button.is_dark, button.is_disabled)
    };
    assert_eq!(
        looks("<!doctype html><button id=a>X</button>"),
        (false, false)
    );
    assert_eq!(
        looks("<!doctype html><button id=a disabled>X</button>"),
        (false, true)
    );
    let dark = r#"<!doctype html><html style="color-scheme:dark">"#;
    assert_eq!(
        looks(&format!("{dark}<button id=a>X</button>")),
        (true, false)
    );
    assert_eq!(
        looks(&format!("{dark}<button id=a disabled>X</button>")),
        (true, true)
    );
    let light = "color-scheme:light";
    assert_eq!(
        looks(&format!(r#"{dark}<button id=a style="{light}">X</button>"#)),
        (false, false)
    );
}

/// `:disabled`와 `:enabled`에 맞는 요소를 Chrome 159에서 쟀다.
#[test]
fn disabled_controls_follow_their_fieldset_and_select() {
    for (html, expected) in [
        (
            r#"<button id="a"></button><button id="b" disabled></button><button id="c" disabled="false"></button><button id="d" DISABLED></button><div id="e" disabled></div><p id="f"></p><fieldset id="g" disabled><button id="h"></button><legend id="i"><button id="j"></button><fieldset id="k"><button id="l"></button></fieldset></legend><legend><button id="m"></button></legend><div><p><button id="n"></button><input id="o"><select id="p"><optgroup id="q" disabled><option id="r"></option></optgroup><optgroup id="s"><option id="t"></option><option id="u" disabled></option></optgroup></select><textarea id="v"></textarea></p><fieldset id="w"><legend><button id="x"></button></legend></fieldset></div></fieldset><select id="y"><optgroup id="z" disabled><option id="aa"></option></optgroup><option id="bb"></option></select><fieldset id="cc"><button id="dd"></button></fieldset><fieldset disabled><div><legend><button id="ee"></button></legend></div></fieldset><a id="ff" href="x" disabled></a>"#,
            "a+ b- c- d- e. f. g- h- i. j+ k+ l+ m- n- o- p- q- r- s- t- u- v- w- x- y+ z- aa- bb+ cc+ dd+ ee- ff.",
        ),
        (
            r#"<select id="a" disabled><option id="b"></option><optgroup id="c"><option id="d"></option></optgroup></select><fieldset disabled><legend><select id="e"><option id="f"></option></select></legend><select id="g"><option id="h"></option></select><option id="i"></option><optgroup id="j"><option id="k"></option></optgroup></fieldset><optgroup id="l" disabled><div><option id="m"></option></div></optgroup><select><optgroup disabled><div><option id="n"></option></div></optgroup></select>"#,
            "a- b- c- d- e+ f+ g- h- i+ j+ k+ l- m- n-",
        ),
    ] {
        let page = format!(
            "<!doctype html><style>*{{color:#000}}:enabled{{color:#010101}}:disabled{{color:#020202}}</style>{html}"
        );
        let mut actual = Vec::new();
        for (id, style) in styles_of(&page) {
            let state = match style.properties["color"].as_str() {
                "rgb(1, 1, 1)" => '+',
                "rgb(2, 2, 2)" => '-',
                _ => '.',
            };
            actual.push(format!("{id}{state}"));
        }
        let expected: Vec<_> = expected.split(' ').collect();
        assert_eq!(actual, expected);
    }
}

/// 엔진이 1/64px로 줄인 글자 크기를 적힌 값으로 되돌린다. `em`으로 적은 길이도 적힌 크기를 따른다.
#[test]
fn font_sizes_are_not_rounded() {
    let html = r#"<!doctype html><style>.r{font-size:20px}.b{font-size:revert}</style>
        <p id="px" style="font-size:13.3333px;padding:.5em">X<b id="inherited">X</b><b id="em" style="font-size:1.1em">X</b></p>
        <p id="percent" style="font-size:77.7%">X</p><p id="calc" style="font-size:calc(1em + .3333px)">X</p>
        <p id="larger" style="font-size:larger">X</p><p id="variable" style="--size:13.3333px;font-size:calc(var(--size) * 1.3)">X</p><p id="ignored" style="font-size:40.3px;font-size:10px">X</p>
        <p id="important" style="font-size:40.3px!important;font-size:10px">X</p><button id="revert" class="r b">X</button>
        <pre id="pre">X</pre><h3><code id="code">X</code><code id="nested" style="font-size:1.1em">X</code></h3>"#;
    let styles = styles_of(html);
    let of = |id: &str| &styles.iter().find(|(name, _)| name == id).unwrap().1;
    for (id, size) in [
        ("px", 13.3333),
        ("inherited", 13.3333),
        ("em", 13.3333 * 1.1),
        ("percent", 16. * 0.777),
        ("calc", 16.3333),
        ("larger", 16. * 1.2),
        ("variable", 13.3333 * 1.3),
        ("ignored", 10.),
        ("important", 40.3),
        ("revert", 13.3333),
        ("pre", 13.),
        ("code", 15.21),
        ("nested", 15.21 * 1.1),
    ] {
        let actual = of(id).font_size_css_px;
        assert!((actual - size).abs() < 0.0005, "{id} {actual} {size}");
    }
    assert_eq!(of("px").properties["padding-top"], "6.66665px");
}

/// Chrome은 돌출된 테두리처럼 복잡한 경로가 많은 화면에서 곡선을 네 점만 찍어 칠한다. 둥근 모서리가 있는 문서에서는
/// 곡선이 그만큼 다를 수 있다.
fn limit(content: &str) -> f64 {
    if content.contains("border-radius") {
        60.
    } else {
        20.
    }
}

#[test]
fn buttons_are_painted_like_chrome() {
    compare_pages(PAGES, [9., 130., 30.], limit);
}

#[test]
fn buttons_are_painted_like_chrome_on_a_phone_screen() {
    let pages = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/button-pages-2.625.json"
    ));
    compare_pages(pages, [10., 130., 30.], limit);
}

#[test]
fn buttons_receive_input_like_chrome() {
    let count = compare_hits(PAGES);
    assert!(count > 40_000, "{count}");
}

/// 잠긴 버튼과 꾸민 버튼의 자리를 두 상태에서 비교하고, 버튼마다 어떤 모양으로 그리는지 본다.
#[test]
fn the_order_screen_locks_and_decorates_buttons() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c28/root-html-buttons.html"
    ));
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/root-html-buttons.json"
    ));
    let mut changed = html.to_owned();
    for (from, to) in [
        (r#"id="less""#, r#"id="less" disabled"#),
        (r#"id="night""#, r#"id="night" disabled"#),
        (r#"class="pay""#, r#"class="pay done""#),
    ] {
        assert_eq!(changed.matches(from).count(), 1, "{from}");
        changed = changed.replace(from, to);
    }
    let measured = |name: &str| matches!(name, "h1" | "article" | "p" | "button");
    super::box_baselines::compare_states(html, &changed, scene, measured, &[3, 4, 9, 12, 17]);
    // 블록인 결제 버튼을 Flex 항목인 다른 버튼보다 먼저 그린다.
    // 밝은 기본 모양(o), 잠긴 모양(x), 어두운 기본 모양(O), 어두운 잠긴 모양(X), CSS로 그린 상자(-)
    for (html, expected) in [(html, "ooo----xOX"), (changed.as_str(), "-xo----xXX")] {
        let (document, input, scene) = super::box_baselines::render(html);
        let looks = scene.boxes().iter().filter_map(|item| {
            let node = document.node(input.node_handles[&item.node_id()])?;
            let HostNodeKind::Element(element) = node.kind() else {
                return None;
            };
            let look = match item.native_button().map(|b| (b.is_dark, b.is_disabled)) {
                Some((false, false)) => 'o',
                Some((false, true)) => 'x',
                Some((true, false)) => 'O',
                Some((true, true)) => 'X',
                None => '-',
            };
            (element.local_name() == "button").then_some(look)
        });
        assert_eq!(looks.collect::<String>(), expected);
    }
}

/// 배율 2.625인 Chrome 159에서 한 글자의 너비와 `line-height:1.5`인 줄의 높이를 화면의 픽셀로 쟀다.
#[test]
fn font_sizes_are_rounded_on_device_pixels() {
    let sizes = [
        (13.3333, 35., 52.5),
        (13.334, 35., 52.5),
        (13.35, 35.0469, 52.5625),
        (12.7, 33.3438, 50.0156),
        (14.3, 37.5312, 56.2969),
        (11., 28.875, 43.3125),
        (10.1, 26.5156, 39.7656),
        (16.1, 42.2656, 63.3906),
        (33.3333, 87.5, 131.25),
        (14.999, 39.375, 59.0625),
        (15.0001, 39.375, 59.0625),
    ];
    let items = sizes.map(|(size, ..)| {
        format!(
            r#"<i style="display:inline-block;font:{size}px/1.5 Ahem;vertical-align:top">X</i>"#
        )
    });
    let html = format!(
        "<!doctype html><html><body>{}</body></html>",
        items.concat()
    );
    let scale = 2.625;
    let (document, _, _, input) = super::prepared_html_on(&html, super::screen(400., scale));
    let scene = super::scene_on(&html, super::screen(400., scale));
    let mut frames = scene.boxes().iter().filter_map(|item| {
        let node = document.node(*input.node_handles.get(&item.node_id())?)?;
        let is_item =
            matches!(node.kind(), HostNodeKind::Element(element) if element.local_name() == "i");
        is_item.then(|| item.frame_css_px())
    });
    for (size, width, height) in sizes {
        let frame = frames.next().unwrap();
        let actual = [frame.width(), frame.height()].map(|side| side * scale);
        let is_same = (actual[0] - width).abs() < 0.002 && (actual[1] - height).abs() < 0.002;
        assert!(is_same, "{size} {actual:?} {width} {height}");
    }
}
