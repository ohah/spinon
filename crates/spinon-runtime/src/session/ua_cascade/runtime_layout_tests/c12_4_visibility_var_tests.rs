use super::*;

#[test]
fn c124_runtime_separates_hidden_root_from_first_painted_descendant() {
    for visible in [false, true] {
        let child = if visible {
            "visibility:visible;width:45px;height:18px"
        } else {
            "width:45px;height:18px"
        };
        let (snapshot, root, children) = make_layout_snapshot(
            "width:207px;height:90px;--state:hidden;visibility:var(--state)",
            &[child],
            false,
            None,
        );
        let request = WorkRequest {
            key: key_for(&snapshot, EnvironmentRevision::INITIAL),
            snapshot,
            viewport: CssViewport::C04_FIXTURE,
            previous_snapshot: None,
            force_full: true,
            invalidation: None,
            previous_styles: None,
        };
        let layout = compute_request_for_block_flex_stacking(&request)
            .unwrap()
            .layout
            .unwrap();
        assert_eq!(layout.frames[0].node_id, root.id().get());
        assert_eq!(
            (layout.frames[0].width, layout.frames[0].height),
            (207., 90.)
        );
        let scene = layout.render_snapshot.unwrap();
        let rect = scene.root_frame_css_px().unwrap();
        assert_eq!((rect.width(), rect.height()), (207., 90.));
        assert_eq!(scene.boxes().len(), usize::from(visible));
        assert_eq!(
            scene.hit_test_css_point(3., 3.).map(|b| b.node_id()),
            visible.then_some(children[0].id())
        );
    }
}

#[test]
fn c124_runtime_accepts_ascii_case_insensitive_inline_var_and_keeps_hidden_leaf_layout_only() {
    for function_name in ["var", "Var", "vAr", "vaR", "VAr", "VaR", "vAR", "VAR"] {
        let child_style = format!(
            "display:block;width:40px;height:30px;--leaf-visibility:hidden;visibility:{function_name}(--leaf-visibility)"
        );
        let (snapshot, _, children) = make_layout_snapshot(
            "display:block;width:240px;height:120px",
            &[&child_style],
            false,
            None,
        );
        let request = WorkRequest {
            key: key_for(&snapshot, EnvironmentRevision::INITIAL),
            snapshot,
            viewport: CssViewport::C04_FIXTURE,
            previous_snapshot: None,
            force_full: true,
            invalidation: None,
            previous_styles: None,
        };

        let calculation = compute_request_for_block_flex_stacking(&request).unwrap();
        assert_eq!(
            calculation.roots.len(),
            1,
            "function spelling {function_name}"
        );
        let leaf_style = calculation.roots[0]
            .styles
            .elements
            .iter()
            .find(|style| style.node_id == children[0].id())
            .unwrap();
        assert_eq!(leaf_style.properties["visibility"], "hidden");

        let leaf_id = children[0].id().get();
        let layout = calculation.layout.unwrap();
        assert!(
            layout.frames.iter().any(|frame| frame.node_id == leaf_id),
            "function spelling {function_name}"
        );
        let render_snapshot = layout.render_snapshot.unwrap();
        assert!(
            render_snapshot
                .boxes()
                .iter()
                .all(|render_box| render_box.node_id().get() != leaf_id),
            "function spelling {function_name}"
        );
    }
}
