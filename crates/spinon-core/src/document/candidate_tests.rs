use super::*;

// 1148208f2의 전체 복사와 전체 순회 기준이다. 작업 검증은 공유하고 원상 복구나
// 번호 판정에는 변경 이력이나 새 비교 방법을 사용하지 않는다.
impl HostDocument {
    fn commit_with_copy(
        &mut self,
        batch: DocumentChangeBatch,
    ) -> Result<DocumentReceipt, DocumentError> {
        if batch.base_revision != self.document_revision {
            return Err(DocumentError::batch(DocumentErrorKind::StaleRevision {
                expected: batch.base_revision,
                actual: self.document_revision,
            }));
        }

        if batch.operations.is_empty() {
            return Ok(self.receipt(false));
        }

        let mut roots = self.root_children.clone();
        let mut nodes = self.nodes.clone();
        let mut candidate = Candidate::new(&mut roots, &mut nodes, batch.base_revision);
        let mut created = Vec::new();

        for (index, operation) in batch.operations.iter().enumerate() {
            apply_operation(
                &mut candidate,
                self.generation,
                batch.owner,
                &self.reserved_ids,
                operation,
                index,
                &mut created,
            )?;
        }

        candidate.accept();
        let adopted = batch
            .operations()
            .iter()
            .rev()
            .find_map(|op| match op {
                DocumentOperation::SetAdoptedStyleSheets(sheets) => Some(sheets),
                _ => None,
            })
            .unwrap_or(&self.adopted_sheets)
            .clone();
        let sheets_changed = self.adopted_sheets != adopted;
        let changed = sheets_changed || self.root_children != roots || self.nodes != nodes;
        if !changed {
            return Ok(self.receipt(false));
        }
        let render_changed = sheets_changed
            || !same_render_projection(&self.root_children, &self.nodes, &roots, &nodes);

        let next_document_revision = self
            .document_revision
            .0
            .checked_add(1)
            .map(DocumentRevision)
            .ok_or_else(|| DocumentError::batch(DocumentErrorKind::RevisionExhausted))?;
        let next_render_tree_revision = if render_changed {
            self.render_tree_revision
                .0
                .checked_add(1)
                .map(RenderTreeRevision)
                .ok_or_else(|| DocumentError::batch(DocumentErrorKind::RevisionExhausted))?
        } else {
            self.render_tree_revision
        };

        let previous_document_revision = self.document_revision;
        let previous_render_tree_revision = self.render_tree_revision;
        self.root_children = roots;
        self.nodes = nodes;
        self.adopted_sheets = adopted;
        self.document_revision = next_document_revision;
        self.render_tree_revision = next_render_tree_revision;
        for id in created {
            self.reserved_ids.remove(&id);
        }

        Ok(DocumentReceipt {
            previous_document_revision,
            document_revision: self.document_revision,
            previous_render_tree_revision,
            render_tree_revision: self.render_tree_revision,
            changed: true,
        })
    }
}

fn same_render_projection(
    first_roots: &[NodeId],
    first_nodes: &BTreeMap<NodeId, HostNode>,
    second_roots: &[NodeId],
    second_nodes: &BTreeMap<NodeId, HostNode>,
) -> bool {
    if first_roots != second_roots {
        return false;
    }

    let mut pending = first_roots.iter().rev().copied().collect::<Vec<_>>();
    while let Some(id) = pending.pop() {
        let Some(first) = first_nodes.get(&id) else {
            return false;
        };
        let Some(second) = second_nodes.get(&id) else {
            return false;
        };
        if first != second {
            return false;
        }
        pending.extend(first.children.iter().rev().copied());
    }
    true
}

use DocumentOperation::*;
use HostParent::{Node, Root};

fn copy(document: &HostDocument) -> HostDocument {
    HostDocument {
        generation: document.generation,
        document_revision: document.document_revision,
        render_tree_revision: document.render_tree_revision,
        root_children: document.root_children.clone(),
        adopted_sheets: document.adopted_sheets.clone(),
        nodes: document.nodes.clone(),
        reserved_ids: document.reserved_ids.clone(),
        next_node_id: document.next_node_id,
    }
}

