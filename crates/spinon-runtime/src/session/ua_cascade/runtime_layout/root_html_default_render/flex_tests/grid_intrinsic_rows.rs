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

#[test]
fn grid_intrinsic_rows_preserve_unsupported_inputs() {
    let (start, _) = HTML.split_once("<body>").unwrap();
    for (constraints, property) in [
        ("min-height:10px", "align-items"),
        ("max-height:80px", "align-items"),
        ("aspect-ratio:2", "aspect-ratio"),
        ("width:50%", "align-items"),
        ("row-gap:5%", "row-gap"),
        ("grid-auto-rows:10px", "align-items"),
    ] {
        let html = format!(
            r#"{start}<body><div class="row first"><div class="grid first" style="grid-template-rows:40% 1fr;{constraints}"><div class="text">H</div></div></div><main id="app">Spinon</main></body></html>"#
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
fn grid_intrinsic_rows_reject_empty_percentage_track_overflow() {
    let (start, _) = HTML.split_once("<body>").unwrap();
    let html = format!(
        r#"{start}<body><div class="row first"><div class="grid first" style="grid-template-rows:1024px 1e38%"><div class="text">H</div></div></div><main id="app">Spinon</main></body></html>"#
    );
    let snapshot = super::render(&html);
    assert!(snapshot.completed.is_none());
    let error = snapshot.error.unwrap();
    assert_eq!(error.code, "unsupported_computed_value", "{error:?}");
    assert_eq!(error.property.as_deref(), Some("grid-template-rows"));
}
