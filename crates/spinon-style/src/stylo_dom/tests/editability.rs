use super::*;

#[test]
fn editable_states_distinguish_mutability_value_presence_and_namespaces() {
    let mut f = Fixture::new();
    let mut batch = DocumentChangeBatch::new(f.owner, f.document.document_revision());
    let mut add = |parent, name: &str, ns: &str, fields: &[(&str, &str)]| {
        let node = f.document.reserve_node_handle().unwrap();
        batch.push(DocumentOperation::CreateElement {
            node,
            namespace: ns.to_owned(),
            local_name: name.to_owned(),
        });
        batch.push(DocumentOperation::InsertBefore {
            parent: HostParent::Node(parent),
            node,
            before: None,
        });
        for &(name, value) in fields {
            set_attribute(&mut batch, node, None, name, value);
        }
        node
    };
    let root = f.root;
    let fieldset = add(root, "fieldset", HTML_NS, &[("disabled", "")]);
    let first = add(fieldset, "legend", HTML_NS, &[]);
    let second = add(fieldset, "legend", HTML_NS, &[]);
    let editable = add(first, "input", HTML_NS, &[("placeholder", "")]);
    let disabled = add(second, "input", HTML_NS, &[("placeholder", "Tip")]);
    let locked = add(
        root,
        "input",
        HTML_NS,
        &[("readonly", "false"), ("placeholder", "Tip")],
    );
    let space = add(
        root,
        "input",
        HTML_NS,
        &[("value", " "), ("placeholder", "Tip")],
    );
    let empty = add(
        root,
        "input",
        HTML_NS,
        &[("TYPE", "TEXT"), ("PLACEHOLDER", "")],
    );
    let unknown = add(
        root,
        "input",
        HTML_NS,
        &[("type", "other"), ("placeholder", "Tip")],
    );
    let date = add(
        root,
        "input",
        HTML_NS,
        &[("type", "date"), ("placeholder", "Tip")],
    );
    let button = add(
        root,
        "input",
        HTML_NS,
        &[("type", "button"), ("placeholder", "Tip")],
    );
    let foreign = add(root, "input", FOREIGN_NS, &[("placeholder", "Tip")]);
    let namespaced = add(root, "input", HTML_NS, &[]);
    let textarea = add(root, "textarea", HTML_NS, &[("placeholder", "Tip")]);
    let area = add(
        root,
        "div",
        HTML_NS,
        &[("contenteditable", "plaintext-only")],
    );
    let child = add(area, "p", HTML_NS, &[("contenteditable", "invalid")]);
    let end = add(child, "span", HTML_NS, &[("contenteditable", "FALSE")]);
    let blocked = add(child, "input", HTML_NS, &[("readonly", "")]);
    for name in ["readonly", "disabled", "placeholder"] {
        set_attribute(&mut batch, namespaced, Some(FOREIGN_NS), name, "x");
    }
    f.document.commit(batch).unwrap();
    let view = f.view();
    for (node, write, hint) in [
        (editable, true, true),
        (disabled, false, true),
        (locked, false, true),
        (space, true, false),
        (empty, true, true),
        (unknown, true, true),
        (date, true, false),
        (button, false, false),
        (foreign, false, false),
        (namespaced, true, false),
        (textarea, true, true),
        (area, true, false),
        (child, true, false),
        (end, false, false),
        (blocked, false, false),
        (f.button, false, false),
        (f.input, false, false),
    ] {
        let element = view.element(node).unwrap();
        assert_eq!(matches(element, ":read-write"), write, "{node:?}");
        assert_eq!(matches(element, ":read-only"), !write, "{node:?}");
        assert_eq!(matches(element, ":placeholder-shown"), hint, "{node:?}");
    }
    let mut update = DocumentChangeBatch::new(f.owner, f.document.document_revision());
    let text = f.document.reserve_node_handle().unwrap();
    update.push(DocumentOperation::CreateText {
        node: text,
        data: "a".into(),
    });
    update.push(DocumentOperation::InsertBefore {
        parent: HostParent::Node(textarea),
        node: text,
        before: None,
    });
    set_attribute(&mut update, empty, None, "TYPE", "hidden");
    f.document.commit(update).unwrap();
    let current = f.view();
    assert!(!matches(
        current.element(textarea).unwrap(),
        ":placeholder-shown"
    ));
    assert!(matches(
        view.element(textarea).unwrap(),
        ":placeholder-shown"
    ));
    assert!(matches(
        current.element(empty).unwrap(),
        ":read-only:not(:placeholder-shown)"
    ));
}