fn check(
    document: &mut HostDocument,
    operations: impl IntoIterator<Item = DocumentOperation>,
) -> Result<DocumentReceipt, DocumentError> {
    let mut batch =
        DocumentChangeBatch::new(OwnerId::new(1).unwrap(), document.document_revision());
    for op in operations {
        batch.push(op);
    }
    let mut expected = copy(document);
    let result = expected.commit_with_copy(batch.clone());
    let actual = document.commit(batch);
    assert_eq!(actual, result);
    assert_eq!(*document, expected);
    actual
}

fn element(node: HostNodeHandle) -> DocumentOperation {
    CreateElement {
        node,
        namespace: "http://www.w3.org/1999/xhtml".into(),
        local_name: "div".into(),
    }
}

fn append(parent: HostParent, node: HostNodeHandle) -> DocumentOperation {
    InsertBefore {
        parent,
        node,
        before: None,
    }
}

#[test]
fn sheet_changes_match_full_copy_across_revision_failure() {
    let mut doc = HostDocument::new().unwrap();
    let apply = DocumentOperation::SetAdoptedStyleSheets(["p{}".to_owned()].into());
    let clear = DocumentOperation::SetAdoptedStyleSheets(Default::default());
    assert!(check(&mut doc, [apply.clone()]).unwrap().changed);
    assert!(!check(&mut doc, [clear.clone(), apply]).unwrap().changed);
    doc.render_tree_revision = RenderTreeRevision(u64::MAX);
    let before = copy(&doc);
    assert!(check(&mut doc, [clear]).is_err());
    assert_eq!(doc, before);
}

#[test]
fn moved_and_detached_subtrees_match_full_projection() {
    let mut doc = HostDocument::new().unwrap();
    let [a, b, x, y, text] = std::array::from_fn(|_| doc.reserve_node_handle().unwrap());
    let init = check(
        &mut doc,
        [
            element(a),
            element(b),
            element(x),
            element(y),
            CreateText {
                node: text,
                data: "가".into(),
            },
            append(Root, a),
            append(Node(a), x),
            append(Node(a), y),
            append(Node(x), text),
        ],
    )
    .unwrap();
    let noop = check(
        &mut doc,
        [
            append(Node(b), x),
            InsertBefore {
                parent: Node(a),
                node: x,
                before: Some(y),
            },
            append(Root, b),
            RemoveChild {
                parent: Root,
                node: b,
            },
            SetTextData {
                node: text,
                data: "나".into(),
            },
            SetTextData {
                node: text,
                data: "가".into(),
            },
        ],
    )
    .unwrap();
    assert_eq!(noop.document_revision(), init.document_revision());
    let detached = check(&mut doc, [append(Node(b), x)]).unwrap();
    assert_ne!(detached.render_tree_revision(), init.render_tree_revision());
    let invisible = check(
        &mut doc,
        [
            SetTextData {
                node: text,
                data: "나".into(),
            },
            SetElementState {
                node: x,
                state: ElementState::Focus,
                enabled: true,
            },
        ],
    )
    .unwrap();
    assert_ne!(invisible.document_revision(), detached.document_revision());
    assert_eq!(
        invisible.render_tree_revision(),
        detached.render_tree_revision()
    );
    check(&mut doc, [append(Node(a), b)]).unwrap();
    let name = AttributeName::new(None, "id").unwrap();
    let attribute = SetAttribute {
        node: x,
        name: name.clone(),
        value: "표시".into(),
    };
    for failure in [
        append(Node(x), a),
        RemoveChild {
            parent: Node(a),
            node: x,
        },
        SetElementState {
            node: text,
            state: ElementState::Focus,
            enabled: true,
        },
        InsertBefore {
            parent: Root,
            node: b,
            before: Some(text),
        },
    ] {
        let result = check(
            &mut doc,
            [
                append(Node(x), y),
                attribute.clone(),
                RemoveAttribute {
                    node: x,
                    name: name.clone(),
                },
                SetTextData {
                    node: text,
                    data: "다".into(),
                },
                failure,
            ],
        );
        assert_eq!(result.unwrap_err().operation_index(), Some(4));
    }
}

