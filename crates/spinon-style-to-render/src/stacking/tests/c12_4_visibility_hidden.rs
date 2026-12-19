use std::sync::Arc;

use spinon_core::{
    AttributeName, DocumentChangeBatch, DocumentOperation, HostDocument, HostParent, NodeId,
    OwnerId, StyleRevision,
};
use spinon_render::RuntimePaintCommand;
use spinon_style::{
    CssMediaEnvironment, CssOrigin, CssViewport, StylesheetSource, StyloDocumentView,
    compute_runtime_block_flex_stacking_cascade_with_stylesheets,
};
use spinon_style_to_layout::compute_runtime_style_layout;

use super::RuntimeInputs;
use crate::CurrentLayoutInputs;

pub(super) const HTML: &str = "http://www.w3.org/1999/xhtml";

pub(super) fn viewport() -> CssViewport {
    CssViewport {
        width_css_px: 120.0,
        height_css_px: 100.0,
        device_scale_factor: 1.0,
        environment_revision: Default::default(),
        media_environment: CssMediaEnvironment::MOBILE,
    }
}

pub(super) fn runtime_inputs(
    styles: &[&str],
    parents: &[Option<usize>],
) -> (RuntimeInputs, Vec<NodeId>) {
    runtime_inputs_with_stylesheets(styles, parents, &[])
}

pub(super) fn runtime_inputs_with_stylesheets(
    styles: &[&str],
    parents: &[Option<usize>],
    author_stylesheets: &[StylesheetSource],
) -> (RuntimeInputs, Vec<NodeId>) {
    let local_names = vec!["div"; styles.len()];
    let namespaces = vec![HTML; styles.len()];
    runtime_inputs_with_elements(
        styles,
        parents,
        &local_names,
        &namespaces,
        author_stylesheets,
    )
}

pub(super) fn runtime_inputs_with_elements(
    styles: &[&str],
    parents: &[Option<usize>],
    local_names: &[&str],
    namespaces: &[&str],
    author_stylesheets: &[StylesheetSource],
) -> (RuntimeInputs, Vec<NodeId>) {
    assert_eq!(styles.len(), parents.len());
    assert_eq!(styles.len(), local_names.len());
    assert_eq!(styles.len(), namespaces.len());
    assert!(!styles.is_empty() && parents[0].is_none());

    let mut host_document = HostDocument::new().expect("HostDocument");
    let handles = styles
        .iter()
        .map(|_| host_document.reserve_node_handle().expect("node handle"))
        .collect::<Vec<_>>();
    let mut batch = DocumentChangeBatch::new(
        OwnerId::new(12_400).expect("owner id"),
        host_document.document_revision(),
    );
    for (index, ((handle, style), (local_name, namespace))) in handles
        .iter()
        .zip(styles)
        .zip(local_names.iter().zip(namespaces))
        .enumerate()
    {
        batch.push(DocumentOperation::CreateElement {
            node: *handle,
            namespace: (*namespace).to_owned(),
            local_name: (*local_name).to_owned(),
        });
        batch.push(DocumentOperation::SetAttribute {
            node: *handle,
            name: AttributeName::new(None, "id").expect("id name"),
            value: format!("c124-node-{index}").into(),
        });
        batch.push(DocumentOperation::SetAttribute {
            node: *handle,
            name: AttributeName::new(None, "style").expect("style name"),
            value: (*style).to_owned().into(),
        });
        let parent = parents[index]
            .map(|parent| HostParent::Node(handles[parent]))
            .unwrap_or(HostParent::Root);
        batch.push(DocumentOperation::InsertBefore {
            parent,
            node: *handle,
            before: None,
        });
    }
    host_document.commit(batch).expect("fixture commit");

    let document = host_document.snapshot();
    let root = handles[0];
    let viewport = viewport();
    let view = StyloDocumentView::new_html_fragment_child_shared(Arc::new(document.clone()), root)
        .expect("Stylo document view");
    let computed_styles = compute_runtime_block_flex_stacking_cascade_with_stylesheets(
        &view,
        author_stylesheets,
        viewport,
        StyleRevision::default(),
    )
    .expect("runtime cascade");
    let output = compute_runtime_style_layout(&document, root, computed_styles, viewport)
        .expect("runtime layout");
    let current =
        CurrentLayoutInputs::for_host_document(&document, StyleRevision::default(), viewport);
    let ids = handles.iter().map(|handle| handle.id()).collect();
    (
        RuntimeInputs {
            document,
            root,
            output,
            current,
        },
        ids,
    )
}

