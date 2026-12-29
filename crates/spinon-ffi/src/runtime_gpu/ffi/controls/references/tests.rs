use super::*;
use spinon_core::{
    AttributeName, DocumentChangeBatch, DocumentOperation as Op, HostDocument, HostParent, OwnerId,
};

fn commit(doc: &mut HostDocument, ops: impl IntoIterator<Item = Op>) {
    let mut batch = DocumentChangeBatch::new(OwnerId::new(1).unwrap(), doc.document_revision());
    for op in ops {
        batch.push(op);
    }
    doc.commit(batch).unwrap();
}

fn node(doc: &mut HostDocument, parent: Option<HostNodeHandle>, kind: &str) -> HostNodeHandle {
    let node = doc.reserve_node_handle().unwrap();
    let create = if let Some(text) = kind.strip_prefix('#') {
        Op::CreateText {
            node,
            data: text.into(),
        }
    } else {
        Op::CreateElement {
            node,
            namespace: "http://www.w3.org/1999/xhtml".into(),
            local_name: kind.into(),
        }
    };
    commit(
        doc,
        [
            create,
            Op::InsertBefore {
                parent: parent.map_or(HostParent::Root, HostParent::Node),
                node,
                before: None,
            },
        ],
    );
    node
}

fn set(node: HostNodeHandle, key: &str, value: &str) -> Op {
    Op::SetAttribute {
        node,
        name: AttributeName::new(None, key).unwrap(),
        value: value.into(),
    }
}

fn resolve(doc: &HostDocumentSnapshot, n: HostNodeHandle) -> Option<String> {
    let HostNodeKind::Element(el) = doc.node(n)?.kind() else {
        return None;
    };
    References::new(doc, &|_| true).name(el)
}

#[test]
fn resolves_in_idref_order_including_self_and_does_not_follow_another_reference() {
    let mut doc = HostDocument::new().unwrap();
    let root = node(&mut doc, None, "div");
    let label = node(&mut doc, Some(root), "span");
    let button = node(&mut doc, Some(root), "button");
    node(&mut doc, Some(label), "#검색");
    node(&mut doc, Some(button), "#진행");
    commit(
        &mut doc,
        [
            set(label, "id", "설명"),
            set(button, "id", "확인"),
            set(label, "aria-labelledby", "확인"),
            set(button, "aria-label", "저장"),
            set(button, "aria-labelledby", "missing\t확인\r설명\n확인"),
        ],
    );
    assert_eq!(
        resolve(&doc.snapshot(), button).as_deref(),
        Some("저장 검색 저장")
    );
    assert_eq!(resolve(&doc.snapshot(), label).as_deref(), Some("저장"));
}

#[test]
fn first_connected_id_follows_reordering_and_old_snapshot_is_stable() {
    let mut doc = HostDocument::new().unwrap();
    let root = node(&mut doc, None, "div");
    let parent = HostParent::Node(root);
    let first = node(&mut doc, Some(root), "span");
    let second = node(&mut doc, Some(root), "img");
    let field = node(&mut doc, Some(root), "input");
    node(&mut doc, Some(first), "#첫째");
    commit(
        &mut doc,
        [
            set(first, "id", "same"),
            set(second, "id", "same"),
            set(second, "alt", "둘째"),
            set(field, "aria-labelledby", "same"),
        ],
    );
    let old = doc.snapshot();
    commit(
        &mut doc,
        [Op::InsertBefore {
            parent,
            node: second,
            before: Some(first),
        }],
    );
    assert_eq!(resolve(&doc.snapshot(), field).as_deref(), Some("둘째"));
    commit(
        &mut doc,
        [
            Op::RemoveChild {
                parent,
                node: second,
            },
            Op::RemoveChild {
                parent,
                node: first,
            },
        ],
    );
    assert_eq!(resolve(&doc.snapshot(), field), None);
    assert_eq!(resolve(&old, field).as_deref(), Some("첫째"));
}

