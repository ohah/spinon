use super::*;

#[test]
fn adopted_sheets_only_publish_the_last_accepted_list() {
    let mut document = HostDocument::new().unwrap();
    let owner = OwnerId::new(17).unwrap();
    let original = document.snapshot();
    let mut batch = DocumentChangeBatch::new(owner, document.document_revision());
    let sheets: std::sync::Arc<[String]> = ["b{}".into(), "p{}".into(), "b{}".into()].into();
    batch.push(DocumentOperation::SetAdoptedStyleSheets(sheets.clone()));
    let receipt = document.commit(batch).unwrap();
    assert!(receipt.changed);
    assert_eq!(receipt.document_revision.get(), 1);
    assert_eq!(receipt.render_tree_revision.get(), 1);
    assert!(original.adopted_style_sheets().is_empty());
    let accepted = document.snapshot();
    assert_eq!(accepted.adopted_style_sheets(), &*sheets);
    assert_eq!(accepted.root_children().count(), 0);

    let mut batch = DocumentChangeBatch::new(owner, document.document_revision());
    batch.push(DocumentOperation::SetAdoptedStyleSheets(Default::default()));
    batch.push(DocumentOperation::SetAdoptedStyleSheets(sheets));
    assert!(!document.commit(batch).unwrap().changed);
    assert_eq!(accepted, document.snapshot());

    let missing = document.reserve_node_handle().unwrap();
    let mut batch = DocumentChangeBatch::new(owner, document.document_revision());
    batch.push(DocumentOperation::SetAdoptedStyleSheets(Default::default()));
    batch.push(DocumentOperation::SetTextData {
        node: missing,
        data: "x".into(),
    });
    assert!(document.commit(batch).is_err());
    assert_eq!(accepted, document.snapshot());

    let mut batch = DocumentChangeBatch::new(owner, document.document_revision());
    batch.push(DocumentOperation::SetAdoptedStyleSheets(Default::default()));
    document.commit(batch).unwrap();
    assert!(document.snapshot().adopted_style_sheets().is_empty());
    assert_eq!(accepted.adopted_style_sheets(), ["b{}", "p{}", "b{}"]);
}
