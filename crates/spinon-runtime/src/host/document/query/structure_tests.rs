use super::*;

#[test]
fn structure_compares_code_units_and_reads_copy_names_without_publishing() {
    use DocumentBatchOperation::{Append, CreateElement, CreateText, SetAttribute};
    let mut bridge = HostDocumentBridge::new().unwrap();
    for id in [1, 3] {
        bridge
            .commit(&[
                CreateElement {
                    id,
                    namespace: HTML_NAMESPACE.into(),
                    name: "span".into(),
                },
                SetAttribute {
                    node: id,
                    name: "title".into(),
                    value: vec![0xd800],
                },
                SetAttribute {
                    node: id,
                    name: "class".into(),
                    value: vec![],
                },
                CreateText {
                    id: id + 1,
                    data: vec![0xd800, 0, 0xdfff],
                },
                Append {
                    parent: id,
                    node: id + 1,
                },
            ])
            .unwrap();
    }
    let revision = bridge.document_revision();
    let equal =
        |b: &mut HostDocumentBridge, x, y| query(b, QUERY_EQUAL, x, y, &[], &mut []).1.value;
    assert_eq!(equal(&mut bridge, 1, 3), 1);
    assert_eq!(equal(&mut bridge, 1, 2), 0);
    assert_eq!(equal(&mut bridge, 2, 4), 1);
    let (status, size) = query(&mut bridge, QUERY_COPY_NAMES, 1, 0, &[], &mut []);
    assert_eq!(status, CALLBACK_BUFFER_TOO_SMALL);
    let mut names = vec![0; size.output_length];
    assert_eq!(
        query(&mut bridge, QUERY_COPY_NAMES, 1, 0, &[], &mut names).0,
        CALLBACK_OK
    );
    assert_eq!(
        String::from_utf16(&names).unwrap(),
        r#"["span","title","class"]"#
    );
    for (kind, id, index) in [
        (QUERY_COPY_NAMES, 2, 0),
        (QUERY_EQUAL, 1, 0),
        (QUERY_EQUAL, 1, 5),
    ] {
        assert_eq!(
            query(&mut bridge, kind, id, index, &[], &mut names).0,
            CALLBACK_REJECTED
        );
    }
    assert_eq!(bridge.document_revision(), revision);
    bridge
        .commit(&[DocumentBatchOperation::SetText {
            node: 4,
            data: vec![0xd801, 0, 0xdfff],
        }])
        .unwrap();
    assert_eq!(equal(&mut bridge, 1, 3), 0);
    assert_eq!(equal(&mut bridge, 2, 4), 0);
    bridge
        .commit(&[
            DocumentBatchOperation::SetText {
                node: 4,
                data: vec![0xd800, 0, 0xdfff],
            },
            SetAttribute {
                node: 1,
                name: "title".into(),
                value: vec![0xd801],
            },
        ])
        .unwrap();
    assert_eq!(equal(&mut bridge, 1, 3), 0);
    assert_eq!(equal(&mut bridge, 2, 4), 1);
}

#[test]
fn copy_candidates_do_not_reserve_or_reuse_issued_ids() {
    use DocumentBatchOperation::{Append, CreateText};
    let mut b = HostDocumentBridge::new().unwrap();
    let ids = |b: &mut HostDocumentBridge, n| query(b, QUERY_COPY_IDS, 0, n, &[], &mut []);
    assert_eq!(b.next_external_id().unwrap(), 1);
    for n in [0, -1, 256, i32::MAX] {
        assert_eq!(ids(&mut b, n).0, CALLBACK_REJECTED);
    }
    assert_eq!(ids(&mut b, 255).1.value, 2);
    assert_eq!(ids(&mut b, 2).1.value, 2);
    assert_eq!(b.reserved_external_ids.len(), 1);
    let original = b.document_revision();
    assert!(
        b.commit(&[
            CreateText {
                id: 2,
                data: vec![]
            },
            CreateText {
                id: 3,
                data: vec![]
            },
            Append { parent: 2, node: 3 }
        ])
        .is_err()
    );
    assert_eq!(b.document_revision(), original);
    assert_eq!(b.node_count(), 0);
    assert_eq!(b.reserved_external_ids.len(), 1);
    assert_eq!(ids(&mut b, 2).1.value, 4);
    b.commit(&[CreateText {
        id: 4,
        data: vec![],
    }])
    .unwrap();
    assert_eq!(ids(&mut b, 2).1.value, 5);
    assert!(
        b.commit(&[CreateText {
            id: 4,
            data: vec![]
        }])
        .is_err()
    );
    assert_eq!(b.node_count(), 1);
    b.next_external_id = Some(i32::MAX);
    assert_eq!(ids(&mut b, 2).0, CALLBACK_REJECTED);
    assert_eq!(ids(&mut b, 1).1.value, i32::MAX);
    b.next_external_id = None;
    assert_eq!(ids(&mut b, 1).0, CALLBACK_REJECTED);
}