#[test]
fn ignores_non_html_sources_and_never_exposes_field_values_or_injected_scripts() {
    let mut doc = HostDocument::new().unwrap();
    let root = node(&mut doc, None, "div");
    let button = node(&mut doc, Some(root), "button");
    let input = node(&mut doc, Some(root), "input");
    let script = node(&mut doc, Some(root), "script");
    node(&mut doc, Some(script), "#개인 코드");
    let foreign = doc.reserve_node_handle().unwrap();
    commit(
        &mut doc,
        [
            Op::CreateElement {
                node: foreign,
                namespace: "urn:other".to_string(),
                local_name: "button".to_string(),
            },
            Op::InsertBefore {
                parent: HostParent::Node(root),
                node: foreign,
                before: None,
            },
            set(foreign, "id", "other"),
            set(foreign, "aria-label", "제외"),
            set(script, "id", "js"),
            set(input, "id", "editor"),
            set(input, "value", "사용자가 쓴 값"),
            set(input, "placeholder", "힌트"),
            set(button, "aria-labelledby", "other editor js"),
        ],
    );
    assert_eq!(resolve(&doc.snapshot(), button), None);
    commit(&mut doc, [set(input, "aria-label", "검색")]);
    assert_eq!(resolve(&doc.snapshot(), button).as_deref(), Some("검색"));
}

#[test]
fn uses_utf16_ids_and_html_spaces_without_normalizing_unrelated_keys() {
    let mut doc = HostDocument::new().unwrap();
    let root = node(&mut doc, None, "div");
    let title = node(&mut doc, Some(root), "p");
    let button = node(&mut doc, Some(root), "button");
    node(&mut doc, Some(title), "#  가  \t 나  ");
    commit(
        &mut doc,
        [
            set(title, "id", "A\u{a0}B"),
            set(button, "aria-labelledby", "\u{c}A\u{a0}B\t"),
        ],
    );
    assert_eq!(resolve(&doc.snapshot(), button).as_deref(), Some(" 가 나 "));
    let key = DomString::from_utf16(vec![0xd800]);
    commit(
        &mut doc,
        [
            Op::SetAttribute {
                node: title,
                name: AttributeName::new(None, "id").unwrap(),
                value: key.clone(),
            },
            set(button, "aria-labelledby", "�"),
        ],
    );
    assert_eq!(resolve(&doc.snapshot(), button), None);
    commit(
        &mut doc,
        [Op::SetAttribute {
            node: button,
            name: AttributeName::new(None, "aria-labelledby").unwrap(),
            value: key,
        }],
    );
    assert_eq!(resolve(&doc.snapshot(), button).as_deref(), Some(" 가 나 "));
}

#[test]
fn direct_hidden_text_is_read_but_hidden_descendants_of_visible_text_are_not() {
    let mut doc = HostDocument::new().unwrap();
    let root = node(&mut doc, None, "div");
    let button = node(&mut doc, Some(root), "button");
    let title = node(&mut doc, Some(root), "span");
    node(&mut doc, Some(title), "#가");
    let inner = node(&mut doc, Some(title), "span");
    node(&mut doc, Some(inner), "#나");
    node(&mut doc, Some(title), "#다");
    commit(
        &mut doc,
        [
            set(title, "id", "title"),
            set(button, "aria-labelledby", "title"),
        ],
    );
    let snapshot = doc.snapshot();
    let HostNodeKind::Element(el) = snapshot.node(button).unwrap().kind() else {
        unreachable!()
    };
    assert_eq!(resolve(&snapshot, button).as_deref(), Some("가나다"));
    assert_eq!(
        References::new(&snapshot, &|id| id != inner.id())
            .name(el)
            .as_deref(),
        Some("가다")
    );
    assert_eq!(
        References::new(&snapshot, &|_| false).name(el).as_deref(),
        Some("가 나 다")
    );
}

#[test]
fn reference_expansion_limits_do_not_return_partial_names() {
    let mut doc = HostDocument::new().unwrap();
    let root = node(&mut doc, None, "div");
    let title = node(&mut doc, Some(root), "span");
    let button = node(&mut doc, Some(root), "button");
    node(&mut doc, Some(title), "#abcd");
    commit(
        &mut doc,
        [
            set(title, "id", "id"),
            set(button, "aria-labelledby", "id id"),
        ],
    );
    let snap = doc.snapshot();
    let HostNodeKind::Element(el) = snap.node(button).unwrap().kind() else {
        unreachable!()
    };
    let names = References::new(&snap, &|_| true);
    names.remaining.set(12);
    assert_eq!(names.name(el).as_deref(), Some("abcd abcd"));
    assert_eq!(names.name(el), None);
    names.remaining.set(11);
    assert_eq!(names.name(el), None);

    commit(&mut doc, [set(title, "aria-label", "    ")]);
    let updated = doc.snapshot();
    let names = References::new(&updated, &|_| true);
    names.remaining.set(19);
    let HostNodeKind::Element(el) = updated.node(button).unwrap().kind() else {
        unreachable!()
    };
    assert_eq!(names.name(el), None);
    names.remaining.set(20);
    assert_eq!(names.name(el).as_deref(), Some("abcd abcd"));
}
