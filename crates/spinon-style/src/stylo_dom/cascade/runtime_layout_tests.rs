#[path = "runtime_layout_tests/c04_12_root_html_block_paint.rs"]
mod c04_12_root_html_block_paint;
#[path = "runtime_layout_tests/c07_border.rs"]
mod c07_border;
#[path = "runtime_layout_tests/c10_flex_alignment.rs"]
mod c10_flex_alignment;
#[path = "runtime_layout_tests/c10_flex_wrap.rs"]
mod c10_flex_wrap;
#[path = "runtime_layout_tests/c11_1_root_html_aspect_ratio.rs"]
mod c11_1_root_html_aspect_ratio;
#[path = "runtime_layout_tests/c11_1_root_html_auto_column_list.rs"]
mod c11_1_root_html_auto_column_list;
#[path = "runtime_layout_tests/c11_1_root_html_auto_repeat_percentage_minimum.rs"]
mod c11_1_root_html_auto_repeat_percentage_minimum;
#[path = "runtime_layout_tests/c11_1_root_html_auto_row_list.rs"]
mod c11_1_root_html_auto_row_list;
#[path = "runtime_layout_tests/c11_1_root_html_content_alignment.rs"]
mod c11_1_root_html_content_alignment;
#[path = "runtime_layout_tests/c11_1_root_html_fit_content.rs"]
mod c11_1_root_html_fit_content;
#[path = "runtime_layout_tests/c11_1_root_html_integer_repeat.rs"]
mod c11_1_root_html_integer_repeat;
#[path = "runtime_layout_tests/c11_4_minmax_calc_minimum.rs"]
mod c11_4_minmax_calc_minimum;
#[path = "runtime_layout_tests/c12_absolute.rs"]
mod c12_absolute;
#[path = "runtime_layout_tests/c12_fixed.rs"]
mod c12_fixed;
#[path = "runtime_layout_tests/c18_3_object_fit.rs"]
mod c18_3_object_fit;
#[path = "runtime_layout_tests/root_html_initial_only.rs"]
mod root_html_initial_only;
#[path = "runtime_layout_tests/standard_font.rs"]
mod standard_font;

use std::sync::Arc;

use spinon_core::{AttributeName, DocumentChangeBatch, DocumentOperation, HostDocument, OwnerId};

use super::{
    CssViewport, StyloDocumentView,
    compute_runtime_flex_custom_properties_media_environment_cascade_with_stylesheets,
    compute_runtime_flex_paint_cascade, first_unsupported_runtime_flex_paint_inline_property,
    first_unsupported_runtime_layout_inline_property,
    first_unsupported_runtime_root_html_inline_property,
};
use crate::{ComputedBackgroundPaint, OpaqueCssSrgb};

const HTML: &str = "http://www.w3.org/1999/xhtml";

fn view_for_inline_style(style: &str) -> (StyloDocumentView, spinon_core::NodeId) {
    let mut document = HostDocument::new().unwrap();
    let root = document.reserve_node_handle().unwrap();
    let mut batch =
        DocumentChangeBatch::new(OwnerId::new(31).unwrap(), document.document_revision());
    batch.push(DocumentOperation::CreateElement {
        node: root,
        namespace: HTML.to_owned(),
        local_name: "div".to_owned(),
    });
    batch.push(DocumentOperation::SetAttribute {
        node: root,
        name: AttributeName::new(None, "style").unwrap(),
        value: style.into(),
    });
    batch.push(DocumentOperation::InsertBefore {
        parent: spinon_core::HostParent::Root,
        node: root,
        before: None,
    });
    document.commit(batch).unwrap();
    let view =
        StyloDocumentView::new_html_fragment_child_shared(Arc::new(document.snapshot()), root)
            .unwrap();
    (view, root.id())
}

#[test]
fn root_html_profile_exports_inline_background_color_as_typed_paint() {
    let (view, node) = view_for_inline_style("background-color:#123456");
    assert_eq!(
        first_unsupported_runtime_root_html_inline_property(&view),
        None
    );
    let snapshot =
        compute_runtime_flex_custom_properties_media_environment_cascade_with_stylesheets(
            &view,
            &[],
            CssViewport::C04_FIXTURE,
            Default::default(),
        )
        .unwrap();
    let style = snapshot
        .elements
        .iter()
        .find(|style| style.node_id == node)
        .unwrap();
    assert_eq!(
        style.background_paint,
        Some(ComputedBackgroundPaint::Opaque(OpaqueCssSrgb {
            red: 18,
            green: 52,
            blue: 86,
        }))
    );
}

#[test]
fn root_html_inline_background_image_stays_outside_the_canvas_profile() {
    let (view, node) = view_for_inline_style("background-image:linear-gradient(red,blue)");
    assert_eq!(
        first_unsupported_runtime_root_html_inline_property(&view),
        Some((node, "background-image".to_owned()))
    );
}

#[test]
fn root_html_inline_system_colors_and_custom_property_values_fail_closed() {
    for (style, expected_property) in [
        (
            "background-color: Canvas",
            "CSS system color in background-color",
        ),
        (
            "--canvas-background: Canvas; background-color: var(--canvas-background)",
            "CSS system color in --canvas-background",
        ),
    ] {
        let (view, node) = view_for_inline_style(style);
        assert_eq!(
            first_unsupported_runtime_root_html_inline_property(&view),
            Some((node, expected_property.to_owned()))
        );
    }
}

