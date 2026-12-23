const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c10/flex-grid-intrinsic-columns.html"
));
const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/flex-grid-intrinsic-columns.json"
));

#[test]
fn grid_intrinsic_columns_match_chrome_after_flex_resize() {
    super::grid_rows::compare_row_sizes(
        HTML,
        REFERENCE,
        "width:176px",
        [("narrow", 176), ("wide", 304), ("narrow", 176)],
    );
}

#[test]
fn grid_intrinsic_columns_match_chrome_with_wrap_overflow_and_spans() {
    super::grid_columns::compare_track_cases(HTML, REFERENCE, 493, 780.);
}
