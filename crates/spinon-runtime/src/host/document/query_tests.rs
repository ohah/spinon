use super::*;
use crate::host::document::{DocumentBatchOperation, MAX_PENDING_EXTERNAL_IDS};

pub(super) fn query(
    bridge: &mut HostDocumentBridge,
    kind: i32,
    node_id: i32,
    index: i32,
    name: &[u16],
    output: &mut [u16],
) -> (i32, SpinonDocumentQueryResult) {
    let input = SpinonDocumentQuery {
        kind,
        node_id,
        index,
        name: if name.is_empty() {
            std::ptr::null()
        } else {
            name.as_ptr()
        },
        name_length: name.len(),
        output: if output.is_empty() {
            std::ptr::null_mut()
        } else {
            output.as_mut_ptr()
        },
        output_capacity: output.len(),
    };
    let mut result = SpinonDocumentQueryResult::default();
    let mut error = [0_i8; 256];
    let status = unsafe {
        query_callback(
            std::ptr::from_mut(bridge).cast(),
            &input,
            &mut result,
            error.as_mut_ptr(),
            error.len(),
        )
    };
    (status, result)
}

#[test]
fn committed_document_queries_return_utf16_and_stable_external_ids() {
    let mut bridge = HostDocumentBridge::new().unwrap();
    bridge
        .commit(&[
            DocumentBatchOperation::CreateElement {
                id: 41,
                namespace: HTML_NAMESPACE.to_owned(),
                name: "div".to_owned(),
            },
            DocumentBatchOperation::CreateText {
                id: 42,
                data: vec![b'a' as u16, 0xd800],
            },
            DocumentBatchOperation::Append {
                parent: 0,
                node: 41,
            },
            DocumentBatchOperation::Append {
                parent: 41,
                node: 42,
            },
            DocumentBatchOperation::SetAttribute {
                node: 41,
                name: "id".to_owned(),
                value: "proof".encode_utf16().collect(),
            },
        ])
        .unwrap();

    let (status, element) = query(&mut bridge, QUERY_NODE_INFO, 41, 0, &[], &mut []);
    assert_eq!(status, CALLBACK_BUFFER_TOO_SMALL);
    assert_eq!(element.exists, 1);
    assert_eq!(element.value, 1);
    assert_eq!(element.output_length, 3);
    let mut short_name = [0xeeee_u16; 1];
    let (status, short_result) = query(&mut bridge, QUERY_NODE_INFO, 41, 0, &[], &mut short_name);
    assert_eq!(status, CALLBACK_BUFFER_TOO_SMALL);
    assert_eq!(short_result.output_length, 3);
    assert_eq!(short_name, [0xeeee]);
    let mut name = [0_u16; 3];
    let (status, _) = query(&mut bridge, QUERY_NODE_INFO, 41, 0, &[], &mut name);
    assert_eq!(status, CALLBACK_OK);
    assert_eq!(String::from_utf16(&name).unwrap(), "DIV");

    let (status, child) = query(&mut bridge, QUERY_CHILD_AT, 41, 0, &[], &mut []);
    assert_eq!(status, CALLBACK_OK);
    assert_eq!(child.value, 42);
    let (status, parent) = query(&mut bridge, QUERY_PARENT, 42, 0, &[], &mut []);
    assert_eq!(status, CALLBACK_OK);
    assert_eq!(parent.value, 41);
    let (status, text_children) = query(&mut bridge, QUERY_CHILD_COUNT, 42, 0, &[], &mut []);
    assert_eq!(status, CALLBACK_OK);
    assert_eq!(text_children.value, 0);
    let (status, text_first_child) = query(&mut bridge, QUERY_CHILD_AT, 42, 0, &[], &mut []);
    assert_eq!(status, CALLBACK_OK);
    assert_eq!(text_first_child.exists, 0);

    let mut text = [0_u16; 2];
    let (status, text_result) = query(&mut bridge, QUERY_TEXT_CONTENT, 41, 0, &[], &mut text);
    assert_eq!(status, CALLBACK_OK);
    assert_eq!(text_result.output_length, 2);
    assert_eq!(text, [b'a' as u16, 0xd800]);

    let mut attribute = [0_u16; 5];
    let (status, attribute_result) = query(
        &mut bridge,
        QUERY_ATTRIBUTE,
        41,
        0,
        &"id".encode_utf16().collect::<Vec<_>>(),
        &mut attribute,
    );
    assert_eq!(status, CALLBACK_OK);
    assert_eq!(attribute_result.exists, 1);
    assert_eq!(String::from_utf16(&attribute).unwrap(), "proof");

    let (status, next_id) = query(&mut bridge, QUERY_NEXT_ID, 0, 0, &[], &mut []);
    assert_eq!(status, CALLBACK_OK);
    assert_eq!(next_id.value, 43);
}

