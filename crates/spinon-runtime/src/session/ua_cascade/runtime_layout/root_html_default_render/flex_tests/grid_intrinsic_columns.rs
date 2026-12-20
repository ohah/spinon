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

#[test]
fn grid_intrinsic_columns_reject_unsupported_combinations() {
    let (start, _) = HTML.split_once("<body>").unwrap();
    for (class, extra, property) in [
        ("", "", "align-items"),
        ("row", "width:50%", "align-items"),
        ("row", "min-width:1px", "align-items"),
        ("row", "column-gap:10%", "column-gap"),
        (
            "row",
            "grid-template-rows:minmax(30px, auto);grid-auto-rows:10px",
            "align-items",
        ),
        (
            "row",
            "grid-template-columns:fit-content(72px) auto;grid-template-rows:fit-content(40px);max-height:48px",
            "align-items",
        ),
        ("row", "grid-auto-columns:16px", "align-items"),
        ("row", "align-content:center", "align-content"),
        ("row", "justify-items:baseline", "justify-items"),
    ] {
        let html = format!(
            r#"{start}<body>
            <div class="{class}"><div class="grid first" style="grid-template-columns:max-content auto;grid-template-rows:40px;{extra}"><div class="text">H</div></div></div>
            <main id="app">Spinon</main></body></html>"#
        );
        let snapshot = super::render(&html);
        assert!(snapshot.completed.is_none(), "{class} {extra}");
        let error = snapshot.error.unwrap();
        assert_eq!(
            error.code, "unsupported_computed_value",
            "{class} {extra} {error:?}"
        );
        assert_eq!(
            error.property.as_deref(),
            Some(property),
            "{class} {extra} {error:?}"
        );
    }
}

#[test]
fn grid_intrinsic_columns_require_explicit_rows_and_finite_percentages() {
    let (start, _) = HTML.split_once("<body>").unwrap();
    for (columns, property) in [
        ("max-content", "grid-auto-rows"),
        ("auto 1024px 1e38%", "grid-template-columns"),
    ] {
        let html = format!(
            r#"{start}<body>
            <div class="row"><div class="grid first" style="grid-template-columns:{columns};grid-template-rows:40px"><div class="text">H</div><div class="text">H</div></div></div>
            <main id="app">Spinon</main></body></html>"#
        );
        let snapshot = super::render(&html);
        assert!(snapshot.completed.is_none(), "{columns}");
        let error = snapshot.error.unwrap();
        assert_eq!(
            error.code, "unsupported_computed_value",
            "{columns} {error:?}"
        );
        assert_eq!(
            error.property.as_deref(),
            Some(property),
            "{columns} {error:?}"
        );
    }
}
