use super::*;
use crate::stylo_dom::{DomQuery, query_dom};

#[test]
fn html_like_local_name_in_a_foreign_namespace_is_not_an_html_element() {
    let fixture = Fixture::new();
    let view = StyloDocumentView::new(
        fixture.document.snapshot(),
        fixture.other_root,
        true,
        QuirksMode::NoQuirks,
    )
    .unwrap();

    assert!(!view.root_element().is_html_element());
}

#[test]
fn namespace_creation_preserves_local_case_in_selectors_and_element_kinds() {
    let mut f = Fixture::new();
    let mut batch = DocumentChangeBatch::new(f.owner, f.document.document_revision());
    let mut add = |name: &str| {
        let node = f.document.reserve_node_handle().unwrap();
        batch.push(DocumentOperation::CreateElement {
            node,
            namespace: HTML_NS.to_owned(),
            local_name: name.to_owned(),
        });
        batch.push(DocumentOperation::InsertBefore {
            parent: HostParent::Node(f.root),
            node,
            before: None,
        });
        node
    };
    let mixed = add("sPan");
    let capital = add("A");
    let body = [add("body"), add("BODY")];
    let slot = [add("slot"), add("SLOT")];
    set_attribute(&mut batch, capital, None, "href", "/outside");
    f.document.commit(batch).unwrap();
    let query = |selector: &str| {
        query_dom(f.document.snapshot(), Some(f.root), DomQuery::All, selector).unwrap()
    };
    assert_eq!(query("SPAN"), [f.span]);
    assert_eq!(query("sPan"), [f.span]);
    assert_eq!(query(":any-link"), [f.link]);
    assert!(query(":first-of-type").contains(&mixed));
    assert!(query(":first-of-type").contains(&capital));
    assert!(query("*").contains(&mixed));
    let view = f.view();
    let element = |h| view.element(h).unwrap();
    assert_eq!(
        body.map(|h| element(h).is_html_document_body_element()),
        [true, false]
    );
    assert_eq!(
        slot.map(|h| element(h).is_html_slot_element()),
        [true, false]
    );
}