pub(super) fn visibility_error(error: crate::StyleRenderError) {
    assert!(
        matches!(
            &error,
            crate::StyleRenderError::UnsupportedComputedValue {
                property: "visibility",
                ..
            }
        ),
        "expected a visibility rejection, got {error:?}"
    );
}

pub(super) fn render_error(styles: &[&str], parents: &[Option<usize>]) -> crate::StyleRenderError {
    let (input, _) = runtime_inputs(styles, parents);
    super::super::build_runtime_render_snapshot(
        &input.document,
        input.root,
        &input.output,
        input.current,
    )
    .expect_err("out-of-profile computed style must fail closed")
}

#[test]
fn hidden_empty_leaf_keeps_its_layout_frame_but_is_absent_from_the_paint_snapshot() {
    let (input, nodes) = runtime_inputs(
        &[
            "display:block;position:relative;width:120px;height:100px;background-color:#111111",
            "position:absolute;left:20px;top:20px;width:40px;height:40px;z-index:1;background-color:#28a745",
            "position:absolute;left:20px;top:20px;width:40px;height:40px;z-index:2;visibility:hidden;background-color:#e5484d",
            "display:none;position:absolute;left:20px;top:20px;width:40px;height:40px;z-index:3;background-color:#2866f6",
        ],
        &[None, Some(0), Some(0), Some(0)],
    );

    let hidden_frame = input
        .output
        .layout
        .frames
        .get(&nodes[2])
        .expect("hidden leaf retains a layout frame");
    assert_eq!(
        [
            hidden_frame.x,
            hidden_frame.y,
            hidden_frame.width,
            hidden_frame.height
        ],
        [20.0, 20.0, 40.0, 40.0]
    );
    let display_none_frame = input
        .output
        .layout
        .frames
        .get(&nodes[3])
        .expect("display:none sibling retains its zero-frame sentinel");
    assert_eq!(
        [
            display_none_frame.x,
            display_none_frame.y,
            display_none_frame.width,
            display_none_frame.height
        ],
        [0.0; 4]
    );

    let snapshot = super::super::build_runtime_render_snapshot(
        &input.document,
        input.root,
        &input.output,
        input.current,
    )
    .expect("empty hidden leaf is supported");
    let painted_nodes = snapshot
        .boxes()
        .iter()
        .map(|render_box| render_box.node_id())
        .collect::<Vec<_>>();
    assert!(painted_nodes.contains(&nodes[0]));
    assert!(painted_nodes.contains(&nodes[1]));
    assert!(!painted_nodes.contains(&nodes[2]));
    assert!(!painted_nodes.contains(&nodes[3]));
    assert_eq!(
        snapshot.hit_test_css_point(30.0, 30.0).unwrap().node_id(),
        nodes[1],
        "overlap hit-testing skips the hidden leaf and selects the visible sibling"
    );

    let (visible_input, visible_nodes) = runtime_inputs(
        &[
            "display:block;position:relative;width:120px;height:100px;background-color:#111111",
            "position:absolute;left:20px;top:20px;width:40px;height:40px;z-index:1;background-color:#28a745",
            "position:absolute;left:20px;top:20px;width:40px;height:40px;z-index:2;visibility:visible;background-color:#e5484d",
            "display:none;position:absolute;left:20px;top:20px;width:40px;height:40px;z-index:3;background-color:#2866f6",
        ],
        &[None, Some(0), Some(0), Some(0)],
    );
    let visible_snapshot = super::super::build_runtime_render_snapshot(
        &visible_input.document,
        visible_input.root,
        &visible_input.output,
        visible_input.current,
    )
    .expect("the same geometry is supported after visibility becomes visible");
    assert_eq!(
        visible_input.output.layout.frames[&visible_nodes[2]], *hidden_frame,
        "visibility-only change must keep the layout frame"
    );
    assert!(has_draw_command(&snapshot, nodes[1]));
    assert!(!has_draw_command(&snapshot, nodes[2]));
    assert!(has_draw_command(&visible_snapshot, visible_nodes[2]));
    assert_eq!(
        visible_snapshot
            .hit_test_css_point(30.0, 30.0)
            .unwrap()
            .node_id(),
        visible_nodes[2],
        "the visible upper box wins hit-testing after the visibility-only change"
    );
}

