use super::{
    HTML_NAMESPACE, HostDocumentBridge, QUERY_SELECTOR, QUERY_TEXT_VALIDITY, tests::query,
};
use crate::host::DocumentBatchOperation as Op;

fn add(id: i32, name: &str) -> Op {
    Op::CreateElement {
        id,
        namespace: HTML_NAMESPACE.into(),
        name: name.into(),
    }
}

fn set(node: i32, name: &str, value: &str) -> Op {
    Op::SetAttribute {
        node,
        name: name.into(),
        value: value.encode_utf16().collect(),
    }
}

fn matches(bridge: &mut HostDocumentBridge, node: i32, selector: &str) -> bool {
    let (status, out) = query(
        bridge,
        QUERY_SELECTOR,
        node,
        2,
        &selector.encode_utf16().collect::<Vec<_>>(),
        &mut [],
    );
    assert_eq!(status, 0, "{selector}");
    out.exists == 1
}

fn check(b: &mut HostDocumentBridge, key: &str) {
    let chrome: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/internal/evidence/c20-validity-2026-12-31/chrome.json"
    )))
    .unwrap();
    let saved = b.snapshot();
    let (status, out) = query(b, QUERY_TEXT_VALIDITY, 1, 0, &[], &mut []);
    assert_eq!((status, out.exists, out.output_length), (0, 1, 0), "{key}");
    assert!((0..=3).contains(&out.value));
    let actual = [
        out.value & 1 != 0,
        out.value & 2 != 0,
        matches(b, 1, ":valid"),
        matches(b, 1, ":invalid"),
        matches(b, 1, ":required"),
    ];
    let expected = chrome["rows"][key].as_str().unwrap().as_bytes();
    assert_eq!(
        actual,
        [0, 1, 3, 4, 6].map(|i| expected[i] == b'1'),
        "{key}"
    );
    assert_eq!(b.snapshot(), saved);
}

#[test]
fn current_value_and_ancestor_constraints_match_chrome() {
    let mut b = HostDocumentBridge::new().unwrap();
    b.commit(&[add(1, "input")]).unwrap();
    check(&mut b, "empty");
    b.commit(&[set(1, "required", "false")]).unwrap();
    check(&mut b, "detached");
    b.commit(&[Op::Append { parent: 0, node: 1 }]).unwrap();
    check(&mut b, "missing");
    for (key, value) in [
        ("filled", "7"),
        ("space", " "),
        ("line", "\r\n"),
        ("zero", "0"),
        ("emoji", "😀"),
        ("clear", ""),
    ] {
        b.commit(&[set(1, "value", value)]).unwrap();
        check(&mut b, key);
    }
    for (key, op) in [
        ("locked", set(1, "readonly", "")),
        ("both", set(1, "disabled", "false")),
        (
            "disabled",
            Op::RemoveAttribute {
                node: 1,
                name: "readonly".into(),
            },
        ),
        (
            "restored",
            Op::RemoveAttribute {
                node: 1,
                name: "disabled".into(),
            },
        ),
    ] {
        b.commit(&[op]).unwrap();
        check(&mut b, key);
    }
    b.commit(&[
        add(2, "fieldset"),
        set(2, "disabled", ""),
        add(3, "legend"),
        add(4, "datalist"),
        Op::Append { parent: 0, node: 2 },
        Op::Append { parent: 2, node: 3 },
        Op::Append { parent: 0, node: 4 },
    ])
    .unwrap();
    for (key, parent) in [
        ("fieldset", 2),
        ("legend", 3),
        ("datalist", 4),
        ("missing", 0),
    ] {
        b.commit(&[Op::Append { parent, node: 1 }]).unwrap();
        check(&mut b, key);
    }
    for kind in ["TeXt", "search", "tel", "password", "unknown"] {
        b.commit(&[set(1, "type", kind), set(1, "value", "")])
            .unwrap();
        check(&mut b, kind);
        b.commit(&[set(1, "value", "a")]).unwrap();
        check(&mut b, &format!("{kind} filled"));
    }
    b.commit(&[
        set(1, "type", "text"),
        set(1, "value", ""),
        Op::RemoveAttribute {
            node: 1,
            name: "required".into(),
        },
    ])
    .unwrap();
    check(&mut b, "optional");
}

#[test]
fn pending_ime_value_applies_to_the_editing_node_only() {
    let mut b = HostDocumentBridge::new().unwrap();
    for id in [1, 2] {
        b.commit_renderer(&[
            add(id, "input"),
            set(id, "required", ""),
            set(id, "value", ""),
            Op::Append {
                parent: 0,
                node: id,
            },
        ])
        .unwrap();
    }
    check(&mut b, "missing");
    b.begin_editor_input(1, &[0xac00], Some([1, 1]), true);
    check(&mut b, "filled");
    assert!(matches(&mut b, 1, "input:valid[value='']"));
    assert!(matches(&mut b, 2, "input:invalid[value='']"));
    b.finish_text_selection();
    check(&mut b, "missing");
    b.commit_renderer(&[set(1, "value", "가")]).unwrap();
    b.begin_editor_input(1, &[], Some([0, 0]), false);
    check(&mut b, "clear");
    assert!(matches(&mut b, 1, "input:invalid[value='가']"));
    b.finish_text_selection();
    check(&mut b, "filled");
}

