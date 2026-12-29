use super::{DocumentBatchOperation as Operation, HostDocumentBridge, SpinonDocumentReceipt};
use spinon_core::{
    AttributeName, DocumentChangeBatch, DocumentOperation, DomString, HostDocument, HostNodeKind,
    HostParent, OwnerId,
};

const HTML: &str = "http://www.w3.org/1999/xhtml";

fn element(id: i32, name: &str) -> Operation {
    Operation::CreateElement {
        id,
        namespace: HTML.to_owned(),
        name: name.to_owned(),
    }
}

fn text(id: i32, data: &str) -> Operation {
    Operation::CreateText {
        id,
        data: data.encode_utf16().collect(),
    }
}

fn commit(bridge: &mut HostDocumentBridge, operations: Vec<Operation>) -> SpinonDocumentReceipt {
    bridge
        .commit(&operations)
        .expect("유효한 변경 묶음이어야 합니다")
}

#[test]
fn successful_batch_matches_direct_host_document_commit() {
    let mut bridge = HostDocumentBridge::new().unwrap();
    let receipt = commit(
        &mut bridge,
        vec![
            element(1, "div"),
            text(2, "hello 🌐"),
            Operation::Append { parent: 0, node: 1 },
            Operation::Append { parent: 1, node: 2 },
            Operation::SetAttribute {
                node: 1,
                name: "class".to_owned(),
                value: "card".encode_utf16().collect(),
            },
        ],
    );

    let mut expected = HostDocument::new().unwrap();
    let owner = OwnerId::new(1).unwrap();
    let expected_element = expected.reserve_node_handle().unwrap();
    let expected_text = expected.reserve_node_handle().unwrap();
    let mut expected_batch = DocumentChangeBatch::new(owner, expected.document_revision());
    expected_batch
        .push(DocumentOperation::CreateElement {
            node: expected_element,
            namespace: HTML.to_owned(),
            local_name: "div".to_owned(),
        })
        .push(DocumentOperation::CreateText {
            node: expected_text,
            data: DomString::from("hello 🌐"),
        })
        .push(DocumentOperation::InsertBefore {
            parent: HostParent::Root,
            node: expected_element,
            before: None,
        })
        .push(DocumentOperation::InsertBefore {
            parent: HostParent::Node(expected_element),
            node: expected_text,
            before: None,
        })
        .push(DocumentOperation::SetAttribute {
            node: expected_element,
            name: AttributeName::new(None, "class").unwrap(),
            value: DomString::from("card"),
        });
    let expected_receipt = expected.commit(expected_batch).unwrap();

    let snapshot = bridge.snapshot();
    let actual_element = bridge.handle(1).unwrap();
    let actual_text = bridge.handle(2).unwrap();
    let actual_element_node = snapshot.node(actual_element).unwrap();
    let HostNodeKind::Element(actual_data) = actual_element_node.kind() else {
        panic!("루트 노드는 요소여야 합니다");
    };
    assert_eq!(actual_data.namespace(), HTML);
    assert_eq!(actual_data.local_name(), "div");
    assert_eq!(
        actual_data
            .attribute(&AttributeName::new(None, "class").unwrap())
            .unwrap()
            .to_string_lossy(),
        "card"
    );
    assert_eq!(
        snapshot
            .children(actual_element)
            .unwrap()
            .collect::<Vec<_>>(),
        vec![actual_text]
    );
    assert_eq!(
        snapshot
            .text_content(actual_element)
            .unwrap()
            .to_string_lossy(),
        "hello 🌐"
    );
    assert!(snapshot.is_connected(actual_element));
    assert_eq!(receipt.changed, 1);
    assert_eq!(
        receipt.document_revision,
        expected_receipt.document_revision().get()
    );
    assert_eq!(
        receipt.render_tree_revision,
        expected_receipt.render_tree_revision().get()
    );
    assert_eq!(receipt.node_count, snapshot.node_count() as u64);
}

