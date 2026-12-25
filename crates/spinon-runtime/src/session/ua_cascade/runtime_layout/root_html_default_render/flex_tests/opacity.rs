//! `opacity`로 자손까지 한 묶음으로 섞는 요소입니다.

const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/opacity.json"
));

#[test]
fn translucent_groups_paint_the_same_pixels_as_chrome() {
    super::rounded_corners::compare_pixels(REFERENCE, 240, [6., 130., 30.]);
}

#[test]
fn translucent_groups_receive_input_like_chrome() {
    let counts = super::input_targets::compare(REFERENCE, |_, target| target);
    assert!(counts.iter().all(|count| *count > 40_000), "{counts:?}");
}

/// `html`의 불투명도는 페이지로 번진 배경까지, `body`의 불투명도는 자신의 상자까지만 적용된다.
#[test]
fn page_backgrounds_follow_the_opacity_of_the_root_element() {
    let reference: serde_json::Value = serde_json::from_str(REFERENCE).unwrap();
    super::colors::compare_pages(&reference, 8, 1.01);
}

#[test]
fn restocked_card_becomes_opaque_without_moving() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c19/root-html-opacity.html"
    ));
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/root-html-opacity.json"
    ));
    let before = r#"<article id="cup" class="out">"#;
    assert_eq!(html.matches(before).count(), 1);
    let changed = html.replace(
        before,
        r#"<article id="cup" class="out" style="opacity:1">"#,
    );
    let measured = |name: &str| !matches!(name, "html" | "body" | "main");
    super::box_baselines::compare_states(html, &changed, scene, measured, &[0, 4, 5, 8, 9]);
}

/// 여덟 단계보다 깊은 묶음은 요소와 속성을 밝혀 거부한다. 인라인 요소도 한 단계로 센다.
#[test]
fn unsupported_opacity_is_reported() {
    let failure = |body: &str| {
        let layout = super::render(&format!("<!doctype html><html><body>{body}</body></html>"));
        layout.error.and_then(|error| error.property)
    };
    let nested = |name: &str, depth: usize| {
        let open = format!(r#"<{name} style="opacity:.9">"#).repeat(depth);
        failure(&format!("{open}글{}", format!("</{name}>").repeat(depth)))
    };
    for name in ["div", "span"] {
        assert_eq!(nested(name, 8), None);
        assert_eq!(nested(name, 9).as_deref(), Some("opacity"));
    }
}