#[test]
fn unknown_constraints_do_not_claim_a_valid_text_input() {
    let mut b = HostDocumentBridge::new().unwrap();
    b.commit(&[
        add(1, "input"),
        set(1, "pattern", "[0-9]"),
        add(2, "input"),
        set(2, "minlength", "5"),
        add(3, "input"),
        set(3, "type", "email"),
        add(4, "div"),
        Op::CreateElement {
            id: 5,
            namespace: "urn:other".into(),
            name: "input".into(),
        },
        add(6, "input"),
        set(6, "type", "number"),
    ])
    .unwrap();
    for id in 1..=6 {
        let (status, out) = query(&mut b, QUERY_TEXT_VALIDITY, id, 0, &[], &mut []);
        assert_eq!((status, out.exists), (0, 0));
        assert!(!matches(&mut b, id, ":valid,:invalid"));
    }
    for (id, index, name) in [(1, 1, &[][..]), (1, 0, &[7][..]), (99, 0, &[][..])] {
        assert_ne!(
            query(&mut b, QUERY_TEXT_VALIDITY, id, index, name, &mut []).0,
            0
        );
    }
}

#[test]
fn custom_validity_survives_editing_and_keeps_ineligible_messages_hidden() {
    use super::QUERY_VALIDATION_MESSAGE;
    let mut b = HostDocumentBridge::new().unwrap();
    b.commit_renderer(&[
        add(1, "input"),
        set(1, "required", ""),
        Op::Append { parent: 0, node: 1 },
    ])
    .unwrap();
    let chrome: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/internal/evidence/c20-custom-validity-2026-12-31/chrome.json"
    )))
    .unwrap();
    let message: Vec<_> = "중복된 이름입니다".encode_utf16().collect();
    assert_eq!(
        b.set_custom_validity(1, message.clone())
            .unwrap()
            .node_count,
        1
    );
    let check = |b: &mut HostDocumentBridge, key: &str| {
        let row = chrome["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row[0] == key)
            .unwrap();
        let expected = row[1].as_str().unwrap().as_bytes();
        let saved = b.snapshot();
        let (status, flags) = query(b, QUERY_TEXT_VALIDITY, 1, 0, &[], &mut []);
        assert_eq!((status, flags.exists, flags.output_length), (0, 1, 0));
        let mut buffer = [0u16; 64];
        let (status, out) = query(b, QUERY_VALIDATION_MESSAGE, 1, 0, &[], &mut buffer);
        assert_eq!((status, out.exists, out.value), (0, 1, flags.value));
        assert_eq!(
            [
                flags.value & 1 != 0,
                flags.value & 2 != 0,
                flags.value & 4 != 0,
                matches(b, 1, ":valid"),
                matches(b, 1, ":invalid")
            ],
            [0, 1, 2, 4, 5].map(|i| expected[i] == b'1'),
            "{key}"
        );
        assert_eq!(
            String::from_utf16(&buffer[..out.output_length]).unwrap(),
            row[2].as_str().unwrap()
        );
        assert_eq!(b.snapshot(), saved);
    };
    check(&mut b, "both");
    b.begin_editor_input(1, &[0xac00], Some([1, 1]), true);
    check(&mut b, "filled");
    b.finish_text_selection();
    check(&mut b, "both");
    let (status, small) = query(&mut b, QUERY_VALIDATION_MESSAGE, 1, 0, &[], &mut [0]);
    assert_eq!((status, small.output_length), (1, message.len()));
    b.commit_renderer(&[set(1, "value", "A"), set(1, "disabled", "")])
        .unwrap();
    check(&mut b, "disabled");
    b.commit_renderer(&[
        Op::RemoveAttribute {
            node: 1,
            name: "disabled".into(),
        },
        set(1, "readonly", ""),
    ])
    .unwrap();
    check(&mut b, "readonly");
    b.commit_renderer(&[Op::RemoveAttribute {
        node: 1,
        name: "readonly".into(),
    }])
    .unwrap();
    check(&mut b, "resume");
    b.set_custom_validity(1, vec![]).unwrap();
    check(&mut b, "clear");
    for (id, index, name) in [
        (1, 1, &[][..]),
        (1, 0, &[65][..]),
        (0, 0, &[][..]),
        (9, 0, &[][..]),
    ] {
        assert_ne!(
            query(&mut b, QUERY_VALIDATION_MESSAGE, id, index, name, &mut []).0,
            0
        );
    }
}