#[test]
fn rejected_last_operation_rolls_back_nodes_handles_and_revisions() {
    let mut bridge = HostDocumentBridge::new().unwrap();
    let before = bridge.snapshot();
    let error = bridge
        .commit(&[
            element(1, "div"),
            text(2, "not visible"),
            Operation::Append { parent: 0, node: 1 },
            Operation::Append { parent: 1, node: 2 },
            Operation::SetAttribute {
                node: 99,
                name: "class".to_owned(),
                value: "invalid".encode_utf16().collect(),
            },
        ])
        .unwrap_err();

    assert!(error.contains("알 수 없는 노드 연결 키"));
    assert_eq!(bridge.snapshot(), before);
    assert_eq!(bridge.handle(1), None);
    assert_eq!(bridge.handle(2), None);

    assert_eq!(bridge.next_external_id().unwrap(), 3);
    let receipt = commit(&mut bridge, vec![element(3, "section")]);
    assert_eq!(receipt.document_revision, 1);
    assert_eq!(bridge.snapshot().node_count(), 1);
}

#[test]
fn invalid_external_ids_and_forward_references_leave_every_document_unchanged() {
    let invalid_batches = [
        vec![element(0, "div")],
        vec![element(-1, "div")],
        vec![element(1, "div"), element(1, "span")],
        vec![Operation::Append { parent: 0, node: 1 }, element(1, "div")],
        vec![
            element(1, "div"),
            Operation::Append {
                parent: -1,
                node: 1,
            },
        ],
    ];

    for operations in invalid_batches {
        let mut bridge = HostDocumentBridge::new().unwrap();
        let before = bridge.snapshot();

        assert!(bridge.commit(&operations).is_err());
        assert_eq!(bridge.snapshot(), before);
        assert_eq!(bridge.document_revision(), 0);
        assert_eq!(bridge.node_count(), 0);
    }
}

#[test]
fn independent_bridges_keep_identical_external_ids_isolated() {
    let mut first = HostDocumentBridge::new().unwrap();
    let mut second = HostDocumentBridge::new().unwrap();
    commit(&mut first, vec![element(1, "section")]);
    commit(&mut second, vec![element(1, "aside")]);

    let first_handle = first.handle(1).unwrap();
    let second_handle = second.handle(1).unwrap();
    let first_snapshot = first.snapshot();
    let second_snapshot = second.snapshot();
    let HostNodeKind::Element(first_element) = first_snapshot.node(first_handle).unwrap().kind()
    else {
        panic!("첫 문서는 요소 노드여야 합니다");
    };
    let HostNodeKind::Element(second_element) = second_snapshot.node(second_handle).unwrap().kind()
    else {
        panic!("두 번째 문서는 요소 노드여야 합니다");
    };

    assert_eq!(first_element.local_name(), "section");
    assert_eq!(second_element.local_name(), "aside");
    commit(
        &mut first,
        vec![Operation::SetAttribute {
            node: 1,
            name: "id".to_owned(),
            value: "first".encode_utf16().collect(),
        }],
    );
    assert_eq!(first.document_revision(), 2);
    assert_eq!(second.document_revision(), 1);
    let second_snapshot = second.snapshot();
    let HostNodeKind::Element(second_element) = second_snapshot.node(second_handle).unwrap().kind()
    else {
        panic!("두 번째 문서는 요소 노드여야 합니다");
    };
    assert!(
        second_element
            .attribute(&AttributeName::new(None, "id").unwrap())
            .is_none()
    );
}

#[test]
fn per_field_string_limits_fail_before_node_reservation() {
    let mut bridge = HostDocumentBridge::new().unwrap();
    let before = bridge.snapshot();
    let long_name = "x".repeat(1025);
    assert!(bridge.commit(&[element(1, &long_name)]).is_err());
    assert_eq!(bridge.snapshot(), before);
    assert_eq!(bridge.handle(1), None);

    let long_value = Operation::CreateText {
        id: 2,
        data: vec![b'x' as u16; 1_048_577],
    };
    assert!(bridge.commit(&[long_value]).is_err());
    assert_eq!(bridge.snapshot(), before);
    assert_eq!(bridge.handle(2), None);
}

