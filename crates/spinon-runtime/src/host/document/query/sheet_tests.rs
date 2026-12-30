use super::tests::query;
use super::*;
use crate::host::document::DocumentBatchOperation as Op;

fn input(text: &str) -> HostDocumentBridge {
    let mut doc = HostDocumentBridge::new().unwrap();
    doc.commit(&[
        Op::CreateElement {
            id: 1,
            namespace: HTML_NAMESPACE.into(),
            name: "div".into(),
        },
        Op::CreateElement {
            id: 2,
            namespace: HTML_NAMESPACE.into(),
            name: "style".into(),
        },
        Op::CreateText {
            id: 3,
            data: text.encode_utf16().collect(),
        },
        Op::Append { parent: 0, node: 1 },
        Op::Append { parent: 1, node: 2 },
        Op::Append { parent: 2, node: 3 },
    ])
    .unwrap();
    doc
}

fn value(doc: &mut HostDocumentBridge, id: i32, field: i32) -> Option<String> {
    let mut small = [0xffff; 1];
    let (status, result) = query(doc, QUERY_SHEET, id, field, &[], &mut small);
    if result.exists == 0 {
        assert_eq!(status, CALLBACK_OK);
        return None;
    }
    if result.output_length > 1 {
        assert_eq!(status, CALLBACK_BUFFER_TOO_SMALL);
        assert_eq!(small, [0xffff]);
    }
    let mut full = vec![0; result.output_length];
    let (status, second) = query(doc, QUERY_SHEET, id, field, &[], &mut full);
    assert_eq!(status, CALLBACK_OK);
    assert_eq!(result.output_length, second.output_length);
    Some(String::from_utf16(&full).unwrap())
}

#[test]
fn sheet_tokens_follow_successful_participating_operations_only() {
    let css = "p {width: 20px}";
    let mut doc = input(css);
    let first = value(&mut doc, 2, 0).unwrap();
    assert_eq!(value(&mut doc, 0, 0).as_deref(), Some("[2]"));
    let before = doc.snapshot();
    let text = Op::SetText {
        node: 3,
        data: css.encode_utf16().collect(),
    };
    assert!(
        doc.commit(&[text.clone(), Op::Remove { parent: 3, node: 1 }])
            .is_err()
    );
    assert!(doc.commit_renderer(std::slice::from_ref(&text)).is_err());
    assert_eq!(before, doc.snapshot());
    assert_eq!(value(&mut doc, 2, 0).as_ref(), Some(&first));
    doc.commit(&[Op::SetAttribute {
        node: 2,
        name: "title".into(),
        value: vec![65],
    }])
    .unwrap();
    assert_eq!(value(&mut doc, 2, 0).as_ref(), Some(&first));
    let revision = doc.document_revision();
    doc.commit(&[text]).unwrap();
    assert_eq!(revision, doc.document_revision());
    let next = value(&mut doc, 2, 0).unwrap();
    assert_ne!(first, next);
    doc.commit(&[
        Op::Remove { parent: 0, node: 1 },
        Op::Append { parent: 0, node: 1 },
    ])
    .unwrap();
    assert_ne!(value(&mut doc, 2, 0).unwrap(), next);
    doc.commit(&[Op::Remove { parent: 0, node: 1 }]).unwrap();
    assert_eq!(value(&mut doc, 0, 0).as_deref(), Some("[]"));
    assert_eq!(value(&mut doc, 2, 0), None);
    assert_eq!(value(&mut doc, 2, 1), None);
}

#[test]
fn sheet_reads_keep_css_delimiters_and_never_return_partial_rules() {
    let mut doc = input(&r#"p {width: 20px} [title="}"] {color: red}"#.repeat(200));
    let before = doc.snapshot();
    let input = value(&mut doc, 2, 1).unwrap();
    let rules: Vec<(u16, String, Option<String>)> = serde_json::from_str(&input).unwrap();
    assert_eq!(rules.len(), 400);
    assert_eq!(rules[0], (1, "p { width: 20px; }".into(), Some("p".into())));
    assert!(rules[399].2.as_ref().unwrap().contains('}'));
    assert_eq!(value(&mut doc, 1, 0), None);
    for (id, index) in [(-1, 0), (0, 1), (2, 2), (99, 0)] {
        let (status, _) = query(&mut doc, QUERY_SHEET, id, index, &[], &mut []);
        assert_eq!(status, CALLBACK_REJECTED);
    }
    assert_eq!(before, doc.snapshot());
}
