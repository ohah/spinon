use serde_json::Value;

const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/visibility.json"
));

#[test]
fn hidden_elements_paint_the_same_pixels_as_chrome() {
    super::rounded_corners::compare_pixels(REFERENCE, 26, [6., 130., 30.]);
}

#[test]
fn revealed_box_keeps_every_box_in_place() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c08/root-html-visibility.html"
    ));
    let before = r#"<section id="hint">"#;
    assert_eq!(html.matches(before).count(), 1);
    let changed = html.replace(before, r#"<section id="hint" style="visibility:visible">"#);
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/root-html-visibility.json"
    ));
    let reference: Value = serde_json::from_str(scene).unwrap();
    for (state, html) in [("initial", html), ("changed", &changed)] {
        let (_, _, scene) = super::box_baselines::render(html);
        let boxes = super::document_boxes(&scene);
        // html과 body, 그 뒤의 여덟 상자를 차례로 비교한다.
        let samples = reference[state].as_array().unwrap();
        assert_eq!(boxes.len(), samples.len() + 3);
        for (item, sample) in boxes[2..].iter().zip(samples) {
            let frame = item.frame_css_px();
            let actual = [frame.x(), frame.y(), frame.width(), frame.height()];
            for (actual, expected) in actual.iter().zip(sample["box"].as_array().unwrap()) {
                let expected = expected.as_f64().unwrap() as f32;
                assert!((actual - expected).abs() < 0.02, "{state} {sample}");
            }
        }
    }
}

#[test]
fn hidden_elements_let_input_through_like_chrome() {
    let counts = super::input_targets::compare(REFERENCE, |content, target| {
        // 장면은 인라인 요소의 입력을 문단에 전달한다.
        match target {
            'm' | 'b' if !content.contains("<button") => 'p',
            target => target,
        }
    });
    assert!(counts.iter().all(|count| *count > 4_000), "{counts:?}");
}
