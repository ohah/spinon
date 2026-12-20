const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c10/flex-grid-fit-columns.html"
));
const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/flex-grid-fit-columns.json"
));

#[test]
fn grid_fit_columns_match_chrome_after_flex_resize() {
    super::grid_rows::compare_row_sizes(
        HTML,
        REFERENCE,
        "width:176px",
        [("narrow", 176), ("wide", 304), ("narrow", 176)],
    );
}

#[test]
fn grid_fit_columns_match_chrome_with_wrap_overflow_and_spans() {
    super::grid_columns::compare_track_cases(HTML, REFERENCE, 542, 780.);
}

#[test]
fn grid_fit_columns_reject_unsupported_inputs_atomically() {
    let (start, _) = HTML.split_once("<body>").unwrap();
    for (parent, extra, property) in [
        ("", "", "align-items"),
        ("row", "width:50%", "align-items"),
        ("row", "max-width:120px", "align-items"),
        ("row", "column-gap:5%", "column-gap"),
        ("row", "grid-auto-columns:10px", "align-items"),
        (
            "row",
            "grid-template-columns:fit-content(10px)",
            "grid-auto-rows",
        ),
        (
            "row",
            "max-height:48px;grid-template-rows:fit-content(32px)",
            "align-items",
        ),
        (
            "row",
            "grid-template-rows:minmax(30px, auto);grid-auto-rows:10px",
            "align-items",
        ),
        (
            "row",
            "grid-template-columns:fit-content(1e38%) 1024px",
            "grid-template-columns",
        ),
        (
            "row",
            "width:1024px;grid-template-columns:20px fit-content(1e38%)",
            "grid-template-columns",
        ),
    ] {
        let html = format!(
            r#"{start}<body><div class="{parent}">
            <div class="grid first" style="grid-template-columns:fit-content(72px) auto;grid-template-rows:40px;{extra}"><div class="text">H H</div><div class="text">H</div></div>
            </div><main id="app">Spinon</main></body></html>"#
        );
        let result = super::render(&html);
        assert!(result.completed.is_none(), "{parent} {extra}");
        let error = result.error.unwrap();
        assert_eq!(
            error.code, "unsupported_computed_value",
            "{parent} {extra} {error:?}"
        );
        assert_eq!(
            error.property.as_deref(),
            Some(property),
            "{parent} {extra} {error:?}"
        );
    }
}
