use super::{
    DocumentBatchOperation as Op, HostDocumentBridge, SpinonDocumentOperation as Raw,
    SpinonDocumentReceipt, commit_callback,
};

fn input(id: i32) -> Op {
    Op::CreateElement {
        id,
        namespace: "http://www.w3.org/1999/xhtml".into(),
        name: "input".into(),
    }
}

fn run(bridge: &mut HostDocumentBridge, writer: i32, raw: &[Raw]) -> (i32, SpinonDocumentReceipt) {
    let mut receipt = SpinonDocumentReceipt::default();
    let mut error = [0; 256];
    // 각 시험은 호출이 끝날 때까지 원문과 명령 배열을 소유한다.
    let code = unsafe {
        commit_callback(
            std::ptr::from_mut(bridge).cast(),
            writer,
            raw.as_ptr(),
            raw.len(),
            &mut receipt,
            error.as_mut_ptr(),
            error.len(),
        )
    };
    (code, receipt)
}

fn replace(value: &[u16], start: i32, end: i32) -> Raw {
    Raw {
        kind: 13,
        node_id: 1,
        parent_id: start,
        before_id: end,
        value: value.as_ptr(),
        value_length: value.len(),
        ..Raw::default()
    }
}

fn selection(bridge: &HostDocumentBridge) -> [i32; 3] {
    [0, 1, 2].map(|part| bridge.selection_component(1, part).unwrap().unwrap())
}

#[test]
fn input_value_and_range_advance_together_in_one_commit() {
    let mut bridge = HostDocumentBridge::new().unwrap();
    let old = bridge
        .commit(&[input(1), Op::Append { parent: 0, node: 1 }])
        .unwrap();
    let base = bridge.string_units;
    let value: Vec<_> = "a💙한".encode_utf16().collect();
    let (code, receipt) = run(&mut bridge, 0, &[replace(&value, 1, 3)]);
    assert_eq!(code, 0);
    assert_eq!(receipt.document_revision, old.document_revision + 1);
    assert_eq!(receipt.render_tree_revision, old.render_tree_revision + 1);
    assert_eq!(bridge.input_value(1).unwrap().0, value);
    assert_eq!(selection(&bridge), [1, 3, 0]);
    assert_eq!(bridge.string_units, base + value.len());
    let node = bridge.document.node(bridge.handle(1).unwrap()).unwrap();
    let spinon_core::HostNodeKind::Element(el) = node.kind() else {
        panic!()
    };
    let range = el.selection_request().unwrap();
    assert_eq!((range.start, range.end, range.backward), (1, 3, false));
    assert_eq!(run(&mut bridge, 0, &[replace(&[0xd83d], 1, 1)]).0, 0);
    assert_eq!(bridge.input_value(1).unwrap().0.as_ref(), [0xd83d]);
    assert_eq!(selection(&bridge), [1, 1, 0]);
    assert_eq!(run(&mut bridge, 0, &[replace(&[], 0, 0)]).0, 0);
    assert!(bridge.input_value(1).unwrap().0.is_empty());
    assert_eq!(bridge.string_units, base);
    assert_eq!(selection(&bridge), [0, 0, 0]);
}

#[test]
fn rejected_range_preserves_text_selection_usage_and_owner() {
    let mut bridge = HostDocumentBridge::new().unwrap();
    let original: Vec<_> = "이전".encode_utf16().collect();
    bridge
        .commit(&[
            input(1),
            input(2),
            Op::SetAttribute {
                node: 2,
                name: "type".into(),
                value: "number".encode_utf16().collect(),
            },
        ])
        .unwrap();
    bridge.commit_renderer(&[input(3)]).unwrap();
    assert_eq!(run(&mut bridge, 0, &[replace(&original, 0, 2)]).0, 0);
    let value = [120];
    let op = replace(&value, 0, 1);
    let revision = bridge.document_revision();
    let units = bridge.string_units;
    for (writer, ops) in [
        (1, vec![op]),
        (0, vec![op, op]),
        (0, vec![Raw { node_id: 2, ..op }]),
        (0, vec![Raw { node_id: 3, ..op }]),
        (0, vec![Raw { node_id: 4, ..op }]),
        (
            0,
            vec![Raw {
                parent_id: -1,
                ..op
            }],
        ),
        (
            0,
            vec![Raw {
                parent_id: 1,
                before_id: 0,
                ..op
            }],
        ),
        (0, vec![Raw { before_id: 2, ..op }]),
        (
            0,
            vec![Raw {
                namespace_length: 1,
                ..op
            }],
        ),
        (
            0,
            vec![Raw {
                name_length: 1,
                ..op
            }],
        ),
        (
            0,
            vec![Raw {
                value: std::ptr::null(),
                ..op
            }],
        ),
        (0, vec![replace(&[13], 0, 0)]),
    ] {
        assert_ne!(run(&mut bridge, writer, &ops).0, 0);
        assert_eq!(bridge.document_revision(), revision);
        assert_eq!(bridge.string_units, units);
        assert_eq!(bridge.input_value(1).unwrap().0, original);
        assert_eq!(selection(&bridge), [0, 2, 0]);
        assert!(bridge.input_value(2).unwrap().0.is_empty());
        assert!(bridge.input_value(3).unwrap().0.is_empty());
    }
    assert_eq!(run(&mut bridge, 0, &[op]).0, 0);
    assert_eq!(bridge.input_value(1).unwrap().0.as_ref(), value);
}

