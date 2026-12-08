use super::{
    is_invalid_fixed_px_gap_declaration_diagnostic,
    is_invalid_root_html_grid_self_alignment_declaration_diagnostic,
    is_invalid_root_html_named_grid_declaration_diagnostic,
    is_invalid_root_html_negative_fraction_track_diagnostic, supported_media_query_surface,
    supported_root_html_media_query_surface,
};
use crate::stylesheet_registry::{CssOrigin, StylesheetRegistry, StylesheetSource};

#[test]
fn viewport_width_and_height_media_use_css_pixel_lengths() {
    assert!(supported_root_html_media_query_surface(
        "screen and (max-width: 390px) and (min-height: 844px)"
    ));
    assert!(supported_root_html_media_query_surface(
        "(width: 390px), (height: 844px)"
    ));
    assert!(supported_root_html_media_query_surface("(max-width: 0)"));
}

#[test]
fn root_html_invalid_grid_self_alignment_declarations_fall_back_in_css_cascade() {
    for diagnostic in [
        "Unsupported property declaration: 'align-self:left;', OtherInvalidValue",
        "Unsupported property declaration: 'ALIGN-SELF: right !IMPORTANT;', OtherInvalidValue",
        "Unsupported property declaration: 'align-self:top/**/;', OtherInvalidValue",
        "Unsupported property declaration: 'justify-self:bottom;', OtherInvalidValue",
        "Unsupported property declaration: 'JUSTIFY-SELF: top ! important;', OtherInvalidValue",
    ] {
        assert!(
            is_invalid_root_html_grid_self_alignment_declaration_diagnostic(diagnostic),
            "known CSS-invalid self-alignment declaration should be dropped: {diagnostic}"
        );
    }

    for diagnostic in [
        "Unsupported property declaration: 'align-self:center;', OtherInvalidValue",
        "Unsupported property declaration: 'justify-self:left;', OtherInvalidValue",
        "Unsupported property declaration: 'justify-items:top;', OtherInvalidValue",
        "Unsupported property declaration: 'align-self:top;', UnexpectedToken",
        "Unsupported property declaration: 'justify-self:top;', UnexpectedToken",
        "Unsupported property declaration: 'color:top;', OtherInvalidValue",
    ] {
        assert!(
            !is_invalid_root_html_grid_self_alignment_declaration_diagnostic(diagnostic),
            "unmatched diagnostic must remain fail-closed: {diagnostic}"
        );
    }
}

#[test]
fn viewport_media_rejects_unsupported_units_and_invalid_lengths() {
    assert!(!supported_root_html_media_query_surface(
        "(max-width: 24rem)"
    ));
    assert!(!supported_root_html_media_query_surface(
        "(max-width: -1px)"
    ));
    assert!(!supported_root_html_media_query_surface(
        "(orientation: portrait)"
    ));
    for malformed in [
        "width",
        "max-width",
        "screen and",
        "(max-width: 390px) and",
        "(max-width: 390px),",
        "only (max-width: 390px)",
    ] {
        assert!(
            !supported_root_html_media_query_surface(malformed),
            "malformed media query must fail closed: {malformed}"
        );
    }
}

