const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c10/flex-grid-fit-rows.html"
));
const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/flex-grid-fit-rows.json"
));

#[test]
fn grid_fit_rows_match_chrome_after_flex_resize() {
    super::grid_rows::compare_row_sizes(
        HTML,
        REFERENCE,
        "width:176px",
        [("narrow", 176), ("wide", 304), ("narrow", 176)],
    );
}

#[test]
fn grid_fit_rows_match_chrome_with_wrap_overflow_and_spans() {
    super::grid_columns::compare_track_cases(HTML, REFERENCE, 1772, 780.);
}

#[test]
fn grid_fit_rows_reject_unsupported_inputs_atomically() {
    let (start, _) = HTML.split_once("<body>").unwrap();
    for (parent, extra, property) in [
        ("", "", "align-items"),
        ("row", "height:50%", "align-items"),
        ("row", "max-height:120px", "align-items"),
        ("row", "row-gap:5%", "row-gap"),
        ("row", "grid-auto-rows:10px", "align-items"),
        (
            "row",
            "grid-template-rows:fit-content(20px)",
            "grid-auto-rows",
        ),
        (
            "row",
            "grid-template-rows:fit-content(calc(10px + 2%)) 32px",
            "grid-template-rows",
        ),
        ("row", "grid-auto-flow:column", "grid-auto-flow"),
        (
            "row",
            "grid-template-rows:1024px 10px fit-content(1e38%)",
            "grid-template-rows",
        ),
        (
            "row",
            "grid-template-rows:fit-content(12px) 2e38px 2e38px",
            "grid-template-rows",
        ),
        (
            "row",
            "grid-template-rows:fit-content(12px) 2e38fr 2e38fr",
            "grid-template-rows",
        ),
        (
            "row",
            "height:1024px;grid-template-rows:20px fit-content(1e38%)",
            "grid-template-rows",
        ),
    ] {
        let html = format!(
            r#"{start}<body><div class="{parent}">
            <div class="grid first" style="grid-template-columns:64px;grid-template-rows:fit-content(24px) 32px;{extra}"><div class="text">H H</div><div class="text">H</div></div>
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
