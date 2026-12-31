use super::*;
use DocumentOperation::*;

fn send(
    doc: &mut HostDocument,
    owner: u64,
    ops: impl IntoIterator<Item = DocumentOperation>,
) -> Result<DocumentReceipt, DocumentError> {
    let mut batch = DocumentChangeBatch::new(OwnerId::new(owner).unwrap(), doc.document_revision());
    for op in ops {
        batch.push(op);
    }
    doc.commit(batch)
}

fn input(doc: &mut HostDocument, name: &str) -> HostNodeHandle {
    let node = doc.reserve_node_handle().unwrap();
    send(
        doc,
        2,
        [CreateElement {
            node,
            namespace: "http://www.w3.org/1999/xhtml".into(),
            local_name: name.into(),
        }],
    )
    .unwrap();
    node
}

fn set(node: HostNodeHandle, key: &str, text: &str) -> DocumentOperation {
    SetAttribute {
        node,
        name: AttributeName::new(None, key).unwrap(),
        value: text.into(),
    }
}

fn range(node: HostNodeHandle, start: u32, end: u32) -> DocumentOperation {
    SetSelectionRange {
        node,
        start,
        end,
        backward: true,
    }
}

fn request(doc: &HostDocument, h: HostNodeHandle) -> Option<SelectionRequest> {
    let HostNodeKind::Element(e) = doc.node(h).unwrap().kind() else {
        panic!()
    };
    e.selection_request()
}

#[test]
fn utf16_selection_distinguishes_repeated_requests_from_repainting() {
    let mut doc = HostDocument::new().unwrap();
    let node = input(&mut doc, "input");
    let detached = doc.render_tree_revision();
    send(
        &mut doc,
        2,
        [set(node, "value", "a💙bc"), range(node, 1, 3)],
    )
    .unwrap();
    assert_eq!(doc.render_tree_revision(), detached);
    let first = request(&doc, node).unwrap();
    assert_eq!((first.start, first.end, first.backward), (1, 3, true));
    send(
        &mut doc,
        2,
        [InsertBefore {
            parent: HostParent::Root,
            node,
            before: None,
        }],
    )
    .unwrap();
    let attached = doc.render_tree_revision();
    send(&mut doc, 2, [set(node, "value", "a💙bc")]).unwrap();
    assert_eq!(request(&doc, node), Some(first));
    assert_eq!(doc.render_tree_revision(), attached);
    send(&mut doc, 2, [range(node, 1, 3)]).unwrap();
    assert_ne!(request(&doc, node).unwrap().revision, first.revision);
    assert_ne!(doc.render_tree_revision(), attached);
    for (start, end, expected) in [
        (1, u32::MAX, (1, 5, true)),
        (3, 1, (1, 1, false)),
        (9, 8, (5, 5, false)),
        (2, 2, (2, 2, false)),
    ] {
        send(&mut doc, 2, [range(node, start, end)]).unwrap();
        let r = request(&doc, node).unwrap();
        assert_eq!((r.start, r.end, r.backward), expected);
    }
}

#[test]
fn changing_input_value_or_type_invalidates_selection_but_rejection_restores_it() {
    let mut doc = HostDocument::new().unwrap();
    let node = input(&mut doc, "input");
    let other = input(&mut doc, "p");
    send(
        &mut doc,
        2,
        [
            set(node, "value", "가나다"),
            range(node, 1, 2),
            set(node, "readonly", ""),
        ],
    )
    .unwrap();
    assert!(request(&doc, node).is_some());
    let before = doc.snapshot();
    assert!(send(&mut doc, 1, [range(node, 0, 2)]).is_err());
    assert!(
        send(
            &mut doc,
            2,
            [set(node, "value", "다른값"), range(other, 0, 2)]
        )
        .is_err()
    );
    assert!(
        send(
            &mut doc,
            2,
            [set(node, "type", "number"), range(node, 0, 2)]
        )
        .is_err()
    );
    assert_eq!(doc.snapshot(), before);
    send(&mut doc, 2, [set(node, "value", "다른값")]).unwrap();
    assert_eq!(request(&doc, node), None);
    send(&mut doc, 2, [range(node, 0, 1), set(node, "type", "TEXT")]).unwrap();
    assert_eq!(request(&doc, node), None);
    send(
        &mut doc,
        2,
        [
            range(node, 1, 2),
            RemoveAttribute {
                node,
                name: AttributeName::new(None, "value").unwrap(),
            },
        ],
    )
    .unwrap();
    assert_eq!(request(&doc, node), None);
    send(&mut doc, 2, [range(node, 1, 2)]).unwrap();
    assert_eq!(request(&doc, node).unwrap().end, 0);
}

#[test]
fn custom_validity_is_scoped_to_the_input_generation_and_owner() {
    let mut doc = HostDocument::new().unwrap();
    let node = input(&mut doc, "input");
    let div = input(&mut doc, "div");
    let foreign = input(&mut HostDocument::new().unwrap(), "input");
    let change = |node, value: &str| SetCustomValidity {
        node,
        message: DomString::from(value).into(),
    };
    let render = doc.render_tree_revision();
    send(
        &mut doc,
        2,
        [
            set(node, "value", "예시"),
            range(node, 0, 1),
            change(node, "중복"),
        ],
    )
    .unwrap();
    let original = doc.snapshot();
    let selected = request(&doc, node).unwrap();
    assert_eq!(doc.render_tree_revision(), render);
    for (owner, target) in [(1, node), (2, foreign), (2, div)] {
        assert!(send(&mut doc, owner, [change(target, "다른 값")]).is_err());
        assert_eq!(doc.snapshot(), original);
    }
    assert!(send(&mut doc, 2, [change(node, ""), change(div, "실패")]).is_err());
    assert_eq!(doc.snapshot(), original);
    send(&mut doc, 2, [change(node, "")]).unwrap();
    assert_eq!(request(&doc, node), Some(selected));
    let HostNodeKind::Element(el) = original.node(node).unwrap().kind() else {
        panic!()
    };
    assert_eq!(
        el.custom_validity_message().unwrap().to_string_lossy(),
        "중복"
    );
    let HostNodeKind::Element(current) = doc.node(node).unwrap().kind() else {
        panic!()
    };
    assert!(current.custom_validity_message().is_none());
}
