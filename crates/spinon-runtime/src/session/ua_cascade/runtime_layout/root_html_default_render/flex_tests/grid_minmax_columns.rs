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
fn grid_minmax_columns_reject_unsupported_inputs_atomically() {
    let (start, _) = HTML.split_once("<body>").unwrap();
    for (parent, extra, property) in [
        ("", "grid-template-rows:minmax(30px, auto)", "align-items"),
        ("row", "width:50%", "align-items"),
        ("row", "max-width:120px", "align-items"),
        ("row", "column-gap:5%", "column-gap"),
        ("row", "grid-auto-columns:10px", "align-items"),
        (
            "row",
            "grid-template-columns:minmax(0px, 1fr)",
            "grid-auto-rows",
        ),
        (
            "row",
            "max-height:48px;grid-template-rows:fit-content(32px)",
            "align-items",
        ),
        (
            "row",
            "grid-template-columns:minmax(0px, 1fr) auto;grid-auto-flow:column",
            "grid-auto-flow",
        ),
        (
            "row",
            "grid-template-columns:1024px 10px minmax(0px, 1e38%)",
            "grid-template-columns",
        ),
        (
            "row",
            "grid-template-columns:minmax(2e38px, 1fr) minmax(2e38px, 1fr)",
            "grid-template-columns",
        ),
        (
            "row",
            "grid-template-columns:minmax(0px, 2e38fr) minmax(0px, 2e38fr)",
            "grid-template-columns",
        ),
        (
            "row",
            "width:1024px;grid-template-columns:20px minmax(0px, 1e38%)",
            "grid-template-columns",
        ),
    ] {
        let html = format!(
            r#"{start}<body><div class="{parent}">
            <div class="grid first" style="grid-template-columns:minmax(20px, auto) auto;grid-template-rows:40px;{extra}"><div class="text">H H</div><div class="text">H</div></div>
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