#[test]
fn visibility_transition_with_same_geometry_updates_paint_and_hit_test() {
    let root_style = "display:block;position:relative;width:120px;height:100px";
    let visible_sibling = "position:absolute;left:20px;top:20px;width:40px;height:40px;z-index:1;background-color:#28a745";
    let hidden_candidate = "position:absolute;left:20px;top:20px;width:40px;height:40px;z-index:2;visibility:hidden;background-color:#e5484d";
    let visible_candidate = "position:absolute;left:20px;top:20px;width:40px;height:40px;z-index:2;visibility:visible;background-color:#e5484d";

    let (hidden_input, hidden_nodes) = runtime_inputs(
        &[root_style, visible_sibling, hidden_candidate],
        &[None, Some(0), Some(0)],
    );
    let hidden_snapshot = super::super::build_runtime_render_snapshot(
        &hidden_input.document,
        hidden_input.root,
        &hidden_input.output,
        hidden_input.current,
    )
    .unwrap();

    let (visible_input, visible_nodes) = runtime_inputs(
        &[root_style, visible_sibling, visible_candidate],
        &[None, Some(0), Some(0)],
    );
    let visible_snapshot = super::super::build_runtime_render_snapshot(
        &visible_input.document,
        visible_input.root,
        &visible_input.output,
        visible_input.current,
    )
    .unwrap();

    let hidden_frame = hidden_input.output.layout.frames[&hidden_nodes[2]];
    let visible_frame = visible_input.output.layout.frames[&visible_nodes[2]];
    assert_eq!(hidden_frame, visible_frame);
    assert_eq!(
        [
            hidden_frame.x,
            hidden_frame.y,
            hidden_frame.width,
            hidden_frame.height
        ],
        [20.0, 20.0, 40.0, 40.0]
    );
    assert!(
        hidden_snapshot
            .boxes()
            .iter()
            .all(|render_box| render_box.node_id() != hidden_nodes[2])
    );
    assert!(
        visible_snapshot
            .boxes()
            .iter()
            .any(|render_box| render_box.node_id() == visible_nodes[2])
    );
    assert_eq!(
        hidden_snapshot
            .hit_test_css_point(30.0, 30.0)
            .unwrap()
            .node_id(),
        hidden_nodes[1]
    );
    assert_eq!(
        visible_snapshot
            .hit_test_css_point(30.0, 30.0)
            .unwrap()
            .node_id(),
        visible_nodes[2]
    );
}

fn has_draw_command(snapshot: &spinon_render::RuntimeRenderSnapshot, node_id: NodeId) -> bool {
    snapshot.paint_commands().iter().any(|command| {
        matches!(command, RuntimePaintCommand::DrawBox { index }
            if snapshot.boxes().get(*index).is_some_and(|render_box| render_box.node_id() == node_id))
    })
}

#[test]
fn hidden_visibility_only_admits_html_div_leaf_candidates() {
    for candidate_name in ["span", "img", "input"] {
        let (input, _) = runtime_inputs_with_elements(
            &[
                "display:block;position:relative;width:120px;height:100px",
                "position:absolute;left:20px;top:20px;width:40px;height:40px;visibility:hidden",
            ],
            &[None, Some(0)],
            &["div", candidate_name],
            &[HTML, HTML],
            &[],
        );
        visibility_error(
            super::super::build_runtime_render_snapshot(
                &input.document,
                input.root,
                &input.output,
                input.current,
            )
            .expect_err("non-div HTML elements are outside the C12.4 hidden-leaf slice"),
        );
    }
}

