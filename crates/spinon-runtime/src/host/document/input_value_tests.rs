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
    assert_eq!(bridge.string_units, base + "value".len() + value.len());
    let node = bridge.document.node(bridge.handle(1).unwrap()).unwrap();
    let spinon_core::HostNodeKind::Element(el) = node.kind() else {
        panic!()
    };
    let range = el.selection_request().unwrap();
    assert_eq!((range.start, range.end, range.backward), (1, 3, false));
    assert_eq!(run(&mut bridge, 0, &[replace(&[0xd83d], 1, 1)]).0, 0);
    assert_eq!(bridge.input_value(1).unwrap().0, [0xd83d]);
    assert_eq!(selection(&bridge), [1, 1, 0]);
    assert_eq!(run(&mut bridge, 0, &[replace(&[], 0, 0)]).0, 0);
    assert!(bridge.input_value(1).unwrap().0.is_empty());
    assert_eq!(bridge.string_units, base + "value".len());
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
    assert_eq!(bridge.input_value(1).unwrap().0, value);
}
