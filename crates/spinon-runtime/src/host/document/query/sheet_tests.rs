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
    for (id, index) in [(-1, 0), (0, 1), (2, 4), (99, 0)] {
        let (status, _) = query(&mut doc, QUERY_SHEET, id, index, &[], &mut []);
        assert_eq!(status, CALLBACK_REJECTED);
    }
    assert_eq!(before, doc.snapshot());
}

#[test]
fn rule_edits_preserve_source_and_roll_back_together_with_replacement() {
    use crate::host::document::MAX_DOCUMENT_STRING_UNITS;
    let text = "p{width:10px}";
    let mut doc = input(text);
    let id = doc.handle(2).unwrap();
    let token = value(&mut doc, 2, 0).unwrap();
    let used = doc.string_units;
    let before = doc.snapshot();
    let css = "p { width: 23px; }";
    let receipt = doc.edit_sheet(2, &token, false, Some(css.into())).unwrap();
    assert_eq!(receipt.changed, 1);
    assert!(receipt.render_tree_revision > before.render_tree_revision().get());
    let edited = doc.snapshot();
    assert_eq!(edited.text_content(id).unwrap().to_string_lossy(), text);
    assert_eq!(doc.string_units, used + css.len());
    assert_eq!(value(&mut doc, 2, 0), Some(token.clone()));
    assert!(value(&mut doc, 2, 1).unwrap().contains("23px"));
    let set = Op::SetText {
        node: 3,
        data: text.encode_utf16().collect(),
    };
    assert!(
        doc.commit(&[set.clone(), Op::Append { parent: 1, node: 1 }])
            .is_err()
    );
    assert_eq!(edited, doc.snapshot());
    assert_eq!(doc.string_units, used + css.len());
    doc.string_units = MAX_DOCUMENT_STRING_UNITS;
    assert!(
        doc.edit_sheet(2, &token, true, Some(css.repeat(2)))
            .unwrap_err()
            .starts_with("QuotaExceededError")
    );
    assert_eq!(edited, doc.snapshot());
    assert_eq!(doc.string_units, MAX_DOCUMENT_STRING_UNITS);
    doc.string_units = used + css.len();
    doc.commit(&[set]).unwrap();
    assert_eq!(doc.string_units, used);
    let fresh = value(&mut doc, 2, 0).unwrap();
    assert_ne!(fresh, token);
    assert!(doc.edit_sheet(2, &token, true, Some(css.into())).is_err());
    assert!(value(&mut doc, 2, 1).unwrap().contains("10px"));
    assert_eq!(doc.sheet_flags(2), 0);
    doc.edit_sheet(2, &fresh, true, Some(String::new()))
        .unwrap();
    assert_eq!(doc.sheet_flags(2), 3);
    assert_eq!(value(&mut doc, 2, 1).unwrap(), "[]");
    doc.commit(&[
        Op::Remove { parent: 0, node: 1 },
        Op::Append { parent: 0, node: 1 },
    ])
    .unwrap();
    assert_eq!(doc.sheet_flags(2), 0);
    assert!(value(&mut doc, 2, 1).unwrap().contains("10px"));
}