#[test]
fn detached_nodes_keep_their_identity_and_can_be_reinserted() {
    let mut bridge = HostDocumentBridge::new().unwrap();
    commit(
        &mut bridge,
        vec![
            element(1, "div"),
            element(2, "span"),
            Operation::Append { parent: 0, node: 1 },
            Operation::Append { parent: 1, node: 2 },
        ],
    );
    let child = bridge.handle(2).unwrap();

    let removed = commit(&mut bridge, vec![Operation::Remove { parent: 1, node: 2 }]);
    assert_eq!(removed.document_revision, 2);
    assert_eq!(removed.render_tree_revision, 2);
    assert_eq!(bridge.handle(2), Some(child));
    assert!(!bridge.snapshot().is_connected(child));

    commit(&mut bridge, vec![Operation::Append { parent: 0, node: 2 }]);
    assert!(bridge.snapshot().is_connected(child));
    assert_eq!(
        bridge.snapshot().root_children().collect::<Vec<_>>(),
        vec![bridge.handle(1).unwrap(), child]
    );

    let before = bridge.snapshot();
    let error = bridge.commit(&[element(2, "p")]).unwrap_err();
    assert!(error.contains("재사용"));
    assert_eq!(bridge.snapshot(), before);
}

#[test]
fn insert_move_remove_and_attribute_operations_keep_final_tree_order() {
    let mut bridge = HostDocumentBridge::new().unwrap();
    commit(
        &mut bridge,
        vec![
            element(1, "div"),
            element(2, "span"),
            element(3, "button"),
            Operation::Append { parent: 0, node: 1 },
            Operation::Append { parent: 1, node: 2 },
            Operation::Append { parent: 1, node: 3 },
            Operation::SetAttribute {
                node: 1,
                name: "class".to_owned(),
                value: "card".encode_utf16().collect(),
            },
        ],
    );
    let parent = bridge.handle(1).unwrap();
    let first = bridge.handle(2).unwrap();
    let second = bridge.handle(3).unwrap();

    commit(
        &mut bridge,
        vec![Operation::InsertBefore {
            parent: 1,
            node: 3,
            before: 2,
        }],
    );
    assert_eq!(
        bridge
            .snapshot()
            .children(parent)
            .unwrap()
            .collect::<Vec<_>>(),
        vec![second, first]
    );

    commit(&mut bridge, vec![Operation::Append { parent: 1, node: 3 }]);
    assert_eq!(
        bridge
            .snapshot()
            .children(parent)
            .unwrap()
            .collect::<Vec<_>>(),
        vec![first, second]
    );

    commit(
        &mut bridge,
        vec![
            Operation::InsertBefore {
                parent: 1,
                node: 2,
                before: 0,
            },
            Operation::RemoveAttribute {
                node: 1,
                name: "class".to_owned(),
            },
        ],
    );
    let snapshot = bridge.snapshot();
    assert_eq!(
        snapshot.children(parent).unwrap().collect::<Vec<_>>(),
        vec![second, first]
    );
    let HostNodeKind::Element(element) = snapshot.node(parent).unwrap().kind() else {
        panic!("부모는 요소여야 합니다");
    };
    assert!(
        element
            .attribute(&AttributeName::new(None, "class").unwrap())
            .is_none()
    );

    let before_invalid_remove = bridge.snapshot();
    let error = bridge
        .commit(&[Operation::Remove { parent: 0, node: 3 }])
        .unwrap_err();
    assert!(error.contains("부모"));
    assert_eq!(bridge.snapshot(), before_invalid_remove);

    commit(
        &mut bridge,
        vec![
            Operation::Remove { parent: 1, node: 3 },
            Operation::Append { parent: 0, node: 3 },
        ],
    );
    let snapshot = bridge.snapshot();
    assert_eq!(
        snapshot.root_children().collect::<Vec<_>>(),
        vec![parent, second]
    );
    assert_eq!(bridge.handle(3), Some(second));
}

#[test]
fn utf16_text_values_preserve_unpaired_surrogates() {
    let mut bridge = HostDocumentBridge::new().unwrap();
    let data = vec![0xD800, b'x' as u16, 0xDC00];
    commit(
        &mut bridge,
        vec![
            element(1, "span"),
            Operation::CreateText {
                id: 2,
                data: data.clone(),
            },
            Operation::Append { parent: 0, node: 1 },
            Operation::Append { parent: 1, node: 2 },
        ],
    );
    let text = bridge.handle(2).unwrap();
    let snapshot = bridge.snapshot();
    let HostNodeKind::Text(actual) = snapshot.node(text).unwrap().kind() else {
        panic!("텍스트 노드여야 합니다");
    };
    assert_eq!(actual.code_units(), data);

    let receipt = commit(
        &mut bridge,
        vec![Operation::SetText {
            node: 2,
            data: vec![0xDFFF],
        }],
    );
    assert_eq!(receipt.document_revision, 2);
    let snapshot = bridge.snapshot();
    let HostNodeKind::Text(actual) = snapshot.node(text).unwrap().kind() else {
        panic!("텍스트 노드여야 합니다");
    };
    assert_eq!(actual.code_units(), [0xDFFF]);
}