#[test]
fn next_id_query_reserves_ids_and_enforces_pending_limit() {
    let mut bridge = HostDocumentBridge::new().unwrap();
    for expected in 1..=MAX_PENDING_EXTERNAL_IDS as i32 {
        let (status, result) = query(&mut bridge, QUERY_NEXT_ID, 0, 0, &[], &mut []);
        assert_eq!(status, CALLBACK_OK);
        assert_eq!(result.value, expected);
    }

    let input = SpinonDocumentQuery {
        kind: QUERY_NEXT_ID,
        ..SpinonDocumentQuery::default()
    };
    let mut result = SpinonDocumentQueryResult::default();
    let mut error = [0_i8; 256];
    let status = unsafe {
        query_callback(
            std::ptr::from_mut(&mut bridge).cast(),
            &input,
            &mut result,
            error.as_mut_ptr(),
            error.len(),
        )
    };
    assert_eq!(status, CALLBACK_REJECTED);
    let message = unsafe { std::ffi::CStr::from_ptr(error.as_ptr()) }.to_string_lossy();
    assert!(message.starts_with("QuotaExceededError:"));

    bridge
        .commit(&[DocumentBatchOperation::CreateText {
            id: 1,
            data: Vec::new(),
        }])
        .unwrap();
    let (status, result) = query(&mut bridge, QUERY_NEXT_ID, 0, 0, &[], &mut []);
    assert_eq!(status, CALLBACK_OK);
    assert_eq!(result.value, MAX_PENDING_EXTERNAL_IDS as i32 + 1);
}

#[test]
fn invalid_query_does_not_read_or_write_unchecked_buffers() {
    let mut bridge = HostDocumentBridge::new().unwrap();
    let invalid = SpinonDocumentQuery {
        kind: QUERY_ATTRIBUTE,
        node_id: 1,
        name: std::ptr::null(),
        name_length: 1,
        ..SpinonDocumentQuery::default()
    };
    let mut result = SpinonDocumentQueryResult::default();
    let mut error = [0_i8; 128];
    let status = unsafe {
        query_callback(
            std::ptr::from_mut(&mut bridge).cast(),
            &invalid,
            &mut result,
            error.as_mut_ptr(),
            error.len(),
        )
    };
    assert_eq!(status, CALLBACK_REJECTED);

    let status = unsafe {
        query_callback(
            std::ptr::null_mut(),
            &invalid,
            &mut result,
            error.as_mut_ptr(),
            error.len(),
        )
    };
    assert_eq!(status, CALLBACK_INVALID);

    let overlong_name = vec![b'a' as u16; MAX_QUERY_NAME_UNITS + 1];
    let invalid = SpinonDocumentQuery {
        name: overlong_name.as_ptr(),
        name_length: overlong_name.len(),
        ..invalid
    };
    let status = unsafe {
        query_callback(
            std::ptr::from_mut(&mut bridge).cast(),
            &invalid,
            &mut result,
            error.as_mut_ptr(),
            error.len(),
        )
    };
    assert_eq!(status, CALLBACK_REJECTED);
}