#[test]
fn root_html_gap_recovery_ignores_only_invalid_negative_fixed_px_declarations() {
    for diagnostic in [
        "Unsupported property declaration: 'gap: -1px 10px;', OtherInvalidValue",
        "Unsupported property declaration: 'row-gap: -0.5px;', OtherInvalidValue",
        "Unsupported property declaration: 'column-gap: 10PX -2PX !important;', OtherInvalidValue",
        "Unsupported property declaration: 'GAP: -1PX 10px !IMPORTANT;', OtherInvalidValue",
        "Unsupported property declaration: 'gap: -1px/**/ 10px;', OtherInvalidValue",
        "Unsupported property declaration: 'gap: -1px 10px !/**/IMPORTANT;', OtherInvalidValue",
    ] {
        assert!(
            is_invalid_fixed_px_gap_declaration_diagnostic(diagnostic),
            "negative fixed-px gap declaration should be treated as a discarded CSS declaration: {diagnostic}"
        );
    }

    for diagnostic in [
        "Unsupported property declaration: 'gap: 1px 10px;', OtherInvalidValue",
        "Unsupported property declaration: 'gap: -1em 10px;', OtherInvalidValue",
        "Unsupported property declaration: 'gap: calc(-1px);', OtherInvalidValue",
        "Unsupported property declaration: 'color: bad;', OtherInvalidValue",
        "Unsupported property declaration: 'display: grid;', UnexpectedToken",
    ] {
        assert!(
            !is_invalid_fixed_px_gap_declaration_diagnostic(diagnostic),
            "non-matching CSS parser diagnostic must remain fail-closed: {diagnostic}"
        );
    }
}

#[test]
fn root_html_named_grid_recovery_ignores_invalid_values_only_for_grid_placement_properties() {
    for diagnostic in [
        "Unsupported property declaration: 'grid-template-areas: 1px;', OtherInvalidValue",
        "Unsupported property declaration: 'GRID-AREA: bad;', OtherInvalidValue",
        "Unsupported property declaration: 'grid-row-start: bad;', OtherInvalidValue",
        "Unsupported property declaration: 'grid-column: bad;', OtherInvalidValue",
    ] {
        assert!(
            is_invalid_root_html_named_grid_declaration_diagnostic(diagnostic),
            "CSS-invalid named-grid declaration should be dropped by cascade: {diagnostic}"
        );
    }

    for diagnostic in [
        "Unsupported property declaration: 'grid-template-columns: bad;', OtherInvalidValue",
        "Unsupported property declaration: 'grid-auto-flow: sideways;', OtherInvalidValue",
        "Unsupported property declaration: 'color: bad;', OtherInvalidValue",
        "Unsupported property declaration: 'grid-area: bad;', UnexpectedToken",
    ] {
        assert!(
            !is_invalid_root_html_named_grid_declaration_diagnostic(diagnostic),
            "non-matching diagnostic should remain fail-closed: {diagnostic}"
        );
    }
}

#[test]
fn root_html_negative_fraction_track_recovery_ignores_only_simple_invalid_track_values() {
    for diagnostic in [
        "Unsupported property declaration: 'grid-auto-columns: -1fr;', OtherInvalidValue",
        "Unsupported property declaration: 'GRID-TEMPLATE-ROWS: -1e3FR !IMPORTANT;', OtherInvalidValue",
        "Unsupported property declaration: 'grid-template-columns: -1fr/**/;', OtherInvalidValue",
        "Unsupported property declaration: 'grid-auto-rows: -1fr !/**/IMPORTANT;', OtherInvalidValue",
    ] {
        assert!(
            is_invalid_root_html_negative_fraction_track_diagnostic(diagnostic),
            "a syntax-invalid negative simple fraction should be discarded: {diagnostic}"
        );
    }

    for diagnostic in [
        "Unsupported property declaration: 'grid-auto-columns: 1fr;', OtherInvalidValue",
        "Unsupported property declaration: 'grid-auto-columns: -1px;', OtherInvalidValue",
        "Unsupported property declaration: 'grid-auto-columns: minmax(10px, -1px);', OtherInvalidValue",
        "Unsupported property declaration: 'grid-auto-columns: -1fr 10px;', OtherInvalidValue",
        "Unsupported property declaration: 'grid-template: -1fr;', OtherInvalidValue",
        "Unsupported property declaration: 'color: -1fr;', OtherInvalidValue",
        "Unsupported property declaration: 'grid-auto-columns: -1fr;', UnexpectedToken",
    ] {
        assert!(
            !is_invalid_root_html_negative_fraction_track_diagnostic(diagnostic),
            "non-matching diagnostics must remain fail-closed: {diagnostic}"
        );
    }
}