#[test]
fn no_op_and_empty_batches_do_not_advance_revisions() {
    let mut bridge = HostDocumentBridge::new().unwrap();
    let initial = bridge.commit(&[]).unwrap();
    assert_eq!(initial.document_revision, 0);
    assert_eq!(initial.render_tree_revision, 0);
    assert_eq!(initial.changed, 0);

    commit(
        &mut bridge,
        vec![element(1, "div"), Operation::Append { parent: 0, node: 1 }],
    );
    let receipt = commit(
        &mut bridge,
        vec![Operation::SetAttribute {
            node: 1,
            name: "class".to_owned(),
            value: "same".encode_utf16().collect(),
        }],
    );
    let unchanged = commit(
        &mut bridge,
        vec![Operation::SetAttribute {
            node: 1,
            name: "class".to_owned(),
            value: "same".encode_utf16().collect(),
        }],
    );
    assert_eq!(receipt.document_revision, 2);
    assert_eq!(unchanged.document_revision, 2);
    assert_eq!(unchanged.render_tree_revision, 2);
    assert_eq!(unchanged.changed, 0);
}

#[test]
fn failed_core_commit_cancels_every_new_reservation() {
    let mut bridge = HostDocumentBridge::new().unwrap();
    let error = bridge
        .commit(&[
            element(1, "div"),
            Operation::SetText {
                node: 1,
                data: "wrong kind".encode_utf16().collect(),
            },
        ])
        .unwrap_err();
    assert!(error.contains("종류의 노드"));
    assert_eq!(bridge.snapshot().node_count(), 0);
    assert_eq!(bridge.handle(1), None);
}

#[test]
fn dom_and_renderer_read_one_snapshot_but_cannot_mutate_each_others_nodes() {
    let mut bridge = HostDocumentBridge::new().unwrap();
    let renderer = bridge.renderer;
    let dom = bridge.owner;
    let receipt = bridge
        .commit_for(
            renderer,
            &[
                element(1, "button"),
                text(2, "0"),
                Operation::Append { parent: 1, node: 2 },
                Operation::Append { parent: 0, node: 1 },
            ],
        )
        .unwrap();
    assert_eq!(
        (receipt.document_revision, receipt.render_tree_revision),
        (1, 1)
    );
    commit(
        &mut bridge,
        vec![
            element(3, "section"),
            text(4, "other"),
            Operation::Append { parent: 3, node: 4 },
        ],
    );
    let snapshot = bridge.snapshot();
    for (id, owner) in [(1, renderer), (2, renderer), (3, dom), (4, dom)] {
        assert_eq!(
            snapshot.node(bridge.handle(id).unwrap()).unwrap().owner(),
            owner
        );
    }
    for (writer, root, leaf, other) in [(dom, 1, 2, 3), (renderer, 3, 4, 1)] {
        for op in [
            Operation::SetText {
                node: leaf,
                data: vec![65],
            },
            Operation::SetAttribute {
                node: root,
                name: "id".into(),
                value: vec![65],
            },
            Operation::Remove {
                parent: root,
                node: leaf,
            },
            Operation::Append {
                parent: other,
                node: leaf,
            },
            Operation::Append {
                parent: root,
                node: other + 1,
            },
        ] {
            let result = bridge.commit_for(
                writer,
                &[
                    Operation::SetAttribute {
                        node: other,
                        name: "id".into(),
                        value: vec![66],
                    },
                    op,
                ],
            );
            assert!(result.is_err());
            assert_eq!(bridge.snapshot(), snapshot);
        }
    }
    assert!(
        bridge
            .commit(&[Operation::Remove { parent: 0, node: 1 }])
            .is_err()
    );
    assert_eq!(bridge.snapshot(), snapshot);
    let updated = bridge
        .commit_for(
            renderer,
            &[Operation::SetText {
                node: 2,
                data: vec![49],
            }],
        )
        .unwrap();
    assert_eq!(updated.render_tree_revision, 2);
    assert_eq!(
        bridge
            .snapshot()
            .text_content(bridge.handle(1).unwrap())
            .unwrap()
            .to_string_lossy(),
        "1"
    );
}

