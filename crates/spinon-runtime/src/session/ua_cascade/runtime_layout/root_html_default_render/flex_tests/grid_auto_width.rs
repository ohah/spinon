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

#[test]
fn shrink_to_fit_items_keep_the_width_measured_before_the_row_height() {
    // 행의 높이가 100px로 정해지면 안쪽 Grid의 행은 1개에서 3개로 늘지만, Chrome 159는 행이
    // 1개일 때 잰 너비를 그대로 쓴다. 행의 높이가 처음부터 정해져 있으면 행 3개로 너비를 잰다.
    let cells = "<div></div>".repeat(4);
    for (style, rows, width) in [
        ("justify-self:center", "auto", 80.),
        ("justify-self:end", "auto", 80.),
        ("margin:0 auto", "auto", 80.),
        ("width:fit-content", "auto", 80.),
        ("justify-self:center", "100px", 40.),
    ] {
        let html = format!(
            r#"<!doctype html><html><body style="margin:0"><div style="display:grid;width:200px;grid-template:{rows} / auto 1fr"><div style="display:grid;{style};grid-auto-flow:column;grid-auto-columns:20px;grid-template-rows:repeat(auto-fill,30px)">{cells}</div><div style="height:100px"></div></div></body></html>"#
        );
        let scene = super::scene_for(&html);
        let frames: Vec<_> = super::document_boxes(&scene)
            .iter()
            .map(|item| item.frame_css_px())
            .map(|frame| [frame.x(), frame.y(), frame.width(), frame.height()])
            .collect();
        assert!(
            frames.contains(&[0., 0., width, 100.]),
            "{style} {rows} {frames:?}"
        );
        assert!(
            frames.contains(&[20., 0., 20., 30.]),
            "{style} {rows} {frames:?}"
        );
    }
}
