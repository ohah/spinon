use super::{DocumentBatchOperation as Op, HostDocumentBridge};

fn key(b: &HostDocumentBridge) -> spinon_render::RuntimeRenderKey {
    let doc = b.snapshot();
    spinon_render::RuntimeRenderKey::new(
        doc.generation(),
        doc.document_revision(),
        doc.render_tree_revision(),
        spinon_core::StyleRevision::INITIAL,
        spinon_core::EnvironmentRevision::INITIAL,
    )
}
fn text(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}
fn attr(id: i32, name: &str, value: &str) -> Op {
    Op::SetAttribute {
        node: id,
        name: name.into(),
        value: text(value),
    }
}
fn fields() -> HostDocumentBridge {
    let mut b = HostDocumentBridge::new().unwrap();
    let mut ops = Vec::new();
    for id in [14, 41] {
        ops.push(Op::CreateElement {
            id,
            namespace: "http://www.w3.org/1999/xhtml".into(),
            name: "input".into(),
        });
        ops.push(attr(id, "value", "a💙bc"));
        ops.push(Op::Append {
            parent: 0,
            node: id,
        });
    }
    b.commit_renderer(&ops).unwrap();
    b
}
fn read(b: &HostDocumentBridge, id: i32) -> [i32; 3] {
    [0, 1, 2].map(|part| b.selection_component(id, part).unwrap().unwrap())
}
#[test]
fn moving_a_selection_preserves_scene_and_cannot_cross_a_stale_target() {
    let mut b = fields();
    let node = b.handle(14).unwrap().id();
    let first = key(&b);
    assert_eq!(read(&b, 14), [5, 5, 0]);
    assert!(b.observe_selection(first, node, &text("a💙bc"), [3, 1]));
    assert_eq!(key(&b), first);
    assert_eq!(read(&b, 14), [1, 3, -1]);
    assert_eq!(read(&b, 41), [5, 5, 0]);
    assert!(!b.observe_selection(first, node, &text("a💚bc"), [4, 4]));
    assert!(!b.observe_selection(first, node, &text("a💙bc"), [6, 0]));
    assert!(
        b.commit_renderer(&[attr(14, "value", "x"), attr(57, "value", "y")])
            .is_err()
    );
    assert_eq!(read(&b, 14), [1, 3, -1]);
    b.commit_renderer(&[attr(14, "value", "a💙bc"), attr(14, "readonly", "")])
        .unwrap();
    assert_eq!(read(&b, 14), [1, 3, -1]);
    assert!(!b.observe_selection(first, node, &text("a💙bc"), [0, 0]));
    assert!(b.observe_selection(key(&b), node, &text("a💙bc"), [2, 2]));
    assert_eq!(read(&b, 14), [2, 2, 0]);
    b.commit_renderer(&[attr(14, "disabled", "")]).unwrap();
    assert!(!b.observe_selection(key(&b), node, &text("a💙bc"), [0, 0]));
    b.commit_renderer(&[attr(14, "type", "checkbox")]).unwrap();
    assert_eq!(b.selection_component(14, 0), Ok(None));
    assert!(b.selection_component(99, 0).is_err());
    assert!(b.selection_component(41, 3).is_err());
}

#[test]
fn edit_callback_keeps_the_actual_caret_until_a_different_value_is_accepted() {
    let mut b = fields();
    b.begin_text_selection(14, &text("a7bc"), [2, 2]);
    assert_eq!(read(&b, 14), [2, 2, 0]);
    b.commit_renderer(&[attr(41, "value", "elsewhere")])
        .unwrap();
    assert_eq!(read(&b, 14), [2, 2, 0]);
    b.commit_renderer(&[attr(14, "value", "a7bc")]).unwrap();
    b.finish_text_selection();
    assert_eq!(read(&b, 14), [2, 2, 0]);
    b.begin_text_selection(14, &text("a27bc"), [2, 2]);
    b.commit_renderer(&[attr(14, "value", "한끝💙")]).unwrap();
    assert_eq!(read(&b, 14), [4, 4, 0]);
    b.finish_text_selection();
    b.begin_text_selection(14, &text("x"), [1, 1]);
    assert_eq!(read(&b, 14), [1, 1, 0]);
    b.finish_text_selection();
    assert_eq!(read(&b, 14), [4, 4, 0]);
    b.begin_text_selection(14, &text("한끝💙"), [1, 0]);
    b.finish_text_selection();
    assert_eq!(read(&b, 14), [0, 1, -1]);
    b.commit_renderer(&[attr(14, "value", ""), attr(14, "value", "한끝💙")])
        .unwrap();
    assert_eq!(read(&b, 14), [4, 4, 0]);
}