#[test]
fn hidden_div_accepts_all_ascii_case_insensitive_var_spellings_from_author_stylesheets() {
    for (index, function_name) in ["var", "Var", "vAr", "vaR", "VAr", "VaR", "vAR", "VAR"]
        .into_iter()
        .enumerate()
    {
        let stylesheet = StylesheetSource {
            id: format!("c124-visibility-var-{index}"),
            base_url: "https://spinon.invalid/c12-4.css".to_owned(),
            origin: CssOrigin::Author,
            css: format!("#c124-node-1 {{ visibility: {function_name}(--leaf-visibility); }}"),
        };
        let (input, nodes) = runtime_inputs_with_stylesheets(
            &[
                "display:block;position:relative;width:120px;height:100px",
                "--leaf-visibility:hidden;position:absolute;left:20px;top:20px;width:40px;height:30px",
            ],
            &[None, Some(0)],
            &[stylesheet],
        );
        let snapshot = super::super::build_runtime_render_snapshot(
            &input.document,
            input.root,
            &input.output,
            input.current,
        )
        .unwrap_or_else(|error| panic!("stylesheet {function_name} failed: {error:?}"));
        assert!(input.output.layout.frames.contains_key(&nodes[1]));
        assert!(
            snapshot
                .boxes()
                .iter()
                .all(|render_box| render_box.node_id() != nodes[1])
        );
    }
}

#[test]
fn hidden_visibility_rejects_root_nonleaf_display_none_and_collapse() {
    visibility_error(render_error(
        &["display:block;position:relative;width:120px;height:100px;visibility:hidden"],
        &[None],
    ));
    visibility_error(render_error(
        &[
            "display:block;position:relative;width:120px;height:100px",
            "display:block;width:40px;height:40px;visibility:hidden",
            "width:10px;height:10px;visibility:visible",
        ],
        &[None, Some(0), Some(1)],
    ));
    visibility_error(render_error(
        &[
            "display:block;position:relative;width:120px;height:100px",
            "display:block;width:40px;height:40px;visibility:hidden",
            "width:10px;height:10px",
        ],
        &[None, Some(0), Some(1)],
    ));
    visibility_error(render_error(
        &[
            "display:block;position:relative;width:120px;height:100px",
            "display:none;width:40px;height:40px;visibility:hidden",
        ],
        &[None, Some(0)],
    ));
    visibility_error(render_error(
        &[
            "display:block;position:relative;width:120px;height:100px",
            "display:none;width:40px;height:40px",
            "width:10px;height:10px;visibility:hidden",
        ],
        &[None, Some(0), Some(1)],
    ));
    visibility_error(render_error(
        &[
            "display:block;position:relative;width:120px;height:100px",
            "width:40px;height:40px;visibility:collapse",
        ],
        &[None, Some(0)],
    ));
}

#[test]
fn hidden_visibility_rejects_more_than_one_empty_leaf_per_document() {
    visibility_error(render_error(
        &[
            "display:block;position:relative;width:120px;height:100px",
            "width:20px;height:20px;visibility:hidden",
            "width:20px;height:20px;visibility:hidden",
        ],
        &[None, Some(0), Some(0)],
    ));
}

#[test]
fn hidden_visibility_rejects_multiple_empty_leaves_across_branches() {
    visibility_error(render_error(
        &[
            "display:block;position:relative;width:120px;height:100px",
            "display:block;width:50px;height:40px",
            "width:20px;height:20px;visibility:hidden",
            "display:block;width:50px;height:40px",
            "width:20px;height:20px;visibility:hidden",
        ],
        &[None, Some(0), Some(1), Some(0), Some(3)],
    ));
}
