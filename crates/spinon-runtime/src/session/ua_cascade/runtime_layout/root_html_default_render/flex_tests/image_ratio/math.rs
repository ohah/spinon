use std::sync::Arc;

use spinon_layout::LayoutError;
use spinon_style::ComputedCssMath;
use spinon_style_to_layout::StyleLayoutError;

use super::{
    compare_parents, compare_scene, compare_sizes, prepared_html, verify_missing_or_pending,
};

const MATH_HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c14/image-math-limits.html"
));

#[test]
fn image_math_limits_move_both_axes() {
    compare_scene(
        MATH_HTML,
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/css/references/image-math-limits.json"
        )),
        "width:144px;aspect-ratio:2;max-width:calc(40% - 24px)",
        "width:144px;aspect-ratio:2;max-width:calc(60% - 24px)",
    );
}

#[test]
fn image_math_limits_in_block_grid_and_flex() {
    compare_sizes(
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/css/references/image-math-limits-cases.json"
        )),
        1008,
    );
}

#[test]
fn image_math_limits_use_parent_content_or_grid_area() {
    compare_parents(
        MATH_HTML,
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/css/references/image-math-limits-parents.json"
        )),
        22,
    );
}

#[test]
fn image_math_limits_require_complete_metadata() {
    verify_missing_or_pending(&MATH_HTML.replace(
        "width:144px;aspect-ratio:2;max-width:calc(40% - 24px)",
        "width:72px;height:32px;aspect-ratio:2;max-width:calc(40% - 24px)",
    ));
}

#[test]
fn image_math_limits_reject_missing_or_invalid_expression() {
    let (doc, root, styles, prepared) = prepared_html(MATH_HTML, 780.);
    for missing in [false, true] {
        let mut styles = styles.clone();
        let first = Arc::make_mut(&mut styles.elements)
            .iter_mut()
            .find(|style| style.layout_math_values.contains_key("max-width"))
            .unwrap();
        let expected = first.node_id;
        if missing {
            first.layout_math_values.remove("max-width");
        } else {
            first
                .layout_math_values
                .insert("max-width".into(), ComputedCssMath::Number(2.0));
        }
        let viewport = styles.viewport;
        let error = spinon_style_to_layout::compute_root_html_layout_with_resources(
            &doc,
            root,
            styles,
            viewport,
            prepared.resources().unwrap(),
        )
        .unwrap_err();
        if missing {
            assert!(
                matches!(error, StyleLayoutError::UnsupportedAspectRatioConstraint {
                node, property: "max-width",
            } if node == expected),
                "{error:?}"
            );
        } else {
            assert!(
                matches!(error, StyleLayoutError::Layout(LayoutError::InvalidCssMath {
                node, property: "max-width", ..
            }) if node == expected),
                "{error:?}"
            );
        }
    }
}

const SIZE_MATH_HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c14/image-size-math.html"
));

#[test]
fn image_size_math_move_both_axes() {
    compare_scene(
        SIZE_MATH_HTML,
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/css/references/image-size-math.json"
        )),
        "width:calc(40% - 24px);aspect-ratio:2",
        "width:calc(60% - 24px);aspect-ratio:2",
    );
}

#[test]
fn image_size_math_in_block_grid_and_flex() {
    compare_sizes(
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/css/references/image-size-math-cases.json"
        )),
        1008,
    );
}

#[test]
fn image_size_math_use_parent_content_or_grid_area() {
    compare_parents(
        SIZE_MATH_HTML,
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/css/references/image-size-math-parents.json"
        )),
        22,
    );
}

#[test]
fn image_size_math_require_complete_metadata() {
    verify_missing_or_pending(&SIZE_MATH_HTML.replace(
        "width:calc(40% - 24px);aspect-ratio:2",
        "width:calc(40% - 24px);height:32px;aspect-ratio:2",
    ));
}

#[test]
fn image_size_math_reject_missing_or_invalid_expression() {
    let (doc, root, styles, prepared) = prepared_html(SIZE_MATH_HTML, 780.);
    for missing in [false, true] {
        let mut styles = styles.clone();
        let first = Arc::make_mut(&mut styles.elements)
            .iter_mut()
            .find(|style| style.layout_math_values.contains_key("width"))
            .unwrap();
        let expected = first.node_id;
        if missing {
            first.layout_math_values.remove("width");
        } else {
            first
                .layout_math_values
                .insert("width".into(), ComputedCssMath::Number(2.0));
        }
        let viewport = styles.viewport;
        let error = spinon_style_to_layout::compute_root_html_layout_with_resources(
            &doc,
            root,
            styles,
            viewport,
            prepared.resources().unwrap(),
        )
        .unwrap_err();
        if missing {
            assert!(
                matches!(error, StyleLayoutError::UnsupportedComputedValue {
                node, property: "width", ..
            } if node == expected),
                "{error:?}"
            );
        } else {
            assert!(
                matches!(error, StyleLayoutError::Layout(LayoutError::InvalidCssMath {
                node, property: "width", ..
            }) if node == expected),
                "{error:?}"
            );
        }
    }
}
