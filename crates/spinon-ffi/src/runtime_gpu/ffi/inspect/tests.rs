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