#[test]
fn failed_renderer_commit_never_publishes_a_partial_root_or_reuses_ids() {
    let mut bridge = HostDocumentBridge::new().unwrap();
    let owner = bridge.renderer;
    let snapshot = bridge.snapshot();
    let invalid = [
        element(1, "button"),
        text(2, "0"),
        Operation::Append { parent: 1, node: 2 },
        Operation::Append { parent: 0, node: 1 },
        Operation::Append { parent: 1, node: 1 },
    ];
    assert!(bridge.commit_for(owner, &invalid).is_err());
    assert_eq!(bridge.snapshot(), snapshot);
    assert!(bridge.commit(&[element(1, "div")]).is_err());
    assert!(bridge.commit_for(owner, &[text(2, "1")]).is_err());
    assert_eq!(bridge.next_external_id().unwrap(), 3);
}

fn render_key(bridge: &HostDocumentBridge) -> spinon_render::RuntimeRenderKey {
    let doc = bridge.snapshot();
    spinon_render::RuntimeRenderKey::new(
        doc.generation(),
        doc.document_revision(),
        doc.render_tree_revision(),
        spinon_core::StyleRevision::INITIAL,
        spinon_core::EnvironmentRevision::INITIAL,
    )
}

#[test]
fn presented_child_resolves_live_renderer_button_and_uses_external_key() {
    let parsed = crate::root_html::ParsedRootHtml::parse(
        "<!doctype html><html><body><main></main></body></html>",
    )
    .unwrap();
    let mut bridge = HostDocumentBridge::new_with_parsed_root_html(parsed, true).unwrap();
    let main = bridge.handles.iter().find_map(|(&id, &handle)| {
        matches!(bridge.snapshot().node(handle).unwrap().kind(), HostNodeKind::Element(e) if e.local_name()=="main").then_some(id)
    }).unwrap();
    let skipped = bridge.next_external_id().unwrap();
    let button = bridge.next_external_id().unwrap();
    let child = bridge.next_external_id().unwrap();
    bridge
        .commit_renderer(&[
            element(button, "button"),
            element(child, "span"),
            Operation::Append {
                parent: button,
                node: child,
            },
            Operation::Append {
                parent: main,
                node: button,
            },
        ])
        .unwrap();
    let key = render_key(&bridge);
    let span = bridge.handle(child).unwrap().id();
    assert_ne!(bridge.handle(button).unwrap().id().get(), button as u64);
    assert_eq!(bridge.presented_target(key, span), Ok(Some(button)));
    assert_eq!(
        bridge.presented_target(key, bridge.handle(main).unwrap().id()),
        Ok(None)
    );
    assert!(
        bridge
            .commit(&[
                element(skipped, "p"),
                Operation::Append {
                    parent: main,
                    node: skipped
                }
            ])
            .is_err()
    );
    bridge
        .commit_renderer(&[Operation::SetAttribute {
            node: button,
            name: "disabled".into(),
            value: vec![],
        }])
        .unwrap();
    assert!(bridge.presented_target(key, span).is_err());
    assert_eq!(bridge.presented_target(render_key(&bridge), span), Ok(None));
    bridge
        .commit_renderer(&[Operation::Remove {
            parent: main,
            node: button,
        }])
        .unwrap();
    assert!(bridge.presented_target(render_key(&bridge), span).is_err());
}

#[test]
fn ordinary_dom_nodes_never_dispatch_as_renderer_targets() {
    let bridge = HostDocumentBridge::new_with_root_html(
        "<!doctype html><html><body><button>OK</button></body></html>",
    )
    .unwrap();
    for handle in bridge.handles.values() {
        assert!(
            bridge
                .presented_target(render_key(&bridge), handle.id())
                .is_err()
        );
    }
}

