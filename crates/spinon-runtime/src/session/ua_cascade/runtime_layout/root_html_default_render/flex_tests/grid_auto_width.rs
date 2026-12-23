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
fn grid_auto_width_never_publishes_an_infinite_position() {
    let (start, _) = HTML.split_once("<body>").unwrap();
    for style in [
        "grid-template-columns:1024px 1e38%;grid-template-rows:40px",
        "grid-template-rows:1024px 1e38%",
    ] {
        for align in ["start", "center", "end", "space-between"] {
            let html = format!(
                r#"{start}<body><div class="row first"><div class="grid first" style="{style};justify-content:{align};align-content:{align}"><div class="text">H</div></div></div><main id="app">Spinon</main></body></html>"#
            );
            let snapshot = super::render(&html);
            let Some(completed) = snapshot.completed else {
                assert_eq!(
                    snapshot.error.unwrap().code,
                    "layout_failed",
                    "{style} {align}"
                );
                continue;
            };
            for frame in completed.frames.iter() {
                assert!(
                    [frame.x, frame.y, frame.width, frame.height]
                        .into_iter()
                        .all(f32::is_finite),
                    "{style} {align} {frame:?}"
                );
            }
        }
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
