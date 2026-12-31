use super::{
    DocumentBatchOperation as Op, HostDocumentBridge, SpinonDocumentOperation as Raw,
    SpinonDocumentReceipt, commit_callback,
};

fn text(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

fn field() -> Op {
    Op::CreateElement {
        id: 1,
        namespace: "http://www.w3.org/1999/xhtml".into(),
        name: "input".into(),
    }
}

fn attr(name: &str, s: &str) -> Op {
    Op::SetAttribute {
        node: 1,
        name: name.into(),
        value: text(s),
    }
}

fn select(b: &mut HostDocumentBridge) -> i32 {
    let direction = text("backward");
    let request = Raw {
        kind: 9,
        node_id: 1,
        parent_id: 1,
        before_id: 100,
        name: direction.as_ptr(),
        name_length: direction.len(),
        ..Raw::default()
    };
    let mut receipt = SpinonDocumentReceipt::default();
    let mut error = [0; 256];
    // 9번 명령과 포인터가 가리키는 문자열은 콜백이 반환할 때까지 유지한다.
    unsafe {
        commit_callback(
            std::ptr::from_mut(b).cast(),
            0,
            &request,
            1,
            &mut receipt,
            error.as_mut_ptr(),
            error.len(),
        )
    }
}

fn range(b: &HostDocumentBridge) -> [Option<i32>; 3] {
    [0, 1, 2].map(|i| b.selection_component(1, i).unwrap())
}

#[test]
fn selection_kind_is_distinct_from_the_native_editor() {
    for kind in [
        "search", "TeL", "PASSWORD", "URL", "", "unknown", " number ", "tİme",
    ] {
        let mut b = HostDocumentBridge::new().unwrap();
        let ops = [field(), attr("type", kind), attr("value", "a\u{1f4a1}b")];
        b.commit(&ops).unwrap();
        assert!(!b.input_element(1).unwrap().is_text_input());
        assert_eq!(select(&mut b), 0, "{kind}");
        assert_eq!(range(&b), [Some(1), Some(4), Some(-1)]);
        let mut renderer = HostDocumentBridge::new().unwrap();
        renderer.commit_renderer(&ops).unwrap();
        let before = renderer.snapshot();
        assert_ne!(select(&mut renderer), 0);
        assert_eq!(range(&renderer), [None; 3]);
        assert_eq!(renderer.snapshot(), before);
    }
}

#[test]
fn non_selectable_kinds_do_not_acquire_or_retain_positions() {
    for kind in "hidden email date month week time datetime-local number range color checkbox radio file submit image reset button".split_whitespace(){
        let mut b=HostDocumentBridge::new().unwrap();
        b.commit(&[field(),attr("value","123")]).unwrap();
        assert_eq!(select(&mut b),0);
        b.commit(&[attr("type",&kind.to_ascii_uppercase())]).unwrap();
        let before=b.snapshot();
        assert_eq!(range(&b),[None;3]);
        assert_ne!(select(&mut b),0,"{kind}");
        assert_eq!(b.snapshot(),before);
        b.commit(&[attr("type","search")]).unwrap();
        assert_eq!(range(&b),[Some(0);3]);
    }
}

#[test]
fn changing_to_url_trims_once_and_releases_only_the_removed_units() {
    let mut b = HostDocumentBridge::new().unwrap();
    b.commit(&[field(), attr("type", "text")]).unwrap();
    let base = b.string_units - 8;
    let value = [9, 32, 0xd83d, 65, 32, 66, 12, 32];
    b.set_input_value(1, value.to_vec(), 1, 3).unwrap();
    b.commit(&[attr("type", "tel")]).unwrap();
    assert_eq!(range(&b), [Some(1), Some(3), Some(0)]);
    let before = b.snapshot();
    let size = b.string_units;
    assert!(
        b.commit(&[attr("type", "url"), Op::Append { parent: 1, node: 1 }])
            .is_err()
    );
    assert_eq!(b.snapshot(), before);
    assert_eq!(b.string_units, size);
    assert_eq!(range(&b), [Some(1), Some(3), Some(0)]);
    b.commit(&[attr("type", "UrL")]).unwrap();
    assert_eq!(b.edited_value(1), Some(&value[2..6]));
    assert_eq!(range(&b), [Some(4), Some(4), Some(0)]);
    assert_eq!(b.string_units, base + 7 + 4);
    assert_eq!(select(&mut b), 0);
    b.commit(&[attr("type", "search"), attr("type", "URL")])
        .unwrap();
    assert_eq!(range(&b), [Some(1), Some(4), Some(-1)]);
    assert_eq!(b.string_units, base + 7 + 4);
    assert!(b.set_input_value(1, text(" bad"), 1, 1).is_err());
    assert_eq!(b.edited_value(1), Some(&value[2..6]));
    b.collect_unreachable(&[]).unwrap();
    assert_eq!(b.string_units, 0);
}

#[test]
fn trimmed_default_keeps_following_the_raw_attribute() {
    let mut b = HostDocumentBridge::new().unwrap();
    let raw = " \r\nabc\t ";
    b.commit(&[field(), attr("value", raw)]).unwrap();
    let size = b.string_units;
    b.commit(&[attr("type", "url"), attr("type", "tel")])
        .unwrap();
    assert_eq!(b.input_value(1).unwrap().0, text("abc"));
    assert!(b.edited_value(1).is_none());
    assert_eq!(b.string_units, size + 7);
    b.commit(&[attr("value", raw)]).unwrap();
    assert_eq!(b.input_value(1).unwrap().0, text(" abc\t "));
    assert_eq!(b.string_units, size + 7);
}

#[test]
fn url_padding_is_reusable_in_the_same_batch_but_not_after_rejection() {
    let mut b = HostDocumentBridge::new().unwrap();
    b.commit(&[field(), attr("type", "tel")]).unwrap();
    b.set_input_value(1, text("  abc "), 2, 4).unwrap();
    let size = b.string_units;
    let before = b.snapshot();
    b.string_units = super::MAX_DOCUMENT_STRING_UNITS;
    assert!(b.commit(&[attr("type", "url"), attr("id", "ab")]).is_err());
    assert_eq!(b.snapshot(), before);
    assert_eq!(b.string_units, super::MAX_DOCUMENT_STRING_UNITS);
    assert_eq!(b.edited_value(1), Some(text("  abc ").as_slice()));
    b.commit(&[attr("type", "url"), attr("id", "a")]).unwrap();
    assert_eq!(b.string_units, super::MAX_DOCUMENT_STRING_UNITS);
    assert_eq!(b.edited_value(1), Some(text("abc").as_slice()));
    b.string_units = size;
    b.collect_unreachable(&[]).unwrap();
    assert_eq!(b.string_units, 0);
}

#[test]
fn email_list_releases_only_actual_padding_and_rejects_invalid_writes() {
    let mut b = HostDocumentBridge::new().unwrap();
    b.commit(&[field(), attr("type", "tel"), attr("multiple", "")])
        .unwrap();
    b.set_input_value(1, text(" a@b  ,  c@d "), 0, 0).unwrap();
    let original = b.string_units;
    let saved = b.snapshot();
    b.string_units = super::MAX_DOCUMENT_STRING_UNITS;
    assert!(
        b.commit(&[
            attr("type", "url"),
            attr("type", "email"),
            attr("id", "abc")
        ])
        .is_err()
    );
    assert_eq!(b.snapshot(), saved);
    assert_eq!(b.string_units, super::MAX_DOCUMENT_STRING_UNITS);
    b.commit(&[attr("type", "url"), attr("type", "email"), attr("id", "ab")])
        .unwrap();
    assert_eq!(b.string_units, super::MAX_DOCUMENT_STRING_UNITS);
    assert_eq!(b.edited_value(1), Some(text("a@b,c@d").as_slice()));
    assert_eq!(range(&b), [None; 3]);
    let saved = b.snapshot();
    b.string_units = original;
    for value in [" a@b", "a@b ", "a@b ,c@d", "a@b, c@d", "a@b,\nc@d"] {
        assert!(
            b.commit(&[Op::SetInputValue {
                node: 1,
                value: text(value)
            }])
            .is_err()
        );
        assert_eq!(b.snapshot(), saved);
        assert_eq!(b.string_units, original);
    }
    b.collect_unreachable(&[]).unwrap();
    assert_eq!(b.string_units, 0);
}

#[test]
fn email_multiple_preserves_clean_default_until_the_attribute_is_written() {
    let mut b = HostDocumentBridge::new().unwrap();
    let raw = "  a@b , c@d\n ";
    b.commit(&[field(), attr("type", "email"), attr("value", raw)])
        .unwrap();
    let size = b.string_units;
    let saved = b.snapshot();
    b.string_units = super::MAX_DOCUMENT_STRING_UNITS - 14;
    assert!(b.commit(&[attr("multiple", "")]).is_err());
    assert_eq!(b.snapshot(), saved);
    assert_eq!(b.string_units, super::MAX_DOCUMENT_STRING_UNITS - 14);
    b.string_units = size;
    let remove = Op::RemoveAttribute {
        node: 1,
        name: "multiple".into(),
    };
    b.commit(std::slice::from_ref(&remove)).unwrap();
    assert!(b.edited_value(1).is_none());
    b.commit(&[attr("multiple", "")]).unwrap();
    assert_eq!(b.string_units, size + 15);
    b.commit(&[remove]).unwrap();
    b.commit(&[attr("value", "next")]).unwrap();
    assert_eq!(b.string_units, size + 7 + 4 - raw.len());
    assert_eq!(b.edited_value(1), Some(text("a@b,c@d").as_slice()));
    b.collect_unreachable(&[]).unwrap();
    assert_eq!(b.string_units, 0);
}

#[test]
fn switching_to_an_attribute_mode_keeps_the_value_in_the_same_budget() {
    let mut b = HostDocumentBridge::new().unwrap();
    b.commit(&[field(), attr("type", "password"), attr("value", "old")])
        .unwrap();
    b.set_input_value(1, text("new value"), 2, 4).unwrap();
    let before = b.snapshot();
    let size = b.string_units;
    assert!(
        b.commit(&[attr("type", "hidden"), Op::Append { parent: 1, node: 1 }])
            .is_err()
    );
    assert_eq!(b.snapshot(), before);
    assert_eq!(b.string_units, size);
    assert_eq!(range(&b), [Some(2), Some(4), Some(0)]);
    b.commit(&[attr("type", "hidden")]).unwrap();
    assert_eq!(b.string_units, size - 5);
    assert_eq!(b.input_value(1).unwrap().0.as_ref(), text("new value"));
    assert!(b.edited_value(1).is_none());
    assert_eq!(range(&b), [None; 3]);
    b.commit(&[attr("type", "radio"), attr("value", "")])
        .unwrap();
    assert!(b.input_value(1).unwrap().0.is_empty());
    b.commit(&[Op::RemoveAttribute {
        node: 1,
        name: "value".into(),
    }])
    .unwrap();
    assert_eq!(b.input_value(1).unwrap().0.as_ref(), text("on"));
    b.commit(&[attr("type", "text"), attr("value", "next")])
        .unwrap();
    assert_eq!(b.input_value(1).unwrap().0.as_ref(), text("next"));
    b.collect_unreachable(&[]).unwrap();
    assert_eq!(b.string_units, 0);
}

#[test]
fn switching_input_mode_reserves_the_missing_attribute_name_atomically() {
    let mut b = HostDocumentBridge::new().unwrap();
    b.commit(&[field()]).unwrap();
    b.set_input_value(1, vec![0xd800], 0, 0).unwrap();
    let size = b.string_units;
    let before = b.snapshot();
    b.string_units = super::MAX_DOCUMENT_STRING_UNITS - 14;
    assert!(b.commit(&[attr("type", "hidden")]).is_err());
    assert_eq!(b.string_units, super::MAX_DOCUMENT_STRING_UNITS - 14);
    assert_eq!(b.snapshot(), before);
    b.string_units -= 1;
    b.commit(&[attr("type", "hidden")]).unwrap();
    assert_eq!(b.string_units, super::MAX_DOCUMENT_STRING_UNITS);
    assert_eq!(b.input_value(1).unwrap().0.as_ref(), [0xd800]);
    b.string_units = size + 15;
    b.commit(&[attr("type", "text"), attr("type", "file")])
        .unwrap();
    assert!(b.input_value(1).unwrap().0.is_empty());
    b.commit(&[attr("type", "text")]).unwrap();
    assert_eq!(b.input_value(1).unwrap().0.as_ref(), [0xd800]);
    b.collect_unreachable(&[]).unwrap();
    assert_eq!(b.string_units, 0);
}

#[test]
fn number_sanitizes_raw_and_current_values_at_distinct_times() {
    for (kind, initial, expected) in [
        ("text", "1\r\n2", "12"),
        ("hidden", "1\r\n2", ""),
        ("number", "1\r\n2", ""),
        ("url", " 1.e2 ", "1.e2"),
        ("text", " 1.e2 ", ""),
        ("number", "1.7976931348623158e308", "1.7976931348623158e308"),
        ("number", "1.7976931348623159e308", ""),
        ("number", "-1e-700", "-1e-700"),
        ("number", ".1", ".1"),
        ("number", "1.", ""),
        ("number", "+7", ""),
    ] {
        let mut b = HostDocumentBridge::new().unwrap();
        b.commit(&[
            field(),
            attr("type", kind),
            attr("value", initial),
            attr("type", "NuMbEr"),
        ])
        .unwrap();
        assert_eq!(
            b.input_value(1).unwrap().0.as_ref(),
            text(expected),
            "{kind} {initial:?}"
        );
        assert!(b.edited_value(1).is_none());
        b.commit(&[attr("type", "text")]).unwrap();
        assert_eq!(b.input_value(1).unwrap().0.as_ref(), text(expected));
        b.commit(&[attr("value", initial)]).unwrap();
        assert_eq!(
            b.input_value(1).unwrap().0.as_ref(),
            text(&initial.replace(['\r', '\n'], ""))
        );
    }
}

#[test]
fn number_transition_accounts_for_edits_only_once_and_rolls_back() {
    for (value, trim, expected) in [
        (" 5 ", true, "5"),
        (" 5 ", false, ""),
        (" 5, 3 ", true, ""),
        ("1e309", false, ""),
        ("1.2e3", false, "1.2e3"),
        ("", false, ""),
    ] {
        let mut b = HostDocumentBridge::new().unwrap();
        b.commit(&[field(), attr("type", "text"), attr("value", "old")])
            .unwrap();
        let initial = b.string_units;
        b.set_input_value(1, text(value), 0, 0).unwrap();
        let before = b.snapshot();
        assert!(
            b.commit(&[attr("type", "number"), Op::Append { parent: 1, node: 1 }])
                .is_err()
        );
        assert_eq!(b.snapshot(), before);
        assert_eq!(b.string_units, initial + value.len());
        let mut ops = vec![];
        if trim {
            ops.push(attr("type", "url"));
        }
        ops.extend([
            attr("type", "number"),
            attr("type", "email"),
            attr("type", "number"),
        ]);
        b.commit(&ops).unwrap();
        assert_eq!(b.string_units, initial + 2 + expected.len(), "{value}");
        assert_eq!(b.edited_value(1), Some(text(expected).as_slice()));
        b.commit(&[attr("type", "hidden")]).unwrap();
        assert_eq!(
            b.string_units,
            initial - 1
                + if expected.is_empty() {
                    3
                } else {
                    expected.len()
                }
        );
        b.collect_unreachable(&[]).unwrap();
        assert_eq!(b.string_units, 0);
    }
}

#[test]
fn number_host_command_rejects_unsanitized_edits_without_partial_commit() {
    let mut b = HostDocumentBridge::new().unwrap();
    b.commit(&[field(), attr("type", "number"), attr("value", "5")])
        .unwrap();
    for value in [
        text("0x1"),
        text("-Infinity"),
        text("1e309"),
        text(" 5 "),
        text("1."),
        vec![0xd800],
    ] {
        let before = b.snapshot();
        let units = b.string_units;
        assert!(b.commit(&[Op::SetInputValue { node: 1, value }]).is_err());
        assert_eq!(b.snapshot(), before);
        assert_eq!(b.string_units, units);
        assert_eq!(b.input_value(1).unwrap().0.as_ref(), text("5"));
    }
}
