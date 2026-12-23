use super::{FONT, scene_with_height};
use serde_json::Value;
use sha2::{Digest, Sha256};

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c10/flex-grid-groups.html"
));
const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/flex-grid-groups.json"
));

#[test]
fn grid_groups_match_chrome_at_both_widths() {
    let hash = |data: &[u8]| {
        Sha256::digest(data)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    };
    let reference: Value = serde_json::from_str(REFERENCE).unwrap();
    assert_eq!(reference["inputSha256"], hash(HTML.as_bytes()));
    assert_eq!(reference["fontSha256"], hash(FONT));
    for (case, width) in [("narrow", 28), ("wide", 72), ("narrow", 28)] {
        let scene = scene_with_height(
            &HTML.replace("columns:28px", &format!("columns:{width}px")),
            650.,
        );
        let expected = &reference[case];
        assert_eq!(scene.boxes().len(), 36);
        assert_eq!(scene.texts().len(), 21);
        let mut count = 0;
        for (i, b) in super::document_boxes(&scene)[2..35].iter().enumerate() {
            let frame = b.frame_css_px();
            let rect: [f32; 4] = serde_json::from_value(expected["frames"][i].clone()).unwrap();
            assert_eq!(
                [frame.x(), frame.y(), frame.width(), frame.height()],
                rect,
                "{case} {i}"
            );
            if let Some(lines) = expected["baselines"][i].as_array() {
                let text = scene
                    .texts()
                    .iter()
                    .find(|t| t.node_id() == b.node_id())
                    .unwrap();
                let first = text.glyphs().first().unwrap();
                let last = text.glyphs().last().unwrap();
                assert_eq!(lines.len(), 2);
                for (glyph, value) in [first, last].into_iter().zip(lines) {
                    let y = text.origin_y_css_px() + glyph.baseline_y_px() as f32;
                    assert_eq!(y, value.as_f64().unwrap() as f32, "{case} {i}");
                }
                count += 1;
            }
        }
        assert_eq!(count, 20);
    }
}

#[test]
fn grid_groups_match_chrome_with_overflow_spans_and_independent_axes() {
    let (start, _) = HTML.split_once("<body>").unwrap();
    let reference: Value = serde_json::from_str(REFERENCE).unwrap();
    let cases = reference["edgeCases"].as_array().unwrap();
    assert_eq!(cases.len(), 50);
    for case in cases {
        let markup = case["scene"].as_str().unwrap();
        let source = format!(r#"{start}<body>{markup}<main id="app">Spinon</main></body></html>"#);
        let scene = scene_with_height(&source, 650.);
        assert_eq!(scene.boxes().len(), 8);
        let expected: [[f32; 2]; 5] = serde_json::from_value(case["ys"].clone()).unwrap();
        for (b, pair) in super::document_boxes(&scene)[2..7].iter().zip(expected) {
            let frame = b.frame_css_px();
            assert_eq!([frame.y(), frame.height()], pair, "{markup}");
        }
    }
}
