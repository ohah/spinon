const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c10/flex-grid-auto-width.html"
));
const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/flex-grid-auto-width.json"
));

#[test]
fn grid_auto_width_match_chrome_after_flex_resize() {
    super::grid_rows::compare_row_sizes(
        HTML,
        REFERENCE,
        "width:216px",
        [("narrow", 216), ("wide", 304), ("narrow", 216)],
    );
}

#[test]
fn grid_auto_width_match_chrome_with_wrap_overflow_and_spans() {
    super::grid_columns::compare_track_cases(HTML, REFERENCE, 220, 780.);
}

#[test]
fn grid_auto_width_preserve_unsupported_inputs() {
    let (start, _) = HTML.split_once("<body>").unwrap();
    for (constraints, property) in [
        ("min-width:10px", "align-items"),
        ("max-width:80px", "align-items"),
        ("aspect-ratio:2", "aspect-ratio"),
        ("width:50%", "align-items"),
        ("column-gap:5%", "column-gap"),
        ("grid-auto-columns:10px", "align-items"),
    ] {
        let html = format!(
            r#"{start}<body><div class="row first"><div class="grid first" style="grid-template-rows:1fr 1fr;grid-template-columns:40% 1fr;{constraints}"><div class="text">H</div></div></div><main id="app">Spinon</main></body></html>"#
        );
        let snapshot = super::render(&html);
        assert!(snapshot.completed.is_none(), "{constraints}");
        let error = snapshot.error.unwrap();
        assert_eq!(
            error.code, "unsupported_computed_value",
            "{constraints} {error:?}"
        );
        assert_eq!(
            error.property.as_deref(),
            Some(property),
            "{constraints} {error:?}"
        );
    }
}

#[test]
fn grid_auto_width_reject_empty_percentage_track_overflow() {
    let (start, _) = HTML.split_once("<body>").unwrap();
    let html = format!(
        r#"{start}<body><div class="row first"><div class="grid first" style="grid-template-columns:1024px 1e38%;grid-template-rows:40px"><div class="text">H</div></div></div><main id="app">Spinon</main></body></html>"#
    );
    let snapshot = super::render(&html);
    assert!(snapshot.completed.is_none());
    let error = snapshot.error.unwrap();
    assert_eq!(error.code, "unsupported_computed_value", "{error:?}");
    assert_eq!(error.property.as_deref(), Some("grid-template-columns"));
}

#[test]
fn grid_auto_width_requires_a_flex_ancestor() {
    let (start, _) = HTML.split_once("<body>").unwrap();
    for columns in ["60px 80px", "1fr 1fr", "50% 1fr"] {
        let html = format!(
            r#"{start}<body><div><div class="grid first" style="grid-template-columns:{columns};grid-template-rows:40px"><div class="text">H</div></div></div><main id="app">Spinon</main></body></html>"#
        );
        let snapshot = super::render(&html);
        assert!(snapshot.completed.is_none());
        let error = snapshot.error.unwrap();
        assert_eq!(
            error.code, "unsupported_computed_value",
            "{columns} {error:?}"
        );
        assert_eq!(error.property.as_deref(), Some("align-items"), "{columns}");
    }
}

#[test]
fn grid_auto_width_rounds_after_adding_the_gap_and_fractional_columns() {
    let (start, _) = HTML.split_once("<body>").unwrap();
    // Chrome 159에서 Ahem으로 측정한 셀 너비와 줄 수입니다.
    for (flex_width, expected_width, expected_lines) in
        [(304, 99.984375, 1), (172, 99.984375, 1), (171, 99., 2)]
    {
        let html = format!(
            r#"{start}<body>
              <div class="row first" style="width:{flex_width}px">
                <div class="grid first" style="grid-template-columns:2fr 1fr;column-gap:5px;grid-template-rows:auto">
                  <div class="text" style="grid-column:1 / 3;grid-row:1 / 2">H H H</div>
                </div>
                <div class="label" style="flex-shrink:0">H</div>
              </div><main id="app">Spinon</main></body></html>"#
        );
        let scene = super::scene_with_height(&html, 780.);
        let text = &super::document_boxes(&scene)[4];
        let frame = text.frame_css_px();
        assert_eq!(
            frame.height(),
            24. * expected_lines as f32,
            "{flex_width} {}",
            frame.width()
        );
        assert!((frame.width() - expected_width).abs() <= 1. / 64.);
        let paragraph = scene
            .texts()
            .iter()
            .find(|p| p.node_id() == text.node_id())
            .unwrap();
        let first = paragraph.glyphs().first().unwrap();
        let last = paragraph.glyphs().last().unwrap();
        assert_eq!(
            first.baseline_y_px() == last.baseline_y_px(),
            expected_lines == 1
        );
    }
}