#[test]
fn selector_query_uses_scope_and_returns_static_ids_without_committing() {
    let mut bridge = HostDocumentBridge::new().unwrap();
    let mut output = [0xeeee; 8];
    let mut search = |node, mode, selector: &str| {
        let name: Vec<_> = selector.encode_utf16().collect();
        query(&mut bridge, QUERY_SELECTOR, node, mode, &name, &mut output)
    };
    assert_eq!(search(0, 0, "[/").0, CALLBACK_REJECTED);
    assert_eq!(search(0, 0, "div").1.exists, 0);
    assert_eq!(search(0, 2, "div").0, CALLBACK_REJECTED);
    assert_eq!(search(0, 5, "div").0, CALLBACK_REJECTED);
    let create = |id, name: &str| DocumentBatchOperation::CreateElement {
        id,
        namespace: HTML_NAMESPACE.to_owned(),
        name: name.to_owned(),
    };
    let append = |parent, node| DocumentBatchOperation::Append { parent, node };
    bridge
        .commit(&[
            create(1, "div"),
            create(2, "p"),
            create(3, "span"),
            create(4, "p"),
            append(1, 4),
            append(1, 2),
            append(2, 3),
        ])
        .unwrap();
    let revision = bridge.document_revision();
    let name: Vec<_> = ":scope > p, span, p".encode_utf16().collect();
    let (status, short) = query(&mut bridge, QUERY_SELECTOR, 1, 1, &name, &mut output[..4]);
    assert_eq!(status, CALLBACK_BUFFER_TOO_SMALL);
    assert_eq!(short.output_length, 5);
    assert_eq!(output, [0xeeee; 8]);
    let (status, all) = query(&mut bridge, QUERY_SELECTOR, 1, 1, &name, &mut output);
    assert_eq!(status, CALLBACK_OK);
    assert_eq!(all.value, 4);
    assert_eq!(
        String::from_utf16(&output[..all.output_length]).unwrap(),
        "4,2,3"
    );
    let mut lookup = |node, mode, selector: &str| {
        let name: Vec<_> = selector.encode_utf16().collect();
        let (status, result) = query(&mut bridge, QUERY_SELECTOR, node, mode, &name, &mut output);
        assert_eq!(status, CALLBACK_OK);
        (result.exists != 0).then_some(result.value)
    };
    assert_eq!(lookup(1, 2, ":root"), None);
    assert_eq!(lookup(1, 2, ":scope"), Some(1));
    assert_eq!(lookup(1, 0, "div"), None);
    assert_eq!(lookup(0, 0, "p"), None);
    assert_eq!(lookup(1, 0, "p"), Some(4));
    assert_eq!(lookup(3, 3, "p"), Some(2));
    assert_eq!(lookup(3, 3, ":scope"), Some(3));
    assert_eq!(lookup(1, 0, "p:has(> span)"), Some(2));
    assert_eq!(bridge.document_revision(), revision);
    assert!(bridge.reserved_external_ids.is_empty());
    bridge.commit(&[append(0, 1)]).unwrap();
    let name: Vec<_> = ":root > :nth-child(2)".encode_utf16().collect();
    let (status, result) = query(&mut bridge, QUERY_SELECTOR, 0, 0, &name, &mut []);
    assert_eq!(status, CALLBACK_OK);
    assert_eq!(result.value, 2);
}

#[test]
fn dom_layout_distinguishes_detached_from_pending_without_mutation() {
    let mut bridge = HostDocumentBridge::new().unwrap();
    bridge
        .commit(&[
            DocumentBatchOperation::CreateElement {
                id: 10,
                namespace: HTML_NAMESPACE.to_owned(),
                name: "div".to_owned(),
            },
            DocumentBatchOperation::CreateText {
                id: 11,
                data: Vec::new(),
            },
        ])
        .unwrap();
    let lookup = |doc: &mut HostDocumentBridge, id, index| {
        let (status, result) = query(doc, QUERY_LAYOUT, id, index, &[], &mut []);
        (status, result.exists, result.value, result.output_length)
    };
    for index in [0, 1] {
        assert_eq!(lookup(&mut bridge, 10, index), (CALLBACK_OK, 0, 0, 0));
        assert_eq!(lookup(&mut bridge, 11, index).0, CALLBACK_REJECTED);
        assert_eq!(lookup(&mut bridge, 12, index).0, CALLBACK_REJECTED);
    }
    assert_eq!(lookup(&mut bridge, 10, 2).0, CALLBACK_REJECTED);
    bridge
        .commit(&[DocumentBatchOperation::Append {
            parent: 0,
            node: 10,
        }])
        .unwrap();
    let before = bridge.snapshot();
    for index in [0, 1] {
        assert_eq!(lookup(&mut bridge, 10, index), (CALLBACK_OK, 0, 1, 0));
    }
    assert_eq!(before, bridge.snapshot());
}

#[test]
fn inline_style_candidates_are_read_only_through_buffer_growth_and_rejection() {
    use DocumentBatchOperation as Op;
    let mut bridge = HostDocumentBridge::new().unwrap();
    bridge
        .commit(&[
            Op::CreateElement {
                id: 1,
                namespace: HTML_NAMESPACE.to_owned(),
                name: "div".to_owned(),
            },
            Op::CreateText {
                id: 2,
                data: vec![65],
            },
            Op::Append { parent: 0, node: 1 },
            Op::SetAttribute {
                node: 1,
                name: "style".to_owned(),
                value: "width: 3px;".encode_utf16().collect(),
            },
        ])
        .unwrap();
    let state = |b: &HostDocumentBridge| {
        (
            b.document_revision(),
            b.render_tree_revision(),
            b.string_units(),
        )
    };
    let start = state(&bridge);
    let mut output = [0xeeee; 256];
    let input: Vec<_> = r#"["width","8px"]"#.encode_utf16().collect();
    let (status, short) = query(
        &mut bridge,
        QUERY_INLINE_STYLE,
        1,
        2,
        &input,
        &mut output[..2],
    );
    assert_eq!(status, CALLBACK_BUFFER_TOO_SMALL);
    assert!(short.output_length > 2);
    assert_eq!(output, [0xeeee; 256]);
    let (status, ready) = query(&mut bridge, QUERY_INLINE_STYLE, 1, 2, &input, &mut output);
    assert_eq!(status, CALLBACK_OK);
    assert_eq!(short.output_length, ready.output_length);
    let raw = String::from_utf16(&output[..ready.output_length]).unwrap();
    let result: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(
        result,
        serde_json::json!({
            "cssText":"width: 8px !important;","names":["width"],"value":"3px",
            "important":false,"write":true
        })
    );
    for (id, mode) in [(0, 0), (2, 0), (3, 0), (1, 5), (1, -1), (1, 2)] {
        assert_eq!(
            query(&mut bridge, QUERY_INLINE_STYLE, id, mode, &[], &mut output).0,
            CALLBACK_REJECTED
        );
    }
    let limit = vec![65; super::super::MAX_VALUE_UNITS + 1];
    assert_eq!(
        query(&mut bridge, QUERY_INLINE_STYLE, 1, 4, &limit, &mut output).0,
        CALLBACK_REJECTED
    );
    assert_eq!(state(&bridge), start);
    let value = result["cssText"].as_str().unwrap().encode_utf16().collect();
    bridge
        .commit(&[Op::SetAttribute {
            node: 1,
            name: "style".to_owned(),
            value,
        }])
        .unwrap();
    let after = state(&bridge);
    assert_eq!(after, (start.0 + 1, start.1 + 1, start.2 + 11));
}

