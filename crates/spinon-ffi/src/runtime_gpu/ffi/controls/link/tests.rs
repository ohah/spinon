use super::*;
use spinon_core::{AttributeName, DocumentChangeBatch, DocumentOperation, HostDocument, OwnerId};

#[test]
fn only_a_connected_anchor_or_its_child_supplies_an_external_candidate() {
    let mut doc = HostDocument::new().unwrap();
    let owner = OwnerId::new(1).unwrap();
    let a = doc.reserve_node_handle().unwrap();
    let span = doc.reserve_node_handle().unwrap();
    let mut batch = DocumentChangeBatch::new(owner, doc.document_revision());
    for (node, tag) in [(a, "a"), (span, "span")] {
        batch.push(DocumentOperation::CreateElement {
            node,
            namespace: "http://www.w3.org/1999/xhtml".into(),
            local_name: tag.into(),
        });
    }
    batch.push(DocumentOperation::InsertBefore {
        parent: HostParent::Node(a),
        node: span,
        before: None,
    });
    doc.commit(batch).unwrap();
    assert!(doc.snapshot().connected_handle(span.id()).is_none());
    let mut batch = DocumentChangeBatch::new(owner, doc.document_revision());
    batch.push(DocumentOperation::InsertBefore {
        parent: HostParent::Root,
        node: a,
        before: None,
    });
    doc.commit(batch).unwrap();
    assert!(destination(&doc.snapshot(), a.id()).is_none());
    for value in [
        "https://example.org/path?x=1#tab",
        "#x",
        "/a",
        "?q",
        "//x",
        "bad\0tail",
        "비정규",
        &"q".repeat(2049),
    ] {
        let mut batch = DocumentChangeBatch::new(owner, doc.document_revision());
        batch.push(DocumentOperation::SetAttribute {
            node: a,
            name: AttributeName::new(None, "href").unwrap(),
            value: value.into(),
        });
        doc.commit(batch).unwrap();
        let state = doc.snapshot();
        let read = destination(&state, span.id());
        assert_eq!(read, destination(&state, a.id()));
        let expected = match value {
            "#x" | "/a" | "?q" => None,
            "//x" | "https://example.org/path?x=1#tab" => Some(value.as_bytes()),
            _ => Some(b"".as_slice()),
        };
        assert_eq!(read.as_ref().map(|s| s.as_bytes()), expected);
    }
}
