use serde_json::Value;

/// 배경과 선, 목록의 표시도 글줄과 함께 기기의 픽셀에 맞춘다.
#[test]
fn text_boxes_and_lines_paint_the_same_device_pixels_as_chrome() {
    for reference in [
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/css/references/device-text-pixels-2.625.json"
        )),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/css/references/device-text-pixels-3.json"
        )),
    ] {
        super::rounded_corners::compare_pixels(reference, 92, [10., 20., 10.]);
    }
}

#[test]
fn larger_guide_text_moves_every_box_below_it() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c15/root-html-device-lines.html"
    ));
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/root-html-device-lines.json"
    ));
    let before = r#"<article id="guide">"#;
    assert_eq!(html.matches(before).count(), 1);
    let changed = html.replace(
        before,
        r#"<article id="guide" style="font-size:18px;line-height:1.7">"#,
    );
    let measured = |name: &str| matches!(name, "h1" | "h2" | "article" | "p" | "ul" | "li");
    super::box_baselines::compare_states(html, &changed, scene, measured, &[0, 1, 9]);
}

#[test]
fn text_takes_input_for_whole_device_pixels_like_chrome() {
    let reference: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/device-line-positions.json"
    )))
    .unwrap();
    for hits in reference["hits"].as_array().unwrap() {
        let scale = hits["scale"].as_f64().unwrap();
        let sizes: Vec<f64> = serde_json::from_value(hits["sizes"].clone()).unwrap();
        let edges: Vec<[f64; 2]> = serde_json::from_value(hits["edges"].clone()).unwrap();
        let lines: String = sizes
            .iter()
            .map(|size| format!(r#"<p style="font-size:{size}px">X</p>"#))
            .collect();
        let html = format!(
            r#"<!doctype html><html><head><style>body{{margin:0}}p{{margin:0;padding:40px 0;height:0;line-height:0.001}}</style></head><body>{lines}<main id="app">Spinon 루트 HTML</main></body></html>"#
        );
        let scene = super::scene_on(&html, super::screen(1000., scale as f32));
        assert_eq!(edges.len(), sizes.len());
        for (index, [top, bottom]) in edges.into_iter().enumerate() {
            let text = &scene.texts()[index];
            let areas: Vec<_> = text.hit_areas_css_px().collect();
            // 앞의 영역은 줄 상자이다. 여기서는 줄이 낮아서 글자의 영역 안에 있다.
            assert_eq!(areas.len(), 2);
            let area = areas[1];
            let origin = -80. * index as f64 - 40.;
            let edge = |css: f32| (origin + f64::from(css)) * scale;
            let actual = [edge(area.y()), edge(area.y() + area.height())];
            // Chrome은 점을 한 픽셀 크기의 상자로 보아 위쪽에서 한 픽셀 먼저 닿는다.
            for (actual, expected) in actual.iter().zip([top + 1., bottom]) {
                assert!(
                    (actual - expected).abs() < 0.05,
                    "{scale} {} {actual} {expected}",
                    sizes[index]
                );
            }
        }
    }
}
