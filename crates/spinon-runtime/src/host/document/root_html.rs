use super::{DocumentBatchOperation, HostDocumentBridge, MAX_BATCH_OPERATIONS};
use crate::root_html::{ParsedNodeKind, ParsedRootHtml};

impl HostDocumentBridge {
    #[cfg(feature = "cli-document-style")]
    pub(crate) fn replace_app_style(&mut self, css: &str) -> Result<(), String> {
        use spinon_core::HostNodeKind;
        if css.len() > 1_048_576
            || css.contains('\0')
            || css.to_ascii_lowercase().contains("</style")
        {
            return Err("앱 스타일의 크기나 내용이 잘못됐습니다".into());
        }
        let doc = self.snapshot();
        let mut level: Vec<_> = doc.root_children().collect();
        let mut style = None;
        for name in ["html", "head", "style"] {
            let mut found = level.iter().copied().filter(|h| {
                matches!(doc.node(*h).map(|n|n.kind()),Some(HostNodeKind::Element(e)) if e.local_name()==name)
            });
            let Some(node) = found.next().filter(|_| found.next().is_none()) else {
                return Err("앱 문서에 단일 스타일 요소가 필요합니다".into());
            };
            style = self.external_id(node);
            level = doc.children(node).into_iter().flatten().collect();
        }
        let data = css
            .replace("\r\n", "\n")
            .replace('\r', "\n")
            .encode_utf16()
            .collect();
        match level.as_slice() {
            [] => {
                let parent = style.ok_or("스타일 요소의 외부 키가 없습니다")?;
                let id = self.next_external_id()?;
                self.commit_renderer(&[
                    DocumentBatchOperation::CreateText { id, data },
                    DocumentBatchOperation::Append { parent, node: id },
                ])?;
            }
            [text]
                if matches!(
                    doc.node(*text).map(|n| n.kind()),
                    Some(HostNodeKind::Text(_))
                ) =>
            {
                let node = self
                    .external_id(*text)
                    .ok_or("스타일 문자열의 외부 키가 없습니다")?;
                self.commit_renderer(&[DocumentBatchOperation::SetText { node, data }])?;
            }
            _ => return Err("스타일 요소에 예상하지 못한 자식이 있습니다".into()),
        }
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn new_with_root_html(source: &str) -> Result<Self, String> {
        Self::new_with_parsed_root_html(ParsedRootHtml::parse(source)?, false)
    }

    pub(crate) fn new_with_parsed_root_html(
        parsed: ParsedRootHtml,
        renderer_owned: bool,
    ) -> Result<Self, String> {
        let mut bridge = Self::new()?;
        let owner = if renderer_owned {
            bridge.renderer
        } else {
            bridge.owner
        };
        let mut operations = Vec::with_capacity(MAX_BATCH_OPERATIONS);
        let mut pending = parsed
            .root_children()
            .iter()
            .rev()
            .map(|node| (*node, 0_i32))
            .collect::<Vec<_>>();

        while let Some((node_index, parent_id)) = pending.pop() {
            let node = parsed
                .nodes
                .get(node_index)
                .ok_or_else(|| "HTML tree에서 node를 찾지 못했습니다".to_owned())?;
            match &node.kind {
                ParsedNodeKind::Element {
                    namespace,
                    local_name,
                    attributes,
                } => {
                    let id = bridge.next_external_id()?;
                    push_operation(
                        owner,
                        &mut bridge,
                        &mut operations,
                        DocumentBatchOperation::CreateElement {
                            id,
                            namespace: namespace.clone(),
                            name: local_name.clone(),
                        },
                    )?;
                    for (name, value) in attributes {
                        push_operation(
                            owner,
                            &mut bridge,
                            &mut operations,
                            DocumentBatchOperation::SetAttribute {
                                node: id,
                                name: name.clone(),
                                value: value.encode_utf16().collect(),
                            },
                        )?;
                    }
                    push_operation(
                        owner,
                        &mut bridge,
                        &mut operations,
                        DocumentBatchOperation::Append {
                            parent: parent_id,
                            node: id,
                        },
                    )?;
                    pending.extend(node.children.iter().rev().map(|child| (*child, id)));
                }
                ParsedNodeKind::Text(text) => {
                    let id = bridge.next_external_id()?;
                    push_operation(
                        owner,
                        &mut bridge,
                        &mut operations,
                        DocumentBatchOperation::CreateText {
                            id,
                            data: text.encode_utf16().collect(),
                        },
                    )?;
                    push_operation(
                        owner,
                        &mut bridge,
                        &mut operations,
                        DocumentBatchOperation::Append {
                            parent: parent_id,
                            node: id,
                        },
                    )?;
                }
                ParsedNodeKind::Document | ParsedNodeKind::Ignored => {
                    pending.extend(node.children.iter().rev().map(|child| (*child, parent_id)));
                }
            }
        }
        flush(owner, &mut bridge, &mut operations)?;
        Ok(bridge)
    }
}

fn push_operation(
    owner: spinon_core::OwnerId,
    bridge: &mut HostDocumentBridge,
    operations: &mut Vec<DocumentBatchOperation>,
    operation: DocumentBatchOperation,
) -> Result<(), String> {
    operations.push(operation);
    if operations.len() == MAX_BATCH_OPERATIONS {
        flush(owner, bridge, operations)?;
    }
    Ok(())
}

fn flush(
    owner: spinon_core::OwnerId,
    bridge: &mut HostDocumentBridge,
    operations: &mut Vec<DocumentBatchOperation>,
) -> Result<(), String> {
    if !operations.is_empty() {
        // 아직 호출자에게 건네지 않은 새 문서다. 어느 묶음에서든 실패하면 생성자와
        // 문서를 함께 버리므로 이전 묶음까지의 색인을 복제하지 않고 이어 쓸 수 있다.
        bridge.validate_batch(operations)?;
        let mut stage = super::DocumentStage {
            handles: std::mem::take(&mut bridge.handles),
            external_ids: std::mem::take(&mut bridge.external_ids),
            string_usage: std::mem::take(&mut bridge.string_usage),
            string_units: bridge.string_units,
            reserved: Vec::with_capacity(operations.len()),
        };
        bridge.build_and_commit(owner, operations, &mut stage, &[], None)?;
        bridge.publish_stage(stage);
        operations.clear();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::HostDocumentBridge;
    use spinon_core::{AttributeName, HostNodeKind, HostParent};

    fn element_name(bridge: &HostDocumentBridge, handle: spinon_core::HostNodeHandle) -> String {
        match bridge.document.node(handle).unwrap().kind() {
            HostNodeKind::Element(element) => element.local_name().to_owned(),
            HostNodeKind::Text(_) => panic!("expected element"),
        }
    }

    fn child_named(
        bridge: &HostDocumentBridge,
        parent: spinon_core::HostNodeHandle,
        name: &str,
    ) -> spinon_core::HostNodeHandle {
        bridge
            .document
            .children(parent)
            .unwrap()
            .find(|child| element_name(bridge, *child) == name)
            .unwrap_or_else(|| panic!("missing {name} child"))
    }

    #[test]
    fn imports_complete_html_document_tree_and_head_metadata_without_render_projection() {
        let bridge = HostDocumentBridge::new_with_root_html(
            "<!doctype html><html lang='ko'><head><meta name='color-scheme' content='dark'></head><body><main id='app'>화면</main></body></html>",
        )
        .unwrap();
        let html = bridge.document.root_children().next().unwrap();
        let head = child_named(&bridge, html, "head");
        let body = child_named(&bridge, html, "body");
        let main = child_named(&bridge, body, "main");
        let lang = AttributeName::new(None, "lang").unwrap();
        let id = AttributeName::new(None, "id").unwrap();

        assert_eq!(element_name(&bridge, html), "html");
        let HostNodeKind::Element(html_element) = bridge.document.node(html).unwrap().kind() else {
            panic!("documentElement is not an element");
        };
        assert_eq!(html_element.namespace(), "http://www.w3.org/1999/xhtml");
        assert_eq!(
            html_element.attribute(&lang).unwrap().to_string_lossy(),
            "ko"
        );
        assert_eq!(bridge.document.parent(head), Some(HostParent::Node(html)));
        assert_eq!(bridge.document.parent(body), Some(HostParent::Node(html)));
        let HostNodeKind::Element(main_element) = bridge.document.node(main).unwrap().kind() else {
            panic!("main is not an element");
        };
        assert_eq!(
            main_element.attribute(&id).unwrap().to_string_lossy(),
            "app"
        );
        assert_eq!(
            bridge
                .document
                .text_content(main)
                .unwrap()
                .to_string_lossy(),
            "화면"
        );
    }

    #[test]
    fn initial_batches_preserve_ids_owners_and_utf16_usage() {
        let body = "<p id='가'>😀</p>".repeat(300);
        let html = format!("<!doctype html><html><head></head><body>{body}</body></html>");
        for renderer_owned in [true, false] {
            let parsed = super::ParsedRootHtml::parse(&html).unwrap();
            let mut bridge =
                HostDocumentBridge::new_with_parsed_root_html(parsed, renderer_owned).unwrap();
            let owner = if renderer_owned {
                bridge.renderer
            } else {
                bridge.owner
            };
            let document = &bridge.document;
            // html, head, body 각 두 작업과 300쌍의 다섯 작업을 256개씩 확정한다.
            assert_eq!(document.document_revision().get(), 6);
            assert_eq!(document.render_tree_revision().get(), 6);
            assert!(bridge.reserved_external_ids.is_empty());
            let ns = "http://www.w3.org/1999/xhtml".len();
            assert_eq!(
                bridge.string_units(),
                3 * ns + 12 + 300 * (ns + 1 + 2 + 1 + 2)
            );
            let body = bridge.handle(3).unwrap();
            let children = document.children(body).unwrap().collect::<Vec<_>>();
            assert_eq!(children.len(), 300);
            for (index, node) in children.into_iter().enumerate() {
                let key = 4 + 2 * index as i32;
                assert_eq!(bridge.handle(key), Some(node));
                assert_eq!(bridge.external_id(node), Some(key));
                assert_eq!(document.node(node).unwrap().owner(), owner);
                let text = bridge.handle(key + 1).unwrap();
                assert_eq!(document.parent(text), Some(HostParent::Node(node)));
                assert_eq!(document.text_content(node).unwrap().to_string_lossy(), "😀");
                assert_eq!(bridge.external_id(text), Some(key + 1));
            }
            assert_eq!(bridge.next_external_id().unwrap(), 604);
        }
    }

    #[test]
    fn failed_late_initial_batch_cannot_escape_or_change_a_fresh_document() {
        let html = format!(
            "<!doctype html><body>{}<p {}='x'>끝</p></body>",
            "<p>가</p>".repeat(180),
            "a".repeat(1025)
        );
        let error = HostDocumentBridge::new_with_root_html(&html).unwrap_err();
        assert!(error.contains("1024"), "{error}");
        let mut next =
            HostDocumentBridge::new_with_root_html("<!doctype html><p>새 문서</p>").unwrap();
        assert_eq!(next.next_external_id().unwrap(), 6);
    }

    #[test]
    fn rejects_html_parser_profiles_that_cannot_be_mirrored() {
        assert!(
            HostDocumentBridge::new_with_root_html("<html><body>quirks</body></html>").is_err()
        );
        assert!(
            HostDocumentBridge::new_with_root_html("<html lang='ko' xml:lang='ko'></html>")
                .is_err()
        );
    }

    #[test]
    fn template_contents_do_not_become_visible_host_document_children() {
        let bridge = HostDocumentBridge::new_with_root_html(
            "<!doctype html><html><head></head><body><template><span>inert</span></template><main>visible</main></body></html>",
        )
        .unwrap();
        let html = bridge.document.root_children().next().unwrap();
        let body = child_named(&bridge, html, "body");
        let children = bridge.document.children(body).unwrap().collect::<Vec<_>>();

        assert_eq!(children.len(), 2);
        assert_eq!(element_name(&bridge, children[0]), "template");
        assert_eq!(bridge.document.children(children[0]).unwrap().count(), 0);
        assert_eq!(element_name(&bridge, children[1]), "main");
        assert_eq!(
            bridge
                .document
                .text_content(children[1])
                .unwrap()
                .to_string_lossy(),
            "visible"
        );
    }
}
