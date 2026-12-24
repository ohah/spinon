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
    let reference: Value = serde_json::from_str(REFERENCE).unwrap();
    let number = |value: &Value| value.as_i64().unwrap() as i32;
    let [width, height] = [0, 1].map(|index| number(&reference["cell"][index]));
    let step = number(&reference["step"]);
    let style = reference["style"].as_str().unwrap();
    let mut counts = [0; 2];
    for case in reference["cases"].as_array().unwrap() {
        let content = case["html"].as_str().unwrap();
        let html = format!(
            r#"<!doctype html><html><head><style>{style}</style></head><body><address style="overflow:hidden;font-style:normal;width:{width}px;height:{height}px">{content}</address><main id="app">Spinon 루트 HTML</main></body></html>"#
        );
        let (document, _, _, input) = super::prepared_html(&html, 400.);
        let scene = super::scene_with_height(&html, 400.);
        let points = (0..height / step).flat_map(|y| (0..width / step).map(move |x| (x, y)));
        for ((x, y), expected) in points.zip(case["hits"].as_str().unwrap().chars()) {
            let [x, y] = [x, y].map(|at| (at * step + step / 2) as f32);
            let hit = scene.hit_test_css_point(x, y).unwrap();
            let node = document.node(input.node_handles[&hit.node_id()]).unwrap();
            let actual = match node.kind() {
                spinon_core::HostNodeKind::Element(element) => element.local_name(),
                _ => panic!("요소가 아닌 대상"),
            };
            let actual = if actual == "address" {
                '-'
            } else {
                actual.chars().next().unwrap()
            };
            // 장면은 인라인 요소의 입력을 문단에 전달한다.
            let expected = if matches!(expected, 'm' | 'b') && !content.contains("<button") {
                'p'
            } else {
                expected
            };
            assert_eq!(actual, expected, "{content} {x},{y}");
            counts[usize::from(actual == '-')] += 1;
        }
    }
    assert!(counts.iter().all(|count| *count > 4_000), "{counts:?}");
}
