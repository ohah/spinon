use std::sync::Arc;

use spinon_core::{
    AttributeName, DocumentChangeBatch, DocumentOperation, HostDocument, HostParent, OwnerId,
    StyleRevision,
};
use spinon_style::{
    ComputedCssVisibility, ComputedStyleProfile, CssOrigin, StylesheetSource, StyloDocumentView,
    compute_runtime_block_flex_stacking_cascade_with_stylesheets,
};
use spinon_style_to_layout::compute_runtime_style_layout;

use super::c12_4_visibility_hidden::{
    HTML, runtime_inputs, runtime_inputs_with_elements, runtime_inputs_with_stylesheets, viewport,
    visibility_error,
};
use super::overflow_runtime_inputs;

#[test]
fn stacking_opacity_boundary_is_independent_of_visibility_and_declaration_source() {
    for visibility in ["visible", "hidden"] {
        for opacity in ["0", "0.5", "0.999", "1"] {
            for stylesheet in [false, true] {
                let mut parent = "position:static;width:110px;height:60px".to_owned();
                let mut sheets = Vec::new();
                if stylesheet {
                    sheets.push(StylesheetSource {
                        id: "c124-opacity".to_owned(),
                        base_url: "https://spinon.invalid/c124-opacity.css".to_owned(),
                        origin: CssOrigin::Author,
                        css: format!("#c124-node-1 {{ opacity: {opacity} }}"),
                    });
                } else {
                    parent.push_str(&format!(";opacity:{opacity}"));
                }
                let child = format!(
                    "position:absolute;left:20px;top:20px;width:40px;height:40px;visibility:{visibility};background-color:#2866f6"
                );
                let (input, nodes) = runtime_inputs_with_stylesheets(
                    &[
                        "display:block;position:relative;width:120px;height:100px",
                        &parent,
                        &child,
                    ],
                    &[None, Some(0), Some(1)],
                    &sheets,
                );
                let parent_style = input
                    .output
                    .computed_styles
                    .elements
                    .iter()
                    .find(|style| style.node_id == nodes[1])
                    .expect("부모의 계산 스타일");
                assert_eq!(
                    parent_style
                        .stacking_opacity
                        .expect("계산된 투명도")
                        .value(),
                    opacity.parse::<f32>().unwrap()
                );
                let result = super::super::build_runtime_render_snapshot(
                    &input.document,
                    input.root,
                    &input.output,
                    input.current,
                );
                if opacity != "1" {
                    let error = result.expect_err("C12.4는 opacity 그룹을 거부해야 합니다");
                    assert!(matches!(
                        error,
                        crate::StyleRenderError::UnsupportedComputedValue {
                            node,
                            property: "opacity",
                            ..
                        } if node == nodes[1]
                    ));
                    continue;
                }
                let scene = result.expect("opacity 1은 허용해야 합니다");
                let frame = input.output.layout.frames[&nodes[2]];
                assert_eq!([frame.width, frame.height], [40.0, 40.0]);
                assert_eq!(
                    scene.boxes().iter().any(|item| item.node_id() == nodes[2]),
                    visibility == "visible"
                );
                let target = scene.hit_test_css_point(30.0, 30.0).unwrap();
                let expected = if visibility == "visible" { 2 } else { 1 };
                assert_eq!(target.node_id(), nodes[expected]);
            }
        }
    }
}

#[test]
fn static_opacity_parent_with_absolute_child_rejects_before_paint() {
    let inventory: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../tests/fixtures/css/c12/stacking-context-inventory.json"
    ))
    .unwrap();
    let case = inventory["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["id"] == "absolute-owner-vs-opacity-context")
        .expect("정적 부모의 투명도 회귀 장면");
    let mut styles = vec!["display:block;position:relative;width:320px;height:240px"];
    let mut parents = vec![None];
    let entries = case["nodes"].as_array().unwrap();
    for entry in entries {
        styles.push(entry["style"].as_str().unwrap());
        parents.push(Some(if entry["parentId"].is_null() {
            0
        } else {
            1 + entries
                .iter()
                .position(|candidate| candidate["id"] == entry["parentId"])
                .expect("부모 노드")
        }));
    }
    let (input, nodes) = runtime_inputs(&styles, &parents);
    let error = super::super::build_runtime_render_snapshot(
        &input.document,
        input.root,
        &input.output,
        input.current,
    )
    .expect_err("정적 부모의 투명도 그룹은 C12.4 범위 밖입니다");
    assert!(matches!(
        error,
        crate::StyleRenderError::UnsupportedComputedValue {
            node,
            property: "opacity",
            ..
        } if node == nodes[1]
    ));
}

