use serde_json::Value;

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c10/flex-grid-rows.html"
));
const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/flex-grid-rows.json"
));

#[test]
fn grid_rows_match_chrome_at_both_heights() {
    compare_row_sizes(
        HTML,
        REFERENCE,
        "height:104px",
        [("short", 104), ("tall", 124), ("short", 104)],
    );
}

pub(super) fn compare_row_sizes(html: &str, json: &str, target: &str, steps: [(&str, u32); 3]) {
    let reference: Value = serde_json::from_str(json).unwrap();
    let axis = target.split_once(':').unwrap().0;
    for (key, size) in steps {
        let updated = html.replace(target, &format!("{axis}:{size}px"));
        let scene = super::scene_with_height(&updated, 780.);
        let expected = &reference[key];
        assert_eq!(scene.images().len(), 10);
        assert_eq!(scene.texts().len(), 16);
        assert_eq!(scene.boxes().len(), 40);
        for (i, b) in super::document_boxes(&scene)[2..39].iter().enumerate() {
            let r = b.frame_css_px();
            let actual = [r.x(), r.y(), r.width(), r.height()];
            let rect: [f32; 4] = serde_json::from_value(expected["frames"][i].clone()).unwrap();
            assert!(
                actual
                    .into_iter()
                    .zip(rect)
                    .all(|(a, b)| (a - b).abs() <= 1. / 64.),
                "{key} {i} {actual:?} vs {rect:?}"
            );
            if let Some(lines) = expected["baselines"][i].as_array() {
                let text = scene
                    .texts()
                    .iter()
                    .find(|t| t.node_id() == b.node_id())
                    .unwrap();
                assert_eq!(lines.len(), 2);
                for (glyph, line) in [
                    text.glyphs().first().unwrap(),
                    text.glyphs().last().unwrap(),
                ]
                .into_iter()
                .zip(lines)
                {
                    let y = text.origin_y_css_px() + glyph.baseline_y_px() as f32;
                    assert!(
                        (y - line.as_f64().unwrap() as f32).abs() <= 1. / 64.,
                        "{key} {i} {y} vs {line}"
                    );
                }
            }
        }
    }
}

#[test]
fn grid_rows_measure_automatic_minimums_and_spans() {
    super::grid_columns::compare_track_cases(HTML, REFERENCE, 132, 780.);
}

#[test]
fn grid_rows_outside_flex_or_with_indefinite_percentage_reject_alignment() {
    let (start, _) = HTML.split_once("<body>").unwrap();
    for (display, height, rows) in [
        ("block", "104px", "1fr 1fr"),
        ("block", "auto", "40% 1fr"),
        ("flex", "50%", "1fr 1fr"),
    ] {
        let html = format!(
            r#"{start}<body><div style="display:{display}"><div class="grid first" style="height:{height};grid-template-rows:{rows}"><div class="text">H</div></div></div><main id="app">Spinon</main></body></html>"#
        );
        let snapshot = super::render(&html);
        assert!(snapshot.completed.is_none());
        let error = snapshot.error.unwrap();
        assert_eq!(error.code, "unsupported_computed_value");
        assert_eq!(error.property.as_deref(), Some("align-items"));
    }
}