#[test]
fn edited_text_survives_default_changes_and_has_a_separate_budget() {
    let mut b = HostDocumentBridge::new().unwrap();
    b.commit(&[input(1)]).unwrap();
    let base = b.string_units;
    let attr = |name: &str, value: &str| Op::SetAttribute {
        node: 1,
        name: name.into(),
        value: value.encode_utf16().collect(),
    };
    b.commit(&[attr("value", "ab")]).unwrap();
    let current = [49, 50, 51, 52];
    assert_eq!(run(&mut b, 0, &[replace(&current, 1, 4)]).0, 0);
    assert_eq!(b.string_units, base + 5 + 2 + 4);
    b.commit(&[attr("value", "x")]).unwrap();
    assert_eq!(b.input_value(1).unwrap().0.as_ref(), current);
    assert_eq!(selection(&b), [1, 4, 0]);
    assert_eq!(b.string_units, base + 5 + 1 + 4);
    b.commit(&[Op::RemoveAttribute {
        node: 1,
        name: "value".into(),
    }])
    .unwrap();
    assert_eq!(b.input_value(1).unwrap().0.as_ref(), current);
    assert_eq!(selection(&b), [1, 4, 0]);
    assert_eq!(b.string_units, base + 4);
    let size = b.string_units;
    let previous = b.snapshot();
    b.string_units = super::MAX_DOCUMENT_STRING_UNITS;
    assert_eq!(run(&mut b, 0, &[replace(&[65; 5], 0, 5)]).0, -4);
    assert_eq!(b.snapshot(), previous);
    assert_eq!(selection(&b), [1, 4, 0]);
    b.string_units = size;
    b.commit(&[attr("type", "number")]).unwrap();
    assert_eq!(b.input_value(1).unwrap().0.as_ref(), current);
    b.commit(&[attr("type", "hidden")]).unwrap();
    assert_eq!(b.string_units, base + 4 + 6 + 5 + current.len());
    assert_eq!(b.input_value(1).unwrap().0.as_ref(), current);
    assert!(b.edited_value(1).is_none());
    b.commit(&[attr("type", "text")]).unwrap();
    assert_eq!(run(&mut b, 0, &[replace(&current, 0, 4)]).0, 0);
    assert_eq!(b.collect_unreachable(&[]).unwrap(), 1);
    assert_eq!(b.string_units, 0);
}

fn custom(id: i32, message: &[u16]) -> Raw {
    Raw {
        kind: 14,
        node_id: id,
        value: message.as_ptr(),
        value_length: message.len(),
        ..Raw::default()
    }
}

#[test]
fn custom_validity_preserves_renderer_ownership_selection_and_budget() {
    let mut bridge = HostDocumentBridge::new().unwrap();
    let old = bridge
        .commit_renderer(&[
            input(1),
            Op::SetAttribute {
                node: 1,
                name: "value".into(),
                value: vec![65, 66],
            },
            Op::Append { parent: 0, node: 1 },
        ])
        .unwrap();
    let base = bridge.string_units;
    let previous = selection(&bridge);
    let initial = bridge.snapshot();
    let msg = [0xd800, 0, 13, 10, 0xdd00];
    let (status, receipt) = run(&mut bridge, 0, &[custom(1, &msg)]);
    assert_eq!(status, 0);
    assert_eq!(receipt.document_revision, old.document_revision + 1);
    assert_eq!(receipt.render_tree_revision, old.render_tree_revision + 1);
    assert_eq!(bridge.string_units, base + 4);
    assert_ne!(bridge.snapshot(), initial);
    let changed = bridge.snapshot();
    let normalized = [0xd800, 0, 10, 0xdd00];
    let (status, again) = run(&mut bridge, 0, &[custom(1, &normalized)]);
    assert_eq!((status, again.changed), (0, 0));
    assert_eq!(bridge.snapshot(), changed);
    assert_eq!(bridge.string_units, base + 4);
    assert_ne!(run(&mut bridge, 0, &[replace(&[67], 1, 1)]).0, 0);
    assert_eq!(bridge.input_value(1).unwrap().0.as_ref(), [65, 66]);
    assert_eq!(selection(&bridge), previous);
    assert_eq!(run(&mut bridge, 0, &[custom(1, &[10])]).0, 0);
    assert_eq!(bridge.string_units, base + 1);
    assert_eq!(run(&mut bridge, 0, &[custom(1, &[])]).0, 0);
    assert_eq!(bridge.string_units, base);
    assert_eq!(selection(&bridge), previous);
}