#[test]
fn only_a_single_dom_sheet_operation_can_target_the_connected_renderer_sheet() {
    use crate::host::document::{
        SpinonDocumentOperation as Raw, SpinonDocumentReceipt, commit_callback,
    };
    let mut doc = HostDocumentBridge::new().unwrap();
    doc.commit_renderer(&[
        Op::CreateElement {
            id: 1,
            namespace: HTML_NAMESPACE.into(),
            name: "style".into(),
        },
        Op::Append { parent: 0, node: 1 },
    ])
    .unwrap();
    let token: Vec<_> = value(&mut doc, 1, 0).unwrap().encode_utf16().collect();
    let css: Vec<_> = "div { width: 23px; }".encode_utf16().collect();
    let op = Raw {
        kind: 10,
        node_id: 1,
        before_id: 1,
        name: token.as_ptr(),
        name_length: token.len(),
        value: css.as_ptr(),
        value_length: css.len(),
        ..Default::default()
    };
    let submit = |doc: &mut HostDocumentBridge, writer, ops: &[Raw]| {
        let mut receipt = SpinonDocumentReceipt::default();
        // 토큰과 규칙, 명령 배열의 수명은 동기 호출보다 길다.
        unsafe {
            commit_callback(
                std::ptr::from_mut(doc).cast(),
                writer,
                ops.as_ptr(),
                ops.len(),
                &mut receipt,
                std::ptr::null_mut(),
                0,
            )
        }
    };
    let old = doc.snapshot();
    for invalid in [
        Raw { node_id: 0, ..op },
        Raw { before_id: 0, ..op },
        Raw { parent_id: 2, ..op },
        Raw {
            value: std::ptr::null(),
            ..op
        },
    ] {
        assert!(submit(&mut doc, 0, &[invalid]) < 0);
    }
    assert!(submit(&mut doc, 0, &[op, op]) < 0);
    assert!(submit(&mut doc, 1, &[op]) < 0);
    assert_eq!(doc.snapshot(), old);
    assert_eq!(submit(&mut doc, 0, &[op]), 0);
    assert!(value(&mut doc, 1, 1).unwrap().contains("23px"));
    let condition: Vec<_> = "screen".encode_utf16().collect();
    let media = Raw {
        kind: 12,
        before_id: 0,
        value: condition.as_ptr(),
        value_length: condition.len(),
        ..op
    };
    let bad = [0xd800_u16];
    let previous = doc.snapshot();
    for invalid in [
        Raw {
            node_id: 0,
            ..media
        },
        Raw {
            before_id: 1,
            ..media
        },
        Raw {
            parent_id: 1,
            ..media
        },
        Raw {
            namespace_length: 1,
            ..media
        },
        Raw {
            name_length: 0,
            ..media
        },
        Raw {
            value: std::ptr::null(),
            ..media
        },
        Raw {
            value: bad.as_ptr(),
            value_length: 1,
            ..media
        },
    ] {
        assert!(submit(&mut doc, 0, &[invalid]) < 0);
    }
    assert!(submit(&mut doc, 1, &[media]) < 0);
    assert!(submit(&mut doc, 0, &[media, op]) < 0);
    assert_eq!(previous, doc.snapshot());
    assert_eq!(submit(&mut doc, 0, &[media]), 0);
    assert_eq!(value(&mut doc, 1, 3).as_deref(), Some("screen"));
    let attr = Op::SetAttribute {
        node: 1,
        name: "media".into(),
        value: "print".encode_utf16().collect(),
    };
    assert!(doc.commit(std::slice::from_ref(&attr)).is_err());
    assert_eq!(value(&mut doc, 1, 3).as_deref(), Some("screen"));
    doc.commit_renderer(&[attr]).unwrap();
    assert_eq!(value(&mut doc, 1, 3).as_deref(), Some("print"));
    assert!(value(&mut doc, 1, 1).unwrap().contains("23px"));
    assert!(
        doc.commit(&[Op::SetAttribute {
            node: 1,
            name: "title".into(),
            value: vec![65]
        }])
        .is_err()
    );
}

