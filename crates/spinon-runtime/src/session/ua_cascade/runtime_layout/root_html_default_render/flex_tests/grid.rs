use super::{FONT, scene_with_height};
use serde_json::Value;
use sha2::{Digest, Sha256};

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c10/flex-grid-baseline.html"
));
const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/flex-grid-baseline.json"
));

#[test]
fn grid_flex_baselines_match_chrome_directly_and_through_blocks() {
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
        assert_eq!(scene.boxes().len(), 34);
        assert_eq!(scene.texts().len(), 18);
        let mut count = 0;
        for (b, i) in super::document_boxes(&scene)[2..33]
            .iter()
            .zip((0..32).filter(|&i| i != 4))
        {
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
        assert_eq!(count, 17);
    }
}

fn grid_row(items: &str, align: &str) -> String {
    let (start, _) = HTML.split_once("<body>").unwrap();
    format!(
        r#"{start}<body><div class="row" style="align-items:{align}"><div class="grid">{items}</div><div class="large">H</div></div><main id="app">Spinon</main></body></html>"#
    )
}

#[test]
fn grid_flex_baselines_use_occupied_cells_and_skip_hidden_children() {
    // Chrome의 보조 입력에서 Grid 위쪽부터 큰 H 기준선까지의 거리입니다.
    for (items, expected) in [
        (
            r#"<div class="small" style="grid-row:1/3;grid-column:2/3">H</div><div class="small" style="grid-row:2/3;grid-column:1/2">H</div>"#,
            [18., 18.],
        ),
        (
            r#"<div class="small start">H</div><div class="small start second">H</div>"#,
            [18., 24.],
        ),
        (
            r#"<div class="small start"></div><div class="small end"></div>"#,
            [52., 94.],
        ),
        ("", [94., 94.]),
        (
            r#"<div class="small start" style="margin-bottom:8px">H</div>"#,
            [18., 18.],
        ),
        (r#"<div class="gone"></div>"#, [94., 94.]),
        (
            r#"<div class="small start" style="margin-top:8px">H</div><div class="small right">H</div>"#,
            [26., 18.],
        ),
    ] {
        for (align, expected) in ["baseline", "last baseline"].into_iter().zip(expected) {
            let scene = scene_with_height(&grid_row(items, align), 650.);
            let boxes = super::document_boxes(&scene);
            let grid = boxes[3].frame_css_px();
            assert_eq!(grid.height(), 94.);
            let label = &boxes[boxes.len() - 2];
            let text = scene
                .texts()
                .iter()
                .find(|text| text.node_id() == label.node_id())
                .unwrap();
            let baseline = text.origin_y_css_px() + text.glyphs()[0].baseline_y_px() as f32;
            assert_eq!(baseline - grid.y(), expected, "{items} {align}");
        }
    }
}
