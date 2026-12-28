use super::*;
use spinon_core::{DocumentChangeBatch, DocumentOperation, HostDocument, OwnerId};

#[test]
fn only_the_picked_branch_in_the_submitted_document_is_used() {
    let mut doc = HostDocument::new().unwrap();
    let owner = OwnerId::new(1).unwrap();
    let mut batch = DocumentChangeBatch::new(owner, doc.document_revision());
    let mut nodes = Vec::new();
    for tag in ["main", "div", "p", "p"] {
        let node = doc.reserve_node_handle().unwrap();
        nodes.push(node);
        batch.push(DocumentOperation::CreateElement {
            node,
            namespace: "http://www.w3.org/1999/xhtml".into(),
            local_name: tag.into(),
        });
    }
    let [main, group, other, picked] = nodes[..] else {
        unreachable!();
    };
    for (node, parent) in [(group, main), (other, group), (picked, group)] {
        batch.push(DocumentOperation::InsertBefore {
            node,
            parent: HostParent::Node(parent),
            before: None,
        });
    }
    doc.commit(batch).unwrap();
    let detached = doc.snapshot();
    let mut attach = DocumentChangeBatch::new(owner, doc.document_revision());
    attach.push(DocumentOperation::InsertBefore {
        node: main,
        parent: HostParent::Root,
        before: None,
    });
    doc.commit(attach).unwrap();
    assert!(selection_path(&detached, Some(picked.id())).is_none());
    let snapshot = doc.snapshot();
    assert!(selection_path(&snapshot, None).unwrap().is_empty());
    assert_eq!(
        selection_path(&snapshot, Some(picked.id())).unwrap(),
        BTreeSet::from([picked.id(), group.id(), main.id()])
    );
}

#[test]
fn keep_the_old_tree_when_adding_controls_would_exceed_the_packet_limit() {
    let mut data = json!([
        1,
        1,
        1,
        [10, 10],
        [0, 0],
        [
            [1, 0, "main", false, null, null, ""],
            [2, 1, "button", false, null, 4, []]
        ],
        2,
        [1, 0, 0, 0, 0, 1],
        [[2, 9]]
    ]);
    let padding = 65_456 - serde_json::to_vec(&data).unwrap().len();
    let check = |v| {
        let bytes = encode(v).unwrap();
        assert!(bytes.as_bytes().len() <= 65_456);
        serde_json::from_slice::<serde_json::Value>(bytes.as_bytes()).unwrap()
    };
    let mut extra = data.clone();
    extra
        .as_array_mut()
        .unwrap()
        .push(json!([true,{"capacity":64}]));
    assert_eq!(check(extra.clone()), extra);
    data[5][0][6] = json!("x".repeat(padding));
    extra[5][0][6] = data[5][0][6].clone();
    assert_eq!(check(extra.clone()), data);
    extra[5][0][6] = json!("x".repeat(padding + 1));
    assert_eq!(check(extra).as_array().unwrap().len(), 8);
    assert_eq!(check(data.clone()), data);
    data[5][0][6] = json!("x".repeat(padding + 1));
    let legacy = check(data.clone());
    assert_eq!(legacy.as_array().unwrap().len(), 8);
    assert_eq!(legacy[5], data[5]);
    data[5][0][6] = json!("x".repeat(65_456));
    let reduced = check(data.clone());
    assert_eq!(
        reduced[5],
        json!([
            [1, 0, "main", false, null],
            [2, 1, "button", false, null, 4]
        ])
    );
    data[5][0][4] = json!("x".repeat(65_456));
    assert!(encode(data).is_none());
}