fn read_names(bridge: &mut HostDocumentBridge, id: i32) -> String {
    let (status, size) = query(bridge, QUERY_COPY_NAMES, id, 1, &[], &mut []);
    assert_eq!(status, CALLBACK_BUFFER_TOO_SMALL);
    let mut names = vec![0; size.output_length];
    assert_eq!(
        query(bridge, QUERY_COPY_NAMES, id, 1, &[], &mut names).0,
        CALLBACK_OK
    );
    String::from_utf16(&names).unwrap()
}

#[test]
fn ordered_attributes_rollback_and_equality() {
    use DocumentBatchOperation::{CreateElement, RemoveAttribute, SetAttribute};
    let mut bridge = HostDocumentBridge::new().unwrap();
    let title = |node| SetAttribute {
        node,
        name: "title".into(),
        value: vec![123],
    };
    let remove = RemoveAttribute {
        node: 1,
        name: "title".into(),
    };
    for id in [1, 2] {
        bridge
            .commit(&[
                CreateElement {
                    id,
                    namespace: HTML_NAMESPACE.into(),
                    name: "div".into(),
                },
                SetAttribute {
                    node: id,
                    name: "title".into(),
                    value: vec![456],
                },
                SetAttribute {
                    node: id,
                    name: "class".into(),
                    value: vec![],
                },
                title(id),
            ])
            .unwrap();
    }
    let revision = bridge.document_revision();
    assert!(
        bridge
            .commit(&[remove.clone(), title(1), title(99)])
            .is_err()
    );
    assert_eq!(bridge.document_revision(), revision);
    assert_eq!(read_names(&mut bridge, 1), r#"["div","title","class"]"#);
    bridge.commit(&[remove, title(1)]).unwrap();
    assert_eq!(bridge.document_revision(), revision + 1);
    assert_eq!(read_names(&mut bridge, 1), r#"["div","class","title"]"#);
    assert_eq!(read_names(&mut bridge, 2), r#"["div","title","class"]"#);
    assert_eq!(
        query(&mut bridge, QUERY_EQUAL, 1, 2, &[], &mut []).1.value,
        1
    );
    assert_eq!(
        query(&mut bridge, QUERY_COPY_NAMES, 1, 2, &[], &mut []).0,
        CALLBACK_REJECTED
    );
}

#[test]
fn ordered_attributes_read_beyond_copy_budget() {
    use DocumentBatchOperation::{CreateElement, SetAttribute};
    let mut bridge = HostDocumentBridge::new().unwrap();
    bridge
        .commit(&[CreateElement {
            id: 1,
            namespace: HTML_NAMESPACE.into(),
            name: "div".into(),
        }])
        .unwrap();
    let ops = (0..256)
        .map(|i| SetAttribute {
            node: 1,
            name: format!("a{i}"),
            value: vec![],
        })
        .collect::<Vec<_>>();
    bridge.commit(&ops).unwrap();
    assert_eq!(
        query(&mut bridge, QUERY_COPY_NAMES, 1, 0, &[], &mut []).0,
        CALLBACK_REJECTED
    );
    let names: Vec<String> = serde_json::from_str(&read_names(&mut bridge, 1)).unwrap();
    assert_eq!(names.len(), 257);
    for (i, key) in names[1..].iter().enumerate() {
        assert_eq!(key, &format!("a{i}"));
    }
}
