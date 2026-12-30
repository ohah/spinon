use super::{DocumentRevision, HostNode, NodeId, mutation::connected_path};
use std::collections::{BTreeMap, BTreeSet};

/// 단일 커밋이 문서를 독점한다. 같은 노드를 여러 번 바꿔도 최초 상태만 보관한다.
pub(super) struct Candidate<'a> {
    roots: &'a mut Vec<NodeId>,
    nodes: &'a mut BTreeMap<NodeId, HostNode>,
    old_roots: Option<Vec<NodeId>>,
    // 시트 후보는 노드와 달리 마지막 연산까지 검사한 다음에만 공개한다.
    pub(super) adopted_sheets: Option<std::sync::Arc<[String]>>,
    before: BTreeMap<NodeId, Option<HostNode>>,
    accepted: bool,
    pub(super) base_revision: DocumentRevision,
}

impl<'a> Candidate<'a> {
    pub(super) fn new(
        roots: &'a mut Vec<NodeId>,
        nodes: &'a mut BTreeMap<NodeId, HostNode>,
        base_revision: DocumentRevision,
    ) -> Self {
        Self {
            roots,
            nodes,
            old_roots: None,
            adopted_sheets: None,
            before: BTreeMap::new(),
            accepted: false,
            base_revision,
        }
    }

    pub(super) fn roots(&self) -> &[NodeId] {
        self.roots
    }

    pub(super) fn roots_mut(&mut self) -> &mut Vec<NodeId> {
        self.old_roots.get_or_insert_with(|| self.roots.clone());
        self.roots
    }

    pub(super) fn nodes(&self) -> &BTreeMap<NodeId, HostNode> {
        self.nodes
    }

    pub(super) fn insert(&mut self, id: NodeId, node: HostNode) {
        self.before
            .entry(id)
            .or_insert_with(|| self.nodes.get(&id).cloned());
        self.nodes.insert(id, node);
    }

    pub(super) fn node_mut(&mut self, id: &NodeId) -> Option<&mut HostNode> {
        let node = self.nodes.get_mut(id)?;
        self.before.entry(*id).or_insert_with(|| Some(node.clone()));
        Some(node)
    }

    pub(super) fn changes(&self) -> (bool, bool) {
        if self
            .old_roots
            .as_ref()
            .is_some_and(|roots| roots != self.roots)
        {
            return (true, true);
        }
        let mut changed = false;
        // 연결된 경로를 만나면 즉시 끝나므로 다시 만나는 조상은 모두 분리돼 있다.
        let mut visited = BTreeSet::new();
        for (id, before) in &self.before {
            if before.as_ref() != self.nodes.get(id) {
                changed = true;
                // 루트 순서가 같으면 표시 트리에서 처음 달라진 노드는 최종 트리에도 있다.
                // 하위 트리를 분리한 경우에는 연결된 부모의 자식 목록이 달라진다.
                if connected_path(self.nodes, *id, |node| visited.insert(node)) {
                    return (true, true);
                }
            }
        }
        (changed, false)
    }

    pub(super) fn accept(mut self) {
        self.accepted = true;
    }
}

impl Drop for Candidate<'_> {
    fn drop(&mut self) {
        if self.accepted {
            return;
        }
        if let Some(roots) = self.old_roots.take() {
            *self.roots = roots;
        }
        for (id, before) in std::mem::take(&mut self.before) {
            if let Some(node) = before {
                self.nodes.insert(id, node);
            } else {
                self.nodes.remove(&id);
            }
        }
    }
}
