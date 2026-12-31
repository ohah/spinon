use super::*;

// Chrome에서 같은 노드의 속성을 넣고 뺄 때 기록한 세 선택자의 일치 여부다.
fn flags(element: StyloElement<'_>) -> String {
    [":required", ":optional", "[required]"]
        .map(|selector| if matches(element, selector) { '1' } else { '0' })
        .into_iter()
        .collect()
}

#[test]
fn required_and_optional_match_chrome_across_element_types_and_mutations() {
    let reference: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/internal/evidence/c20-required-2026-12-31/chrome.json"
    )))
    .unwrap();
    let rows = reference["rows"].as_object().unwrap();
    assert_eq!(rows.len(), 72);
    let mut f = Fixture::new();
    let mut batch = DocumentChangeBatch::new(f.owner, f.document.document_revision());
    let mut items = Vec::new();
    for (key, expected) in rows {
        if matches!(key.as_str(), "radioGroup" | "radioCleared") {
            continue;
        }
        let mut ns = HTML_NS;
        let node = f.document.reserve_node_handle().unwrap();
        let mut attrs = Vec::new();
        let tag = if let Some(kind) = key.strip_prefix("type=") {
            attrs.push((None, "TYPE", kind));
            "input"
        } else if key == "foreign" {
            ns = FOREIGN_NS;
            "input"
        } else if key == "namespaced" {
            attrs.push((Some(FOREIGN_NS), "required", ""));
            "input"
        } else if let Some((tag, attr)) = key.split_once(' ') {
            attrs.push((None, attr, ""));
            tag
        } else {
            key.as_str()
        };
        batch.push(DocumentOperation::CreateElement {
            node,
            namespace: ns.into(),
            local_name: tag.into(),
        });
        batch.push(DocumentOperation::InsertBefore {
            parent: HostParent::Node(f.root),
            node,
            before: None,
        });
        for (namespace, name, value) in attrs {
            set_attribute(&mut batch, node, namespace, name, value);
        }
        items.push((node, key, expected));
    }
    let mut radios = Vec::new();
    for name in ["same", "same", "Same"] {
        let node = f.document.reserve_node_handle().unwrap();
        batch.push(DocumentOperation::CreateElement {
            node,
            namespace: HTML_NS.into(),
            local_name: "input".into(),
        });
        batch.push(DocumentOperation::InsertBefore {
            parent: HostParent::Node(f.root),
            node,
            before: None,
        });
        set_attribute(&mut batch, node, None, "name", name);
        set_attribute(&mut batch, node, None, "type", "radio");
        radios.push(node);
    }
    set_attribute(&mut batch, radios[0], None, "required", "");
    f.document.commit(batch).unwrap();
    let remove = |node| DocumentOperation::RemoveAttribute {
        node,
        name: AttributeName::new(None, "required").unwrap(),
    };
    for stage in 0..4 {
        let view = f.view();
        let mut update = DocumentChangeBatch::new(f.owner, f.document.document_revision());
        for &(node, key, expected) in &items {
            assert_eq!(
                flags(view.element(node).unwrap()),
                expected[if key == "namespaced" { 0 } else { stage }],
                "{key}, {stage}"
            );
            if key == "namespaced" {
                continue;
            }
            match stage {
                0 => set_attribute(&mut update, node, None, "required", "false"),
                1 => {
                    update.push(remove(node));
                }
                2 => set_attribute(&mut update, node, None, "required", ""),
                _ => {}
            }
        }
        let expected = if stage == 0 {
            "radioGroup"
        } else {
            "radioCleared"
        };
        for (i, &node) in radios.iter().enumerate() {
            assert_eq!(flags(view.element(node).unwrap()), rows[expected][i]);
        }
        if stage == 0 {
            update.push(remove(radios[0]));
        }
        if stage < 3 {
            f.document.commit(update).unwrap();
        }
    }
}