#[test]
fn viewport_and_os_scheme_media_can_be_combined() {
    assert!(supported_root_html_media_query_surface(
        "screen and (max-width: 390px) and (prefers-color-scheme: dark)"
    ));
}

#[test]
fn runtime_media_policy_allows_only_viewport_and_os_scheme_queries() {
    assert!(supported_root_html_media_query_surface(
        "screen and (max-width: 390px) and (prefers-color-scheme: dark)"
    ));
    assert!(!supported_media_query_surface("(orientation: portrait)"));
    assert!(!supported_media_query_surface("(min-resolution: 2dppx)"));
    assert!(!supported_media_query_surface("(max-width: 390px)"));
}

#[test]
fn root_html_media_allowlist_does_not_change_default_runtime_profile() {
    let mut registry = StylesheetRegistry::new();
    registry
        .append(StylesheetSource {
            id: "root-html-media".to_owned(),
            base_url: "https://spinon.invalid/index.html".to_owned(),
            origin: CssOrigin::Author,
            css: "@media (max-width: 390px) { div { width: 123px; } }".to_owned(),
        })
        .unwrap();

    assert!(
        registry
            .first_unsupported_runtime_author_feature(&["width"], false, true, false)
            .is_some()
    );
    assert!(
        registry
            .first_unsupported_runtime_author_feature_with_media(&["width"])
            .is_none()
    );
}

#[test]
fn root_html_media_allowlist_rejects_unknown_features_and_properties() {
    for css in [
        "@media (orientation: portrait) { div { width: 123px; } }",
        "@media (max-width: 390px) { div { color: red; } }",
    ] {
        let mut registry = StylesheetRegistry::new();
        registry
            .append(StylesheetSource {
                id: "root-html-media-negative".to_owned(),
                base_url: "https://spinon.invalid/index.html".to_owned(),
                origin: CssOrigin::Author,
                css: css.to_owned(),
            })
            .unwrap();

        assert!(
            registry
                .first_unsupported_runtime_author_feature_with_media(&["width"])
                .is_some()
        );
    }
}

#[test]
fn color_scheme_is_admitted_only_by_the_root_html_runtime_profile() {
    let mut registry = StylesheetRegistry::new();
    registry
        .append(StylesheetSource {
            id: "root-html-color-scheme".to_owned(),
            base_url: "https://spinon.invalid/index.html".to_owned(),
            origin: CssOrigin::Author,
            css: ":root { color-scheme: light dark; }".to_owned(),
        })
        .unwrap();

    assert!(
        registry
            .first_unsupported_runtime_author_feature(&["display"], false, true, false)
            .is_some()
    );
    assert!(
        registry
            .first_unsupported_runtime_author_feature_with_media(&["display", "color-scheme"])
            .is_none()
    );
}

