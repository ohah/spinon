const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c10/flex-grid-intrinsic-rows.html"
));
const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/flex-grid-intrinsic-rows.json"
));

#[test]
fn grid_intrinsic_rows_match_chrome_after_image_resize() {
    super::grid_rows::compare_row_sizes(
        HTML,
        REFERENCE,
        "width:48px",
        [("narrow", 48), ("wide", 60), ("narrow", 48)],
    );
}

#[test]
fn grid_intrinsic_rows_match_chrome_with_wrap_overflow_and_spans() {
    super::grid_columns::compare_track_cases(HTML, REFERENCE, 164, 780.);
}