#[path = "query/structure_tests.rs"]
mod structure_tests;

#[test]
fn element_name_query_retains_namespace_and_case_without_partial_writes() {
    let mut bridge = HostDocumentBridge::new().unwrap();
    bridge
        .commit(&[
            DocumentBatchOperation::CreateElement {
                id: 41,
                namespace: HTML_NAMESPACE.to_owned(),
                name: "div".to_owned(),
            },
            DocumentBatchOperation::CreateElement {
                id: 42,
                namespace: "urn:한글".to_owned(),
                name: "mixedCase".to_owned(),
            },
            DocumentBatchOperation::CreateText {
                id: 43,
                data: vec![0x73],
            },
        ])
        .unwrap();
    for (id, field, expected) in [
        (41, 0, HTML_NAMESPACE),
        (41, 1, "div"),
        (42, 0, "urn:한글"),
        (42, 1, "mixedCase"),
    ] {
        let mut short = [0xeeee; 2];
        let (status, size) = query(&mut bridge, QUERY_ELEMENT_NAME, id, field, &[], &mut short);
        assert_eq!(status, CALLBACK_BUFFER_TOO_SMALL);
        assert_eq!(size.output_length, expected.encode_utf16().count());
        assert_eq!(short, [0xeeee; 2]);
        let mut output = vec![0; size.output_length];
        let (status, ready) = query(&mut bridge, QUERY_ELEMENT_NAME, id, field, &[], &mut output);
        assert_eq!(status, CALLBACK_OK);
        assert_eq!(ready.exists, 1);
        assert_eq!(String::from_utf16(&output).unwrap(), expected);
    }
    for (id, field) in [(0, 0), (43, 0), (44, 1), (41, -1), (42, 2)] {
        assert_eq!(
            query(&mut bridge, QUERY_ELEMENT_NAME, id, field, &[], &mut []).0,
            CALLBACK_REJECTED
        );
    }
}

#[test]
fn image_size_query_rejects_other_nodes_and_distinguishes_detached_from_pending() {
    use DocumentBatchOperation as Op;
    let mut doc = HostDocumentBridge::new().unwrap();
    doc.commit(&[
        Op::CreateElement {
            id: 1,
            namespace: HTML_NAMESPACE.into(),
            name: "img".into(),
        },
        Op::CreateElement {
            id: 2,
            namespace: HTML_NAMESPACE.into(),
            name: "IMG".into(),
        },
        Op::CreateText {
            id: 3,
            data: vec![],
        },
    ])
    .unwrap();
    let lookup = |doc: &mut HostDocumentBridge, id, index| {
        let (status, result) = query(doc, QUERY_LAYOUT, id, index, &[], &mut []);
        (status, result.exists, result.value, result.output_length)
    };
    assert_eq!(lookup(&mut doc, 1, 2), (CALLBACK_OK, 0, 0, 0));
    for (id, index) in [(1, 3), (1, -1), (2, 2), (3, 2), (4, 2)] {
        assert_eq!(lookup(&mut doc, id, index).0, CALLBACK_REJECTED);
    }
    doc.commit(&[Op::Append { parent: 0, node: 1 }]).unwrap();
    let before = doc.snapshot();
    assert_eq!(lookup(&mut doc, 1, 2), (CALLBACK_OK, 0, 1, 0));
    assert_eq!(doc.snapshot(), before);
}