#[test]
fn text_edits_require_the_same_live_enabled_renderer_field() {
    let mut b = HostDocumentBridge::new().unwrap();
    let input = b.next_external_id().unwrap();
    let button = b.next_external_id().unwrap();
    b.commit_renderer(&[
        element(button, "button"),
        element(input, "input"),
        Operation::Append {
            parent: 0,
            node: button,
        },
        Operation::Append {
            parent: button,
            node: input,
        },
    ])
    .unwrap();
    let field = b.handle(input).unwrap().id();
    let key = render_key(&b);
    assert_eq!(b.presented_text_target(key, field), Some(input));
    assert_eq!(
        b.presented_text_target(key, b.handle(button).unwrap().id()),
        None
    );
    b.commit_renderer(&[Operation::SetAttribute {
        node: input,
        name: "readonly".into(),
        value: "false".encode_utf16().collect(),
    }])
    .unwrap();
    let locked = render_key(&b);
    assert_eq!(b.presented_text_target(key, field), None);
    assert_eq!(b.presented_text_target(locked, field), None);
    b.commit_renderer(&[Operation::RemoveAttribute {
        node: input,
        name: "readonly".into(),
    }])
    .unwrap();
    assert_eq!(b.presented_text_target(locked, field), None);
    assert_eq!(b.presented_text_target(render_key(&b), field), Some(input));
    b.commit_renderer(&[Operation::SetAttribute {
        node: input,
        name: "disabled".into(),
        value: vec![],
    }])
    .unwrap();
    assert_eq!(b.presented_text_target(render_key(&b), field), None);
    b.commit_renderer(&[Operation::RemoveAttribute {
        node: input,
        name: "disabled".into(),
    }])
    .unwrap();
    assert_eq!(b.presented_text_target(key, field), None);
    assert_eq!(b.presented_text_target(render_key(&b), field), Some(input));
    b.commit_renderer(&[Operation::SetAttribute {
        node: input,
        name: "type".into(),
        value: "password".encode_utf16().collect(),
    }])
    .unwrap();
    assert_eq!(b.presented_text_target(render_key(&b), field), None);
    b.commit_renderer(&[
        Operation::RemoveAttribute {
            node: input,
            name: "type".into(),
        },
        Operation::Remove {
            parent: button,
            node: input,
        },
    ])
    .unwrap();
    assert_eq!(b.presented_text_target(render_key(&b), field), None);
}

#[cfg(feature = "cli-document-style")]
#[test]
fn application_style_updates_only_the_renderers_single_style_content() {
    use crate::root_html::ParsedRootHtml;
    fn shell(styles: &str, renderer: bool) -> HostDocumentBridge {
        let text = format!(
            "<!doctype html><html><head>{styles}</head><body><main id='app'>유지</main></body></html>"
        );
        HostDocumentBridge::new_with_parsed_root_html(
            ParsedRootHtml::parse(&text).unwrap(),
            renderer,
        )
        .unwrap()
    }
    for styles in ["<style></style>", "<style>body {margin:0}</style>"] {
        let mut doc = shell(styles, true);
        let count = doc.node_count();
        let mut after = None;
        for css in ["p {color:red}\r\n", "", "body {margin:3px}"] {
            doc.replace_app_style(css).unwrap();
            assert!(doc.node_count() <= count + 1);
            assert_eq!(*after.get_or_insert(doc.node_count()), doc.node_count());
            let snapshot = doc.snapshot();
            let text = snapshot
                .text_content(snapshot.root_children().next().unwrap())
                .unwrap();
            assert_eq!(
                text.to_string_lossy(),
                format!("{}유지", css.replace("\r\n", "\n"))
            );
        }
        for invalid in ["</StYle>", "p\0", &"a".repeat(1_048_577)] {
            let revision = doc.document_revision();
            assert!(doc.replace_app_style(invalid).is_err());
            assert_eq!(doc.document_revision(), revision);
        }
    }
    for mut doc in [
        shell("", true),
        shell("<style>a</style><style>b</style>", true),
        shell("<style>p{}</style>", false),
    ] {
        let revision = doc.document_revision();
        assert!(doc.replace_app_style("p {}").is_err());
        assert_eq!(doc.document_revision(), revision);
    }
}