#[test]
fn missing_opacity_is_not_treated_as_opaque() {
    let (mut input, nodes) = runtime_inputs(&["display:block"], &[None]);
    let styles = Arc::make_mut(&mut input.output.computed_styles.elements);
    styles
        .iter_mut()
        .find(|s| s.node_id == nodes[0])
        .unwrap()
        .stacking_opacity = None;
    assert!(matches!(
        super::super::build_runtime_render_snapshot(
            &input.document,
            input.root,
            &input.output,
            input.current,
        ),
        Err(crate::StyleRenderError::MissingComputedProperty {
            node,
            property: "opacity",
        }) if node == nodes[0]
    ));
}

#[test]
fn hidden_visibility_rejects_foreign_namespace_elements() {
    let mut host_document = HostDocument::new().expect("HostDocument");
    let root = host_document.reserve_node_handle().expect("root handle");
    let hidden = host_document.reserve_node_handle().expect("hidden handle");
    let mut batch = DocumentChangeBatch::new(
        OwnerId::new(12_402).expect("owner id"),
        host_document.document_revision(),
    );
    for (handle, namespace, style) in [
        (
            root,
            HTML,
            "display:block;position:relative;width:120px;height:100px",
        ),
        (
            hidden,
            "http://www.w3.org/2000/svg",
            "display:block;width:40px;height:40px;visibility:hidden",
        ),
    ] {
        batch.push(DocumentOperation::CreateElement {
            node: handle,
            namespace: namespace.to_owned(),
            local_name: "div".to_owned(),
        });
        batch.push(DocumentOperation::SetAttribute {
            node: handle,
            name: AttributeName::new(None, "style").expect("style attribute"),
            value: style.to_owned().into(),
        });
        batch.push(DocumentOperation::InsertBefore {
            parent: if handle == root {
                HostParent::Root
            } else {
                HostParent::Node(root)
            },
            node: handle,
            before: None,
        });
    }
    host_document.commit(batch).expect("fixture commit");
    let document = host_document.snapshot();
    let view = StyloDocumentView::new_html_fragment_child_shared(Arc::new(document.clone()), root)
        .expect("Stylo document view");
    let styles = compute_runtime_block_flex_stacking_cascade_with_stylesheets(
        &view,
        &[],
        viewport(),
        StyleRevision::default(),
    )
    .expect("runtime cascade");
    let hidden_style = styles
        .elements
        .iter()
        .find(|style| style.node_id == hidden.id())
        .expect("foreign hidden element receives computed style");
    let error = super::super::validate_hidden_visibility_leaf(
        &document,
        root.id(),
        hidden.id(),
        hidden,
        hidden_style,
        false,
        super::super::HiddenVisibilityValidation {
            profile: ComputedStyleProfile::RuntimeBlockFlexStackingV1,
            frames: &Default::default(),
        },
    )
    .expect_err("foreign-namespace hidden leaves are outside the HTML-only contract");
    visibility_error(error);
}

#[test]
fn foreign_namespace_host_root_accepts_an_html_div_hidden_leaf() {
    let stylesheet = StylesheetSource {
        id: "c124-foreign-host-root-defaults".to_owned(),
        base_url: "https://spinon.invalid/c12-4.css".to_owned(),
        origin: CssOrigin::Author,
        css: "* { display:block;position:relative;width:120px;height:100px; }".to_owned(),
    };
    let (input, nodes) = runtime_inputs_with_elements(
        &[
            "",
            "position:absolute;left:20px;top:20px;width:40px;height:30px;visibility:hidden;background-color:#e5484d",
        ],
        &[None, Some(0)],
        &["svg", "div"],
        &["http://www.w3.org/2000/svg", HTML],
        &[stylesheet],
    );

    let snapshot = super::super::build_runtime_render_snapshot(
        &input.document,
        input.root,
        &input.output,
        input.current,
    )
    .expect("root admission is namespace-agnostic while the candidate remains an HTML div");
    assert!(
        snapshot
            .boxes()
            .iter()
            .any(|render_box| render_box.node_id() == nodes[0])
    );
    assert!(
        snapshot
            .boxes()
            .iter()
            .all(|render_box| render_box.node_id() != nodes[1])
    );
    assert_eq!(
        input.output.layout.frames[&nodes[1]],
        spinon_layout::LayoutFrame {
            x: 20.0,
            y: 20.0,
            width: 40.0,
            height: 30.0,
        }
    );
}

