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
        for (b, i) in scene.boxes()[2..33].iter().zip((0..32).filter(|&i| i != 4)) {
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
            let grid = scene.boxes()[3].frame_css_px();
            assert_eq!(grid.height(), 94.);
            let label = &scene.boxes()[scene.boxes().len() - 2];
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

#[test]
fn grid_flex_baselines_reject_unknown_basis_and_implicit_rows() {
    let row = grid_row(r#"<div class="small">H</div>"#, "baseline");
    let margin = row.replace(
        r#"class="small""#,
        r#"class="small" style="margin-top:8px""#,
    );
    let cases = [
        margin.replace("margin-top:8px", "margin-top:-2px"),
        margin.replace("margin-top:8px", "margin-left:8px"),
        margin.replace("margin-top:8px", "margin-top:5%"),
        margin.replace("margin-top:8px", "padding-top:8px"),
        margin
            .replace(r#"<div class="row" style="align-items:baseline">"#, "<div>")
            .replace("width:148px;", "height:94px;width:148px;"),
        row.replace("52px 38px", "50% 38px"),
        row.replace("52px 38px", "1fr 38px"),
        row.replace(
            "width:148px; grid-template-columns",
            "width:auto; grid-template-columns",
        ),
        row.replace("52px 38px", "52px")
            .replace("28px 40px", "28px")
            .replace(
                r#"<div class="small">H</div>"#,
                r#"<div class="small">H</div><div class="small">H</div>"#,
            ),
    ];
    let properties = [
        "margin-top",
        "margin-left",
        "margin-top",
        "padding-top",
        "margin-top",
        "height",
        "height",
        "width basis",
        "grid-auto-rows",
    ];
    assert_eq!(properties.len(), cases.len());
    for (source, expected) in cases.into_iter().zip(properties) {
        let (session, _) = crate::RuntimeSession::new_runtime_gpu_with_root_html(&source).unwrap();
        session
            .set_root_html_environment(360., 650., 1., spinon_style::CssMediaEnvironment::MOBILE)
            .unwrap();
        let snapshot = session.wait_for_layout_snapshot(std::time::Duration::from_secs(5));
        assert_eq!(
            snapshot.state,
            crate::RuntimeLayoutState::Failed,
            "{snapshot:?}"
        );
        assert!(snapshot.completed.is_none());
        let error = snapshot.error.unwrap();
        if expected == "width basis" {
            assert_eq!(error.code, "layout_failed");
            assert!(
                error.property.as_deref().unwrap().contains(expected),
                "{error:?}"
            );
        } else {
            assert_eq!(error.code, "unsupported_computed_value");
            assert_eq!(error.property.as_deref(), Some(expected), "{error:?}");
        }
    }
}
