use super::tests::query;
use super::*;
use crate::host::document::{
    MAX_DOCUMENT_STRING_UNITS, MAX_VALUE_UNITS, SpinonDocumentOperation as Raw,
    SpinonDocumentReceipt, commit_callback,
};

fn submit(doc: &mut HostDocumentBridge, writer: i32, ops: &[Raw]) -> i32 {
    let mut receipt = SpinonDocumentReceipt::default();
    // 이 모듈의 호출자는 명령 배열과 각 문자열을 동기 호출이 끝날 때까지 보관한다.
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
}

fn command(value: &[u16]) -> Raw {
    Raw {
        kind: 11,
        value: value.as_ptr(),
        value_length: value.len(),
        ..Default::default()
    }
}

#[test]
fn adopted_sheet_command_keeps_usage_and_snapshot_on_rejection_and_collection() {
    let mut doc = HostDocumentBridge::new().unwrap();
    let source = r#"["p{--v:😀}","p{--v:😀}"]"#;
    let payload: Vec<_> = source.encode_utf16().collect();
    let op = command(&payload);
    let start = doc.snapshot();
    let long = vec![32; MAX_VALUE_UNITS + 1];
    let bad: Vec<_> = r#"["a",1]"#.encode_utf16().collect();
    for invalid in [
        Raw { node_id: 1, ..op },
        Raw { parent_id: 1, ..op },
        Raw { before_id: 1, ..op },
        Raw {
            namespace_length: 1,
            ..op
        },
        Raw {
            name_length: 1,
            ..op
        },
        Raw {
            value: std::ptr::null(),
            ..op
        },
        command(&[0xd800]),
        command(&long),
        command(&bad),
    ] {
        assert_ne!(submit(&mut doc, 0, &[invalid]), 0);
    }
    assert_ne!(submit(&mut doc, 1, &[op]), 0);
    assert_ne!(submit(&mut doc, 0, &[op, op]), 0);
    assert_eq!(doc.snapshot(), start);
    assert_eq!(doc.string_units, 0);
    assert_eq!(submit(&mut doc, 0, &[op]), 0);
    let accepted = doc.snapshot();
    let units = 2 * "p{--v:😀}".encode_utf16().count();
    assert_eq!(doc.string_units, units);
    assert_eq!(accepted.adopted_style_sheets(), ["p{--v:😀}", "p{--v:😀}"]);
    assert_eq!(doc.collect_unreachable(&[]).unwrap(), 0);
    assert_eq!(submit(&mut doc, 0, &[op]), 0);
    assert_eq!(accepted, doc.snapshot());
    doc.string_units = MAX_DOCUMENT_STRING_UNITS;
    let larger: Vec<_> = r#"["b{width:100px;height:11px}"]"#.encode_utf16().collect();
    assert_eq!(submit(&mut doc, 0, &[command(&larger)]), -4);
    assert_eq!(accepted, doc.snapshot());
    assert_eq!(doc.string_units, MAX_DOCUMENT_STRING_UNITS);
    doc.string_units = units;
    let empty: Vec<_> = "[]".encode_utf16().collect();
    assert_eq!(submit(&mut doc, 0, &[command(&empty)]), 0);
    assert_eq!(doc.string_units, 0);
    assert!(doc.snapshot().adopted_style_sheets().is_empty());
    assert_eq!(doc.collect_unreachable(&[]).unwrap(), 0);
}

#[test]
fn parse_queries_never_attach_sheets_and_handle_output_retries() {
    let mut doc = HostDocumentBridge::new().unwrap();
    let before = doc.snapshot();
    for (kind, source, want) in [
        (
            QUERY_PARSE_SHEET,
            r#"@import "a"; p{width:12px}"#,
            r#"[[0,1,"style","p","width: 12px;"]]"#,
        ),
        (
            QUERY_MEDIA_LIST,
            "SCREEN, invalid ???, print",
            r#"["screen","not all","print"]"#,
        ),
        (
            QUERY_INSERT_TREE,
            r#"["a{}","/*x*/ @ImPoRt 'b';","constructed"]"#,
            r#""SyntaxError""#,
        ),
    ] {
        let body: Vec<_> = source.encode_utf16().collect();
        let mut short = [0xffff];
        let index = i32::from(kind == QUERY_INSERT_TREE);
        let (code, first) = query(&mut doc, kind, 0, index, &body, &mut short);
        assert_eq!(code, CALLBACK_BUFFER_TOO_SMALL);
        assert_eq!(short, [0xffff]);
        let mut buffer = vec![0; first.output_length];
        let (code, second) = query(&mut doc, kind, 0, index, &body, &mut buffer);
        assert_eq!(code, CALLBACK_OK);
        assert_eq!(first.output_length, second.output_length);
        assert_eq!(String::from_utf16(&buffer).unwrap(), want);
        let excess = vec![32; MAX_VALUE_UNITS + 1];
        for (node, field, input) in [(1, 0, &body), (0, -1, &body), (0, index, &excess)] {
            let (code, _) = query(&mut doc, kind, node, field, input, &mut short);
            assert_eq!(code, CALLBACK_REJECTED);
            assert_eq!(short, [0xffff]);
        }
    }
    assert_eq!(doc.snapshot(), before);
}