#[test]
fn hidden_visibility_is_rejected_in_the_overflow_clip_profile() {
    let (input, _) = overflow_runtime_inputs(
        &[
            "display:block;position:relative;width:120px;height:100px",
            "width:40px;height:40px;visibility:hidden",
        ],
        &[None, Some(0)],
    );
    visibility_error(
        super::super::build_runtime_render_snapshot(
            &input.document,
            input.root,
            &input.output,
            input.current,
        )
        .expect_err("overflow-clip profile keeps hidden unsupported"),
    );
}

#[test]
fn hidden_visibility_requires_a_valid_layout_frame() {
    let (mut input, nodes) = runtime_inputs(
        &[
            "display:block;position:relative;width:120px;height:100px",
            "width:40px;height:40px;visibility:hidden",
        ],
        &[None, Some(0)],
    );
    input.output.layout.frames.remove(&nodes[1]);

    let error = super::super::build_runtime_render_snapshot(
        &input.document,
        input.root,
        &input.output,
        input.current,
    )
    .expect_err("a hidden leaf without its layout frame must not be published");
    assert!(matches!(
        error,
        crate::StyleRenderError::MissingLayoutFrame(node) if node == nodes[1]
    ));
}

#[test]
fn hidden_visibility_leaf_rejects_a_text_child_before_traversing_it() {
    let mut host_document = HostDocument::new().expect("HostDocument");
    let root = host_document.reserve_node_handle().expect("root handle");
    let hidden = host_document.reserve_node_handle().expect("hidden handle");
    let mut batch = DocumentChangeBatch::new(
        OwnerId::new(12_401).expect("owner id"),
        host_document.document_revision(),
    );
    for (handle, style) in [
        (
            root,
            "display:block;position:relative;width:120px;height:100px",
        ),
        (hidden, "width:40px;height:40px;visibility:hidden"),
    ] {
        batch.push(DocumentOperation::CreateElement {
            node: handle,
            namespace: HTML.to_owned(),
            local_name: "div".to_owned(),
        });
        batch.push(DocumentOperation::SetAttribute {
            node: handle,
            name: AttributeName::new(None, "style").expect("style name"),
            value: style.to_owned().into(),
        });
        batch.push(DocumentOperation::InsertBefore {
            parent: if handle == root {
                HostParent::Root
            } else {
                HostParent::Node(root)
            },
            node: handle,
            before: None,
        });
    }
    host_document.commit(batch).expect("element commit");
    let initial = host_document.snapshot();
    let viewport = viewport();
    let view = StyloDocumentView::new_html_fragment_child_shared(Arc::new(initial.clone()), root)
        .expect("Stylo document view");
    let styles = compute_runtime_block_flex_stacking_cascade_with_stylesheets(
        &view,
        &[],
        viewport,
        StyleRevision::default(),
    )
    .expect("runtime cascade");
    let output =
        compute_runtime_style_layout(&initial, root, styles, viewport).expect("runtime layout");
    let hidden_style = output
        .computed_styles
        .elements
        .iter()
        .find(|style| style.node_id == hidden.id())
        .expect("hidden style");
    assert_eq!(
        hidden_style.stacking_visibility,
        Some(ComputedCssVisibility::Hidden)
    );

    let text = host_document.reserve_node_handle().expect("text handle");
    let mut batch = DocumentChangeBatch::new(
        OwnerId::new(12_401).expect("document owner id"),
        host_document.document_revision(),
    );
    batch.push(DocumentOperation::CreateText {
        node: text,
        data: "hidden child".to_owned().into(),
    });
    batch.push(DocumentOperation::InsertBefore {
        parent: HostParent::Node(hidden),
        node: text,
        before: None,
    });
    host_document.commit(batch).expect("text child commit");
    let with_text_child = host_document.snapshot();
    let frame = output.layout.frames[&hidden.id()];
    let error = super::super::validate_hidden_visibility_leaf(
        &with_text_child,
        root.id(),
        hidden.id(),
        hidden,
        hidden_style,
        false,
        super::super::HiddenVisibilityValidation {
            profile: ComputedStyleProfile::RuntimeBlockFlexStackingV1,
            frames: &[(hidden.id(), frame)].into_iter().collect(),
        },
    )
    .expect_err("a text child makes the hidden element a non-leaf");
    visibility_error(error);
}