#[test]
fn root_html_text_paint_allows_only_currentcolor_border_shorthand_resets() {
    let mut registry = StylesheetRegistry::new();
    registry
        .append(StylesheetSource {
            id: "root-html-zero-border".to_owned(),
            base_url: "https://spinon.invalid/index.html".to_owned(),
            origin: CssOrigin::Author,
            css: ".grid { border: 0; }".to_owned(),
        })
        .unwrap();

    assert!(
        registry
            .first_unsupported_runtime_author_feature_with_media(&[
                "border",
                "border-width",
                "border-style",
                "border-top-width",
                "border-right-width",
                "border-bottom-width",
                "border-left-width",
                "border-top-style",
                "border-right-style",
                "border-bottom-style",
                "border-left-style",
            ])
            .is_some()
    );
    assert_eq!(
        registry.first_unsupported_runtime_root_html_text_paint_author_feature_with_media(&[
            "border",
            "border-width",
            "border-style",
            "border-top-width",
            "border-right-width",
            "border-bottom-width",
            "border-left-width",
            "border-top-style",
            "border-right-style",
            "border-bottom-style",
            "border-left-style",
        ]),
        None,
        "border: 0의 생략 색상은 currentcolor 초기값이어야 한다"
    );

    for css in [
        ".grid { border-color: red; }",
        ".grid { border: 1px solid red; }",
    ] {
        let mut registry = StylesheetRegistry::new();
        registry
            .append(StylesheetSource {
                id: "root-html-explicit-border-color".to_owned(),
                base_url: "https://spinon.invalid/index.html".to_owned(),
                origin: CssOrigin::Author,
                css: css.to_owned(),
            })
            .unwrap();
        assert!(
            registry
                .first_unsupported_runtime_root_html_text_paint_author_feature_with_media(&[
                    "border",
                    "border-width",
                    "border-style",
                    "border-top-width",
                    "border-right-width",
                    "border-bottom-width",
                    "border-left-width",
                    "border-top-style",
                    "border-right-style",
                    "border-bottom-style",
                    "border-left-style",
                ])
                .is_some(),
            "명시적인 border color는 계속 거부해야 한다: {css}"
        );
    }
}

#[test]
fn root_html_text_paint_allows_only_initial_background_shorthand_resets() {
    let mut registry = StylesheetRegistry::new();
    registry
        .append(StylesheetSource {
            id: "root-html-background-shorthand".to_owned(),
            base_url: "https://spinon.invalid/index.html".to_owned(),
            origin: CssOrigin::Author,
            css: ".grid { background: #101820; }".to_owned(),
        })
        .unwrap();

    assert_eq!(
        registry.first_unsupported_runtime_root_html_text_paint_author_feature_with_media(&[
            "background-color",
        ]),
        None,
        "단색 background shorthand의 다른 항은 CSS 초기값이어야 한다"
    );

    for css in [
        ".grid { background-image: url(image.png); }",
        ".grid { background-position: center; }",
    ] {
        let mut registry = StylesheetRegistry::new();
        registry
            .append(StylesheetSource {
                id: "root-html-background-negative".to_owned(),
                base_url: "https://spinon.invalid/index.html".to_owned(),
                origin: CssOrigin::Author,
                css: css.to_owned(),
            })
            .unwrap();
        assert!(
            registry
                .first_unsupported_runtime_root_html_text_paint_author_feature_with_media(&[
                    "background-color",
                ])
                .is_some(),
            "비초기 background 값은 계속 거부해야 한다: {css}"
        );
    }
}

#[test]
fn root_html_canvas_profile_rejects_system_colors_and_their_custom_properties() {
    for css in [
        "body { background-color: Canvas; }",
        "@media (prefers-color-scheme: dark) { body { background-color: CanvasText; } }",
        ":root { --canvas-background: Canvas; } body { background-color: var(--canvas-background); }",
    ] {
        let mut registry = StylesheetRegistry::new();
        registry
            .append(StylesheetSource {
                id: "root-html-system-color".to_owned(),
                base_url: "https://spinon.invalid/index.html".to_owned(),
                origin: CssOrigin::Author,
                css: css.to_owned(),
            })
            .unwrap();

        assert!(
            registry
                .first_unsupported_runtime_root_html_system_color()
                .is_some(),
            "system color must fail closed: {css}"
        );
    }
}

#[test]
fn root_html_canvas_system_color_scanner_ignores_string_contents() {
    let mut registry = StylesheetRegistry::new();
    registry
        .append(StylesheetSource {
            id: "root-html-system-color-string".to_owned(),
            base_url: "https://spinon.invalid/index.html".to_owned(),
            origin: CssOrigin::Author,
            css: ":root { --label: \"Canvas\"; } body { background-color: #123456; }".to_owned(),
        })
        .unwrap();

    assert_eq!(
        registry.first_unsupported_runtime_root_html_system_color(),
        None
    );
}