#[test]
fn declaration_queries_keep_the_document_unchanged_even_on_retry_or_invalid_input() {
    let mut doc = input("p{width:10px}");
    let before = doc.snapshot();
    let before_usage = doc.string_units;
    let request = serde_json::json!(["width: 10px;", r#"["width","29px"]"#]).to_string();
    let units: Vec<u16> = request.encode_utf16().collect();
    let mut short = [0xffff];
    let (status, first) = query(&mut doc, QUERY_RULE_STYLE, 0, 2, &units, &mut short);
    assert_eq!(status, CALLBACK_BUFFER_TOO_SMALL);
    assert_eq!(short, [0xffff]);
    let mut output = vec![0; first.output_length];
    let (status, second) = query(&mut doc, QUERY_RULE_STYLE, 0, 2, &units, &mut output);
    assert_eq!(status, CALLBACK_OK);
    assert_eq!(second.output_length, first.output_length);
    let result: serde_json::Value =
        serde_json::from_str(&String::from_utf16(&output).unwrap()).unwrap();
    assert_eq!(result["cssText"], "width: 29px !important;");
    assert_eq!(result["value"], "10px");
    assert_eq!(result["write"], true);
    let malformed: Vec<u16> = "[]".encode_utf16().collect();
    let too_long = vec![32; crate::host::document::MAX_VALUE_UNITS + 1];
    for (node, mode, body) in [
        (2, 2, &units),
        (0, 13, &units),
        (0, 6, &units),
        (0, 5, &malformed),
        (0, 1, &too_long),
    ] {
        let (status, _) = query(&mut doc, QUERY_RULE_STYLE, node, mode, body, &mut short);
        assert_eq!(status, CALLBACK_REJECTED);
        assert_eq!(short, [0xffff]);
    }
    assert_eq!(before, doc.snapshot());
    assert_eq!(before_usage, doc.string_units);
}

#[test]
fn group_rows_return_structured_fields_without_changing_the_source() {
    let mut doc = input(r"@scope to (.끝) { @container c\)ard (width > 10px) { p {} } } @scope {}");
    let before = doc.snapshot();
    let units = doc.string_units;
    let rows: serde_json::Value = serde_json::from_str(&value(&mut doc, 2, 2).unwrap()).unwrap();
    assert_eq!(rows.as_array().unwrap().len(), 4);
    assert_eq!(rows[0][5], serde_json::json!([null, ".끝"]));
    assert_eq!(
        rows[1][5],
        serde_json::json!([[r"c\)ard", "c)ard", "(width > 10px)"]])
    );
    assert_eq!(rows[2].as_array().unwrap().len(), 5);
    assert_eq!(rows[3][5], serde_json::json!([null, null]));
    assert_eq!(before, doc.snapshot());
    assert_eq!(units, doc.string_units);
}

#[test]
fn nested_rows_and_insert_candidates_preserve_the_sheet_on_retry_and_failure() {
    let mut doc = input("p{width:10px;@media all{ & > b {height:2px} }}");
    let token = value(&mut doc, 2, 0).unwrap();
    let before = doc.snapshot();
    let usage = doc.string_units;
    let rows: serde_json::Value = serde_json::from_str(&value(&mut doc, 2, 2).unwrap()).unwrap();
    assert_eq!(
        rows,
        serde_json::json!([
            [0, 1, "style", "p", "width: 10px;"],
            [1, 4, "media", "all", ""],
            [2, 1, "style", "& > b", "height: 2px;"]
        ])
    );
    let body: Vec<u16> = r#"["","> span {width:12px}","style"]"#.encode_utf16().collect();
    let mut short = [0xffff];
    let (status, first) = query(&mut doc, QUERY_INSERT_TREE, 0, 0, &body, &mut short);
    assert_eq!(status, CALLBACK_BUFFER_TOO_SMALL);
    assert_eq!(short, [0xffff]);
    let mut out = vec![0; first.output_length];
    let (status, second) = query(&mut doc, QUERY_INSERT_TREE, 0, 0, &body, &mut out);
    assert_eq!(status, CALLBACK_OK);
    assert_eq!(first.output_length, second.output_length);
    assert_eq!(
        String::from_utf16(&out).unwrap(),
        r#"[[0,1,"style","& > span","width: 12px;"]]"#
    );
    let unknown: Vec<u16> = r#"["","a {}","bad"]"#.encode_utf16().collect();
    let too_long = vec![32; crate::host::document::MAX_VALUE_UNITS + 1];
    for (node, index, units) in [
        (1, 0, &body),
        (0, -1, &body),
        (0, 0, &unknown),
        (0, 0, &too_long),
    ] {
        let (status, _) = query(&mut doc, QUERY_INSERT_TREE, node, index, units, &mut short);
        assert_eq!(status, CALLBACK_REJECTED);
        assert_eq!(short, [0xffff]);
    }
    assert_eq!(value(&mut doc, 2, 0), Some(token));
    assert_eq!(before, doc.snapshot());
    assert_eq!(usage, doc.string_units);
}

#[test]
fn sheet_media_preserves_rules_and_tracks_explicit_empty_and_attribute_writes() {
    use crate::host::document::MAX_DOCUMENT_STRING_UNITS;
    let mut doc = input("div { width: 10px }");
    let base = doc.string_units;
    let token = value(&mut doc, 2, 0).unwrap();
    let attribute = Op::SetAttribute {
        node: 2,
        name: "media".into(),
        value: "PRINT".encode_utf16().collect(),
    };
    let remove = Op::RemoveAttribute {
        node: 2,
        name: "media".into(),
    };
    doc.commit(std::slice::from_ref(&attribute)).unwrap();
    let with_attribute = doc.string_units;
    assert_eq!(value(&mut doc, 2, 3).as_deref(), Some("PRINT"));
    doc.edit_sheet_media(2, &token, "screen".into()).unwrap();
    assert_eq!(doc.string_units, with_attribute + 6);
    let before = doc.snapshot();
    assert!(
        doc.commit(&[attribute.clone(), Op::Remove { parent: 3, node: 1 }])
            .is_err()
    );
    assert!(doc.commit_renderer(std::slice::from_ref(&remove)).is_err());
    assert_eq!(before, doc.snapshot());
    assert_eq!(doc.string_units, with_attribute + 6);
    assert_eq!(value(&mut doc, 2, 3).as_deref(), Some("screen"));
    doc.string_units = MAX_DOCUMENT_STRING_UNITS;
    let failure = doc
        .edit_sheet_media(2, &token, "screen, print".into())
        .unwrap_err();
    assert!(failure.contains("QuotaExceededError"));
    assert_eq!(doc.string_units, MAX_DOCUMENT_STRING_UNITS);
    assert_eq!(doc.snapshot(), before);
    doc.string_units = with_attribute + 6;
    let css = "p { width: 29px }";
    doc.edit_sheet(2, &token, true, Some(css.into())).unwrap();
    assert_eq!(value(&mut doc, 2, 3).as_deref(), Some("screen"));
    doc.commit(&[attribute]).unwrap();
    assert_eq!(value(&mut doc, 2, 3).as_deref(), Some("PRINT"));
    assert_eq!(doc.string_units, with_attribute + css.len());
    doc.edit_sheet_media(2, &token, String::new()).unwrap();
    assert_eq!(value(&mut doc, 2, 3).as_deref(), Some(""));
    assert_eq!(doc.sheet_flags(2), 3);
    assert!(value(&mut doc, 2, 1).unwrap().contains("29px"));
    doc.commit(std::slice::from_ref(&remove)).unwrap();
    doc.edit_sheet_media(2, &token, "print".into()).unwrap();
    doc.commit(&[remove]).unwrap();
    assert_eq!(value(&mut doc, 2, 3).as_deref(), Some("print"));
    assert_eq!(doc.string_units, base + css.len() + 5);
    doc.commit(&[
        Op::Remove { parent: 1, node: 2 },
        Op::Append { parent: 1, node: 2 },
    ])
    .unwrap();
    assert_eq!(doc.string_units, base);
    assert!(doc.edit_sheet_media(2, &token, "all".into()).is_err());
    assert_eq!(value(&mut doc, 2, 3).as_deref(), Some(""));
    let fresh = value(&mut doc, 2, 0).unwrap();
    doc.edit_sheet_media(2, &fresh, "💡".into()).unwrap();
    assert_eq!(doc.string_units, base + 2);
    doc.commit(&[Op::SetText {
        node: 3,
        data: "div { width: 10px }".encode_utf16().collect(),
    }])
    .unwrap();
    assert_eq!(doc.string_units, base);
    assert_eq!(value(&mut doc, 2, 3).as_deref(), Some(""));
}
