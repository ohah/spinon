use super::{HostDocumentBridge, QUERY_SELECTOR, tests::query};

#[test]
fn editor_queries_keep_only_common_ancestors_during_a_move() {
    use crate::EditorSelectionContext;
    use crate::host::DocumentBatchOperation as Op;
    let mut bridge = HostDocumentBridge::new().unwrap();
    let mut ops = Vec::new();
    for (id, parent, name) in [
        (1, 0, "div"),
        (2, 1, "div"),
        (3, 2, "input"),
        (4, 1, "div"),
        (5, 4, "input"),
    ] {
        ops.push(Op::CreateElement {
            id,
            namespace: "http://www.w3.org/1999/xhtml".into(),
            name: name.into(),
        });
        ops.push(Op::Append { parent, node: id });
    }
    bridge.commit_renderer(&ops).unwrap();
    let doc = bridge.snapshot();
    let key = spinon_render::RuntimeRenderKey::new(
        doc.generation(),
        doc.document_revision(),
        doc.render_tree_revision(),
        spinon_core::StyleRevision::INITIAL,
        spinon_core::EnvironmentRevision::INITIAL,
    );
    let check = |b: &mut HostDocumentBridge, mode, css: &str, expected: &str| {
        let mut out = [0; 64];
        let (status, r) = query(
            b,
            QUERY_SELECTOR,
            0,
            mode,
            &css.encode_utf16().collect::<Vec<_>>(),
            &mut out,
        );
        assert_eq!(status, 0);
        assert_eq!(String::from_utf16_lossy(&out[..r.output_length]), expected);
    };
    let focus = Some(EditorSelectionContext {
        focused: true,
        document_order: true,
    });
    for id in [3, 5] {
        let node = bridge.handle(id).unwrap().id();
        bridge
            .observe_selection(key, node, &[], [0, 0], focus)
            .unwrap();
    }
    bridge.departing_input = Some(3);
    check(&mut bridge, 5, ":focus-within", "1");
    check(&mut bridge, 5, ":focus, :focus-visible", "");
    check(&mut bridge, 1, ":focus-within", "1,4,5");
    check(&mut bridge, 1, ":focus:focus-visible", "5");
    assert_eq!(doc.document_revision().get(), bridge.document_revision());
    bridge
        .commit_renderer(&[Op::Remove { parent: 2, node: 3 }])
        .unwrap();
    check(&mut bridge, 5, ":focus-within", "");
    bridge.departing_input = None;
    check(&mut bridge, 1, ":focus", "5");
    bridge
        .commit_renderer(&[Op::Remove { parent: 1, node: 4 }])
        .unwrap();
    check(&mut bridge, 1, ":focus-within", "");
}
