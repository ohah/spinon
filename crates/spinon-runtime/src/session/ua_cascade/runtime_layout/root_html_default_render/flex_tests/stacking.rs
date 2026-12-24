//! 겹친 상자를 `position`과 `z-index`에 따라 그리는 순서입니다.

const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/stacking.json"
));

#[test]
fn overlapping_boxes_paint_the_same_pixels_as_chrome() {
    super::rounded_corners::compare_pixels(REFERENCE, 274, [6., 130., 30.]);
}

#[test]
fn overlapping_boxes_receive_input_like_chrome() {
    let counts = super::input_targets::compare(REFERENCE, |_, target| target);
    assert!(counts.iter().all(|count| *count > 40_000), "{counts:?}");
}

#[test]
fn raised_card_covers_the_next_card_without_moving_it() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c12/root-html-position.html"
    ));
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/root-html-position.json"
    ));
    let before = r#"<figure id="park">"#;
    assert_eq!(html.matches(before).count(), 1);
    let changed = html.replace(before, r#"<figure id="park" style="z-index:1;left:-20px">"#);
    let measured = |name: &str| !matches!(name, "html" | "body" | "main");
    super::box_baselines::compare_states(html, &changed, scene, measured, &[0, 3, 5, 7, 9]);
}

/// 아직 배치하지 못하는 위치는 요소와 속성을 밝혀 거부한다. 상자가 없는 요소에서는 무시한다.
#[test]
fn unsupported_positions_are_reported_only_when_they_make_a_box() {
    let failure = |body: &str| {
        let layout = super::render(&format!("<!doctype html><html><body>{body}</body></html>"));
        layout.error.and_then(|error| error.property)
    };
    for position in ["absolute", "fixed", "sticky"] {
        let style = format!("position:{position};top:0;left:0");
        let shown = format!(r#"<p style="{style}">글</p>"#);
        let reported = failure(&shown).unwrap();
        assert!(reported.starts_with("position"), "{position} {reported}");
        for hidden in [
            format!(r#"<p style="display:none;{style}">글</p>"#),
            format!(r#"<div hidden>{shown}</div>"#),
        ] {
            assert_eq!(failure(&hidden), None, "{hidden}");
        }
    }
    let inline = r#"<p>글 <span style="position:relative;top:2px">위</span></p>"#;
    assert_eq!(failure(inline).as_deref(), Some("position: relative"));
    for accepted in [
        // `position`이 없으면 자리와 층을 바꾸지 않는다.
        r#"<p style="top:4px;z-index:3">글 <span style="z-index:3">위</span></p>"#,
        r#"<p style="position:relative;top:10%;bottom:4px">글<br style="position:relative">위</p>"#,
    ] {
        assert_eq!(failure(accepted), None, "{accepted}");
    }
}