#[test]
fn runtime_inline_allowlist_accepts_supported_shorthand_expansions() {
    let (view, _) = view_for_inline_style(
        "display:flex;flex:0 1 auto;gap:2px;margin-inline:3px;padding-block:4px;border:2px solid red",
    );
    assert_eq!(
        first_unsupported_runtime_layout_inline_property(&view),
        None
    );
}

#[test]
fn runtime_inline_allowlist_rejects_noninitial_border_image_values() {
    let (view, node) = view_for_inline_style("border:2px solid red;border-image-repeat:round");
    assert_eq!(
        first_unsupported_runtime_layout_inline_property(&view),
        Some((node, "border-image-repeat".to_owned()))
    );
}

#[test]
fn runtime_inline_allowlist_accepts_physical_min_max_size_longhands() {
    let (view, node) = view_for_inline_style(
        "display:flex;min-width:11px;max-width:90%;min-height:calc(10px + 2px);max-height:none",
    );
    assert_eq!(
        first_unsupported_runtime_layout_inline_property(&view),
        None
    );
    let snapshot = super::compute_runtime_flex_layout_cascade(
        &view,
        CssViewport::C04_FIXTURE,
        Default::default(),
    )
    .unwrap();
    let style = snapshot
        .elements
        .iter()
        .find(|style| style.node_id == node)
        .unwrap();
    assert_eq!(style.properties["min-width"], "11px");
    assert_eq!(style.properties["max-width"], "90%");
    assert_eq!(style.properties["min-height"], "12px");
    assert!(style.layout_math_values.contains_key("min-height"));
    assert_eq!(style.properties["max-height"], "none");
}

#[test]
fn runtime_inline_allowlist_reports_valid_unsupported_properties_without_values() {
    let (view, root) = view_for_inline_style("display:block;color:rgb(1,2,3)");
    assert_eq!(
        first_unsupported_runtime_layout_inline_property(&view),
        Some((root, "color".to_owned()))
    );
}

#[test]
fn runtime_inline_allowlist_rejects_unknown_custom_properties() {
    let (view, root) = view_for_inline_style("display:block;--theme-color:red");
    assert_eq!(
        first_unsupported_runtime_layout_inline_property(&view),
        Some((root, "--theme-color".to_owned()))
    );
}

#[test]
fn runtime_inline_allowlist_ignores_invalid_declarations_after_css_recovery() {
    let (view, _) = view_for_inline_style("display:block;color:nope");
    assert_eq!(
        first_unsupported_runtime_layout_inline_property(&view),
        None
    );
    let snapshot = super::compute_runtime_flex_layout_cascade(
        &view,
        CssViewport::C04_FIXTURE,
        Default::default(),
    )
    .unwrap();
    assert_eq!(snapshot.diagnostics.len(), 1);
}

#[test]
fn runtime_paint_profile_accepts_only_background_color_beyond_layout_properties() {
    let (view, _) = view_for_inline_style(
        "display:flex;width:51px;height:31px;gap:11px;background-color:#3366ff",
    );
    assert_eq!(
        first_unsupported_runtime_flex_paint_inline_property(&view),
        None
    );
    assert_eq!(
        first_unsupported_runtime_layout_inline_property(&view),
        Some((view.root_handle().id(), "background-color".to_owned()))
    );
}

#[test]
fn runtime_paint_profile_preserves_opaque_and_transparent_computed_paint() {
    let (opaque_view, opaque_node) =
        view_for_inline_style("display:block;width:51px;height:31px;background-color:#3366ff");
    let opaque = compute_runtime_flex_paint_cascade(
        &opaque_view,
        CssViewport::C04_FIXTURE,
        Default::default(),
    )
    .unwrap();
    let opaque_style = opaque
        .elements
        .iter()
        .find(|style| style.node_id == opaque_node)
        .unwrap();
    assert_eq!(
        opaque_style.properties["background-color"],
        "rgb(51, 102, 255)"
    );
    assert_eq!(
        opaque_style.background_paint,
        Some(crate::ComputedBackgroundPaint::Opaque(
            crate::OpaqueCssSrgb {
                red: 51,
                green: 102,
                blue: 255,
            }
        ))
    );

    let (transparent_view, transparent_node) =
        view_for_inline_style("display:block;width:41px;height:31px;background-color:transparent");
    let transparent = compute_runtime_flex_paint_cascade(
        &transparent_view,
        CssViewport::C04_FIXTURE,
        Default::default(),
    )
    .unwrap();
    let transparent_style = transparent
        .elements
        .iter()
        .find(|style| style.node_id == transparent_node)
        .unwrap();
    assert_eq!(
        transparent_style.properties["background-color"],
        "rgba(0, 0, 0, 0)"
    );
    assert_eq!(
        transparent_style.background_paint,
        Some(crate::ComputedBackgroundPaint::Transparent)
    );
}

#[test]
fn runtime_paint_profile_rejects_partial_alpha_and_keeps_layout_profile_strict() {
    let (view, node) = view_for_inline_style(
        "display:block;width:51px;height:31px;background-color:rgba(1, 2, 3, 0.5)",
    );
    let error =
        compute_runtime_flex_paint_cascade(&view, CssViewport::C04_FIXTURE, Default::default())
            .unwrap_err();
    assert!(error.to_string().contains("alpha가 0 또는 1이 아닙니다"));
    assert_eq!(
        first_unsupported_runtime_layout_inline_property(&view),
        Some((node, "background-color".to_owned()))
    );
}
#[path = "runtime_layout_tests/c19_1_color.rs"]
mod c19_1_color;
