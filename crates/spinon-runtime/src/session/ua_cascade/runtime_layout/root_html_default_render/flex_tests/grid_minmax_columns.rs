const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c10/flex-grid-minmax-columns.html"
));
const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/flex-grid-minmax-columns.json"
));

#[test]
fn grid_minmax_columns_match_chrome_after_flex_resize() {
    super::grid_rows::compare_row_sizes(
        HTML,
        REFERENCE,
        "width:176px",
        [("narrow", 176), ("wide", 304), ("narrow", 176)],
    );
}

#[test]
fn grid_minmax_columns_match_chrome_with_wrap_overflow_and_spans() {
    super::grid_columns::compare_track_cases(HTML, REFERENCE, 860, 780.);
}

#[test]
fn grid_minmax_columns_stop_if_the_measurement_overflows() {
    let (start, _) = HTML.split_once("<body>").unwrap();
    let html = format!(
        r#"{start}<body><div class="row">
        <div class="grid first" style="grid-template-columns:minmax(1e38%, 1fr) 1024px;grid-template-rows:40px">
        <div class="text">H H</div><div class="text">H</div></div>
        </div><main id="app">Spinon</main></body></html>"#
    );
    let result = super::render(&html);
    assert!(result.completed.is_none());
    assert_eq!(result.error.unwrap().code, "layout_failed");
}