#[test]
fn rejected_creation_preserves_reservations_and_both_revision_limits() {
    let mut doc = HostDocument::new().unwrap();
    let [a, b, c] = std::array::from_fn(|_| doc.reserve_node_handle().unwrap());
    let mut other = DocumentChangeBatch::new(OwnerId::new(2).unwrap(), doc.document_revision());
    other.push(element(c));
    doc.commit(other).unwrap();
    assert!(
        check(
            &mut doc,
            [element(a), append(Root, a), element(b), append(Node(a), c)]
        )
        .is_err()
    );
    let init = [element(a), append(Root, a), element(b), append(Node(a), b)];
    let before = doc.document_revision;
    doc.document_revision = DocumentRevision(u64::MAX);
    assert!(check(&mut doc, init.clone()).is_err());
    doc.document_revision = before;
    doc.render_tree_revision = RenderTreeRevision(u64::MAX);
    assert!(check(&mut doc, init.clone()).is_err());
    doc.render_tree_revision = RenderTreeRevision(0);
    check(&mut doc, init).unwrap();
}

#[test]
fn mixed_batches_match_full_copy_at_each_step() {
    let mut doc = HostDocument::new().unwrap();
    let nodes: [_; 18] = std::array::from_fn(|_| doc.reserve_node_handle().unwrap());
    check(&mut doc, nodes.into_iter().map(element)).unwrap();
    let mut state = 1234u32;
    let mut next = |size: usize| {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        ((state >> 8) as usize) % size
    };
    let mut accepted = 0;
    for _ in 0..2000 {
        let mut ops = Vec::new();
        for _ in 0..=next(6) {
            let node = nodes[next(nodes.len())];
            let parent = if next(4) == 0 {
                Root
            } else {
                Node(nodes[next(nodes.len())])
            };
            let name = AttributeName::new(None, "title").unwrap();
            ops.push(match next(10) {
                0 => RemoveChild { parent, node },
                1 => InsertBefore {
                    parent,
                    node,
                    before: Some(nodes[next(nodes.len())]),
                },
                2 => RemoveAttribute { node, name },
                3 => SetAttribute {
                    node,
                    name,
                    value: next(3).to_string().into(),
                },
                4 => SetElementState {
                    node,
                    state: ElementState::Checked,
                    enabled: next(2) == 0,
                },
                _ => append(parent, node),
            });
        }
        if check(&mut doc, ops).is_ok() {
            accepted += 1;
        }
    }
    assert!((250..1750).contains(&accepted));
}

#[test]
fn edits_in_a_detached_chain_stay_invisible_until_reattached() {
    let mut doc = HostDocument::new().unwrap();
    let chain: Vec<_> = (0..1024)
        .map(|_| doc.reserve_node_handle().unwrap())
        .collect();
    let init = chain
        .iter()
        .copied()
        .map(element)
        .chain(chain.windows(2).map(|pair| append(Node(pair[1]), pair[0])));
    check(&mut doc, init).unwrap();
    let receipt = check(
        &mut doc,
        chain.iter().map(|&node| SetElementState {
            node,
            state: ElementState::Active,
            enabled: true,
        }),
    )
    .unwrap();
    assert_eq!(receipt.render_tree_revision(), RenderTreeRevision(0));
    let visible = check(&mut doc, [append(Root, *chain.last().unwrap())]).unwrap();
    assert_eq!(visible.render_tree_revision(), RenderTreeRevision(1));
}

#[test]
fn unwinding_restores_roots_and_nodes() {
    let mut doc = HostDocument::new().unwrap();
    let a = doc.reserve_node_handle().unwrap();
    check(&mut doc, [element(a), append(Root, a)]).unwrap();
    let original = copy(&doc);
    let stopped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut candidate = Candidate::new(
            &mut doc.root_children,
            &mut doc.nodes,
            doc.document_revision,
        );
        candidate.roots_mut().clear();
        candidate.node_mut(&a.id()).unwrap().parent = None;
        panic!("변경 중 중단");
    }));
    assert!(stopped.is_err());
    assert_eq!(doc, original);
}
