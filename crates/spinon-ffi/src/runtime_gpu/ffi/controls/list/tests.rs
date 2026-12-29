use super::*;
use spinon_core::{DocumentChangeBatch, DocumentOperation, HostDocument, HostParent, OwnerId};

fn add(doc: &mut HostDocument, parent: HostParent, tag: &str) -> HostNodeHandle {
    let node = doc.reserve_node_handle().unwrap();
    let mut batch = DocumentChangeBatch::new(OwnerId::new(1).unwrap(), doc.document_revision());
    batch.push(match tag.strip_prefix('#') {
        Some(text) => DocumentOperation::CreateText {
            node,
            data: text.into(),
        },
        None => DocumentOperation::CreateElement {
            node,
            namespace: "http://www.w3.org/1999/xhtml".into(),
            local_name: tag.into(),
        },
    });
    batch.push(DocumentOperation::InsertBefore {
        parent,
        node,
        before: None,
    });
    doc.commit(batch).unwrap();
    node
}

fn collect_list(
    doc: &HostDocumentSnapshot,
    list: HostNodeHandle,
    frame: &impl Fn(NodeId) -> Option<[f32; 4]>,
) -> Option<Value> {
    control(doc, list, frame, &References::new(doc, &|_| true))
}

fn bounds(_: NodeId) -> Option<[f32; 4]> {
    Some([1., 2., 30., 40.])
}

#[test]
fn two_items_follow_document_order_and_removal() {
    let mut doc = HostDocument::new().unwrap();
    let ul = add(&mut doc, HostParent::Root, "ul");
    let parent = HostParent::Node(ul);
    assert_eq!(collect_list(&doc.snapshot(), ul, &bounds), None);
    let a = add(&mut doc, parent, "li");
    add(&mut doc, HostParent::Node(a), "#첫");
    add(&mut doc, HostParent::Node(a), "#째");
    let b = add(&mut doc, parent, "li");
    let paragraph = add(&mut doc, HostParent::Node(b), "p");
    add(&mut doc, HostParent::Node(paragraph), "#둘째");
    let labels = |doc: &HostDocument| {
        let list = collect_list(&doc.snapshot(), ul, &bounds).unwrap();
        assert_eq!(list["kind"], "ul");
        list["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["label"].clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(labels(&doc), ["첫째", "둘째"]);
    assert!(
        collect_list(&doc.snapshot(), ul, &|id| (id != paragraph.id())
            .then(|| bounds(id).unwrap()))
        .is_none()
    );
    let mut batch = DocumentChangeBatch::new(OwnerId::new(1).unwrap(), doc.document_revision());
    batch.push(DocumentOperation::InsertBefore {
        parent,
        node: b,
        before: Some(a),
    });
    doc.commit(batch).unwrap();
    assert_eq!(labels(&doc), ["둘째", "첫째"]);
    let mut batch = DocumentChangeBatch::new(OwnerId::new(1).unwrap(), doc.document_revision());
    batch.push(DocumentOperation::RemoveChild { parent, node: a });
    batch.push(DocumentOperation::RemoveChild { parent, node: b });
    doc.commit(batch).unwrap();
    assert!(collect_list(&doc.snapshot(), ul, &bounds).is_none());
}

#[test]
fn clipped_rows_leave_visible_siblings_in_the_same_group() {
    let mut doc = HostDocument::new().unwrap();
    let ul = add(&mut doc, HostParent::Root, "ul");
    let first = add(&mut doc, HostParent::Node(ul), "li");
    add(&mut doc, HostParent::Node(first), "#가림");
    let second = add(&mut doc, HostParent::Node(ul), "li");
    add(&mut doc, HostParent::Node(second), "#보임");
    let doc = doc.snapshot();
    let group = collect_list(&doc, ul, &|id| {
        if id == first.id() {
            Some([0.; 4])
        } else {
            bounds(id)
        }
    })
    .unwrap();
    assert_eq!(group["items"].as_array().unwrap().len(), 1);
    assert_eq!(group["items"][0]["id"], second.id().get());
    for hidden in [true, false] {
        assert!(
            collect_list(&doc, ul, &|id| {
                if (id == ul.id()) == hidden {
                    Some([0.; 4])
                } else {
                    bounds(id)
                }
            })
            .is_none()
        );
    }
}

#[test]
fn mixed_controls_or_nested_content_use_the_existing_traversal() {
    for tag in ["button", "input", "a", "ul", "img"] {
        let mut doc = HostDocument::new().unwrap();
        let ul = add(&mut doc, HostParent::Root, "ul");
        let li = add(&mut doc, HostParent::Node(ul), "li");
        let paragraph = add(&mut doc, HostParent::Node(li), "p");
        add(&mut doc, HostParent::Node(paragraph), "#문단");
        add(&mut doc, HostParent::Node(paragraph), tag);
        assert!(
            collect_list(&doc.snapshot(), ul, &bounds).is_none(),
            "{tag}"
        );
    }
}