#[test]
fn custom_validity_rejects_invalid_batches_and_releases_detached_text() {
    let mut b = HostDocumentBridge::new().unwrap();
    let mut non_html = input(3);
    if let Op::CreateElement { namespace, .. } = &mut non_html {
        *namespace = "urn:other".into();
    }
    b.commit(&[
        input(1),
        Op::CreateText {
            id: 2,
            data: vec![65],
        },
        non_html,
    ])
    .unwrap();
    let ok = custom(1, &[65]);
    assert_eq!(run(&mut b, 0, &[ok]).0, 0);
    let previous = b.snapshot();
    let size = b.string_units;
    for (writer, ops) in [
        (1, vec![ok]),
        (2, vec![ok]),
        (0, vec![ok, ok]),
        (0, vec![custom(0, &[66])]),
        (0, vec![custom(2, &[66])]),
        (0, vec![custom(3, &[66])]),
        (0, vec![custom(4, &[66])]),
        (0, vec![Raw { parent_id: 1, ..ok }]),
        (0, vec![Raw { before_id: 1, ..ok }]),
        (
            0,
            vec![Raw {
                name_length: 1,
                ..ok
            }],
        ),
        (
            0,
            vec![Raw {
                namespace_length: 1,
                ..ok
            }],
        ),
        (
            0,
            vec![Raw {
                value: std::ptr::null(),
                ..ok
            }],
        ),
    ] {
        assert_eq!(run(&mut b, writer, &ops).0, -2);
        assert_eq!(b.snapshot(), previous);
        assert_eq!(b.string_units, size);
    }
    let overflow = vec![65; super::MAX_VALUE_UNITS + 1];
    assert_ne!(run(&mut b, 0, &[custom(1, &overflow)]).0, 0);
    assert_eq!(b.string_units, size);
    b.string_units = super::MAX_DOCUMENT_STRING_UNITS;
    assert_eq!(run(&mut b, 0, &[custom(1, &[66, 67])]).0, -4);
    assert_eq!(b.snapshot(), previous);
    assert_eq!(b.string_units, super::MAX_DOCUMENT_STRING_UNITS);
    b.string_units = size;
    assert_eq!(b.collect_unreachable(&[]).unwrap(), 3);
    assert_eq!(b.string_units, 0);
    assert_ne!(run(&mut b, 0, &[ok]).0, 0);
}

#[test]
fn preserving_value_requires_owner_matching_text_or_a_fresh_clone() {
    let mut b = HostDocumentBridge::new().unwrap();
    b.commit(&[
        input(1),
        Op::SetAttribute {
            node: 1,
            name: "value".into(),
            value: vec![65, 10, 66],
        },
    ])
    .unwrap();
    b.commit_renderer(&[input(2)]).unwrap();
    let value = [65, 66];
    let op = Raw {
        kind: 15,
        ..replace(&value, 0, 0)
    };
    let previous = b.snapshot();
    let size = b.string_units;
    for (writer, raw) in [
        (0, vec![Raw { before_id: 1, ..op }]),
        (0, vec![Raw { parent_id: 1, ..op }]),
        (
            0,
            vec![Raw {
                value_length: 1,
                ..op
            }],
        ),
        (
            0,
            vec![Raw {
                name_length: 1,
                ..op
            }],
        ),
        (
            0,
            vec![Raw {
                namespace_length: 1,
                ..op
            }],
        ),
        (
            0,
            vec![Raw {
                value: std::ptr::null(),
                ..op
            }],
        ),
        (0, vec![op, op]),
        (1, vec![op]),
        (
            1,
            vec![Raw {
                node_id: 2,
                value_length: 0,
                ..op
            }],
        ),
        (
            0,
            vec![Raw {
                node_id: 2,
                value_length: 0,
                ..op
            }],
        ),
    ] {
        assert_ne!(run(&mut b, writer, &raw).0, 0);
        assert_eq!(b.snapshot(), previous);
        assert_eq!(b.string_units, size);
    }
    assert_eq!(run(&mut b, 0, &[op]).0, 0);
    assert_eq!(b.string_units, size + 2);
    assert_eq!(b.edited_value(1), Some(value.as_slice()));
    b.commit(&[
        input(3),
        Op::SetInputValue {
            node: 3,
            value: vec![],
        },
    ])
    .unwrap();
    assert_eq!(b.edited_value(3), Some([].as_slice()));
    let before = b.snapshot();
    let size = b.string_units;
    for (id, text) in [(4, vec![65, 13]), (5, vec![10])] {
        assert!(
            b.commit(&[
                input(id),
                Op::SetInputValue {
                    node: id,
                    value: text
                }
            ])
            .is_err()
        );
        assert_eq!(b.snapshot(), before);
        assert!(b.handle(id).is_none());
        assert_eq!(b.string_units, size);
    }
}
