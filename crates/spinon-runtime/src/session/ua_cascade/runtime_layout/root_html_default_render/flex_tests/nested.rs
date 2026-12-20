use super::{FONT, scene_with_height};
use serde_json::Value;
use sha2::{Digest, Sha256};

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c10/flex-nested-baseline.html"
));
const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/flex-nested-baseline.json"
));

#[test]
fn nested_flex_baselines_match_chrome_through_intermediate_blocks() {
    let hash = |data: &[u8]| {
        Sha256::digest(data)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    };
    let reference: Value = serde_json::from_str(REFERENCE).unwrap();
    assert_eq!(reference["inputSha256"], hash(HTML.as_bytes()));
    assert_eq!(reference["fontSha256"], hash(FONT));
    for (case, width) in [("narrow", 64), ("wide", 112), ("narrow", 64)] {
        let scene = scene_with_height(
            &HTML.replace("width:64px;", &format!("width:{width}px;")),
            650.,
        );
        let expected = &reference[case];
        assert_eq!(scene.boxes().len(), 38);
        assert_eq!(scene.texts().len(), 16);
        let mut count = 0;
        // order:-1인 셋째 행의 주황 항목이 원문보다 먼저 그려진다.
        let mut order = (0..36).filter(|n| *n != 33).collect::<Vec<_>>();
        order.swap(17, 18);
        for (b, i) in scene.boxes()[2..37].iter().zip(order) {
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
                assert_eq!(text.glyphs().len(), 1);
                let baseline = text.origin_y_css_px() + text.glyphs()[0].baseline_y_px() as f32;
                assert_eq!(baseline, lines[0].as_f64().unwrap() as f32, "{case} {i}");
                count += 1;
            }
        }
        assert_eq!(count, 15);
    }
}
