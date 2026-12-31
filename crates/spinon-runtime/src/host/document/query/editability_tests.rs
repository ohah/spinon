use super::{HostDocumentBridge, QUERY_SELECTOR, tests::query};
use crate::host::DocumentBatchOperation as Op;

#[test]
fn editor_matches_use_pending_text_without_overwriting_the_committed_attribute() {
    let mut bridge = HostDocumentBridge::new().unwrap();
    let set = |node, name: &str, value: &str| Op::SetAttribute {
        node,
        name: name.into(),
        value: value.encode_utf16().collect(),
    };
    for id in [1, 2] {
        bridge
            .commit_renderer(&[
                Op::CreateElement {
                    id,
                    namespace: "http://www.w3.org/1999/xhtml".into(),
                    name: "input".into(),
                },
                Op::Append {
                    parent: 0,
                    node: id,
                },
                set(id, "placeholder", "Hint"),
                set(id, "required", "false"),
                set(id, "value", ""),
            ])
            .unwrap();
    }
    let check = |b: &mut HostDocumentBridge, selector: &str, expected: &str| {
        let mut out = [0; 64];
        let (status, r) = query(
            b,
            QUERY_SELECTOR,
            0,
            1,
            &selector.encode_utf16().collect::<Vec<_>>(),
            &mut out,
        );
        assert_eq!(status, 0, "{selector}");
        assert_eq!(
            String::from_utf16_lossy(&out[..r.output_length]),
            expected,
            "{selector}"
        );
    };
    let before = bridge.snapshot();
    check(&mut bridge, "input:invalid", "1,2");
    check(&mut bridge, "input:valid", "");
    check(&mut bridge, ":read-write:placeholder-shown", "1,2");
    bridge.begin_editor_input(1, &[b'7' as u16], Some([1, 1]), false);
    check(&mut bridge, ":placeholder-shown", "2");
    check(&mut bridge, "input:valid", "1");
    check(&mut bridge, "input:invalid", "2");
    check(&mut bridge, "input[value='']", "1,2");
    bridge.finish_text_selection();
    assert_eq!(bridge.snapshot(), before);
    check(&mut bridge, "input:invalid", "1,2");
    check(&mut bridge, ":placeholder-shown", "1,2");
    bridge
        .commit_renderer(&[set(1, "value", "7"), set(2, "readonly", "false")])
        .unwrap();
    check(&mut bridge, ":read-write:not(:placeholder-shown)", "1");
    check(&mut bridge, ":read-only:enabled:placeholder-shown", "2");
    check(&mut bridge, "input:valid", "1");
    check(&mut bridge, "input:invalid", "");
    bridge.begin_editor_input(1, &[], Some([0, 0]), true);
    check(&mut bridge, ":placeholder-shown", "1,2");
    check(&mut bridge, "input[value='7']", "1");
    check(&mut bridge, "input:valid", "");
    check(&mut bridge, "input:invalid", "1");
    bridge
        .commit_renderer(&[set(1, "value", ""), set(2, "disabled", "")])
        .unwrap();
    bridge.finish_text_selection();
    check(&mut bridge, ":placeholder-shown", "1,2");
    check(&mut bridge, ":read-only:disabled", "2");
    check(&mut bridge, "input:invalid", "1");
    check(&mut bridge, "input:valid", "");
}
