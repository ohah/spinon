use std::collections::BTreeMap;

use crate::NodeId;

use super::{
    DocumentGeneration, DocumentRevision, DomString, HostDocument, HostNode, HostNodeHandle,
    HostNodeKind, HostParent, ParentRef, RenderTreeRevision, mutation::is_connected,
};

/// 스타일·레이아웃 계산에 넘길 불변 문서 사본입니다.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HostDocumentSnapshot {
    pub(super) generation: DocumentGeneration,
    pub(super) document_revision: DocumentRevision,
    pub(super) render_tree_revision: RenderTreeRevision,
    pub(super) root_children: Vec<NodeId>,
    pub(super) adopted_sheets: std::sync::Arc<[String]>,
    pub(super) nodes: BTreeMap<NodeId, HostNode>,
}

impl HostDocument {
    pub fn snapshot(&self) -> HostDocumentSnapshot {
        HostDocumentSnapshot {
            generation: self.generation,
            document_revision: self.document_revision,
            render_tree_revision: self.render_tree_revision,
            root_children: self.root_children.clone(),
            adopted_sheets: self.adopted_sheets.clone(),
            nodes: self.nodes.clone(),
        }
    }
}

impl HostDocumentSnapshot {
    /// 문서의 요소 시트 뒤에 적용할 CSS 본문이다. 같은 시트가 여러 번 나타날 수 있다.
    pub fn adopted_style_sheets(&self) -> &[String] {
        &self.adopted_sheets
    }

    /// 승인한 탭의 적중 요소와 연결된 조상에 이 사본에서만 활성 표시를 붙입니다.
    pub fn with_tap_activation(mut self, mut node: HostNodeHandle) -> Self {
        if !self.is_connected(node) {
            return self;
        }
        loop {
            if let Some(target) = self.nodes.get_mut(&node.id())
                && let HostNodeKind::Element(el) = &mut target.kind
            {
                el.states.insert(super::ElementState::Active);
            }
            let Some(HostParent::Node(parent)) = self.parent(node) else {
                return self;
            };
            node = parent;
        }
    }

    /// 편집기가 확인한 한 줄 입력의 상태를 이 사본에만 반영합니다.
    /// 이탈 알림 중에는 이전 입력과 다음 입력이 공유하는 조상만 :focus-within에 일치합니다.
    pub fn with_editor_focus(
        mut self,
        input: HostNodeHandle,
        departing: Option<HostNodeHandle>,
    ) -> Self {
        use super::ElementState;

        if !self.is_connected(input) {
            return self;
        }
        if let Some(previous) = departing {
            if !self.is_connected(previous) {
                return self;
            }
            let mut ancestors = std::collections::BTreeSet::new();
            let mut node = previous;
            while let Some(HostParent::Node(parent)) = self.parent(node) {
                ancestors.insert(parent);
                node = parent;
            }
            node = input;
            while let Some(HostParent::Node(parent)) = self.parent(node) {
                if ancestors.contains(&parent)
                    && let Some(target) = self.nodes.get_mut(&parent.id())
                    && let HostNodeKind::Element(el) = &mut target.kind
                {
                    el.states.insert(ElementState::FocusWithin);
                }
                node = parent;
            }
        } else if let Some(target) = self.nodes.get_mut(&input.id())
            && let HostNodeKind::Element(el) = &mut target.kind
        {
            el.states.insert(ElementState::Focus);
            el.states.insert(ElementState::FocusVisible);
        }
        self
    }

    /// 같은 렌더 장면의 요소 번호를 이 문서에 연결된 핸들로 변환합니다.
    /// 호출자는 먼저 장면과 문서의 세대와 변경 번호가 일치하는지 검사해야 합니다.
    pub fn connected_handle(&self, node: NodeId) -> Option<HostNodeHandle> {
        let handle = self.handle(node);
        self.is_connected(handle).then_some(handle)
    }

    pub const fn generation(&self) -> DocumentGeneration {
        self.generation
    }

    pub const fn document_revision(&self) -> DocumentRevision {
        self.document_revision
    }

    pub const fn render_tree_revision(&self) -> RenderTreeRevision {
        self.render_tree_revision
    }

    pub fn root_children(&self) -> impl Iterator<Item = HostNodeHandle> + '_ {
        self.root_children.iter().copied().map(|id| self.handle(id))
    }

    pub fn node(&self, handle: HostNodeHandle) -> Option<&HostNode> {
        (handle.generation == self.generation)
            .then(|| self.nodes.get(&handle.id))
            .flatten()
    }

    pub fn parent(&self, handle: HostNodeHandle) -> Option<HostParent> {
        let node = self.node(handle)?;
        node.parent.map(|parent| self.external_parent(parent))
    }

    pub fn first_child(&self, handle: HostNodeHandle) -> Option<HostNodeHandle> {
        self.node(handle)?
            .children
            .first()
            .copied()
            .map(|id| self.handle(id))
    }

    pub fn children(
        &self,
        handle: HostNodeHandle,
    ) -> Option<impl Iterator<Item = HostNodeHandle> + '_> {
        self.node(handle)
            .map(|node| node.children.iter().copied().map(|id| self.handle(id)))
    }

    pub fn previous_sibling(&self, handle: HostNodeHandle) -> Option<HostNodeHandle> {
        self.sibling(handle, false)
    }

    pub fn next_sibling(&self, handle: HostNodeHandle) -> Option<HostNodeHandle> {
        self.sibling(handle, true)
    }

    pub fn is_connected(&self, handle: HostNodeHandle) -> bool {
        self.node(handle)
            .is_some_and(|_| is_connected(&self.nodes, handle.id))
    }

    pub fn text_content(&self, handle: HostNodeHandle) -> Option<DomString> {
        let node = self.node(handle)?;
        if let HostNodeKind::Text(data) = &node.kind {
            return Some(data.clone());
        }
        let mut result = DomString::default();
        let mut stack = node.children.iter().rev().copied().collect::<Vec<_>>();
        while let Some(id) = stack.pop() {
            let child = self.nodes.get(&id)?;
            match &child.kind {
                HostNodeKind::Element(_) => stack.extend(child.children.iter().rev().copied()),
                HostNodeKind::Text(data) => result.append(data),
            }
        }
        Some(result)
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    fn sibling(&self, handle: HostNodeHandle, next: bool) -> Option<HostNodeHandle> {
        let node = self.node(handle)?;
        let siblings = match node.parent? {
            ParentRef::Root => &self.root_children,
            ParentRef::Node(parent) => &self.nodes.get(&parent)?.children,
        };
        let position = siblings.iter().position(|id| *id == handle.id)?;
        let target = if next {
            siblings.get(position.checked_add(1)?)
        } else {
            position
                .checked_sub(1)
                .and_then(|index| siblings.get(index))
        }?;
        Some(self.handle(*target))
    }

    fn handle(&self, id: NodeId) -> HostNodeHandle {
        HostNodeHandle {
            generation: self.generation,
            id,
        }
    }

    fn external_parent(&self, parent: ParentRef) -> HostParent {
        match parent {
            ParentRef::Root => HostParent::Root,
            ParentRef::Node(id) => HostParent::Node(self.handle(id)),
        }
    }
}

impl HostDocument {
    /// 사본을 만들지 않고 현재 문서 루트에 연결된 노드인지 확인합니다.
    pub fn is_connected(&self, handle: HostNodeHandle) -> bool {
        self.node(handle)
            .is_some_and(|_| is_connected(&self.nodes, handle.id))
    }

    pub fn root_children(&self) -> impl Iterator<Item = HostNodeHandle> + '_ {
        self.root_children.iter().copied().map(|id| self.handle(id))
    }

    pub fn node(&self, handle: HostNodeHandle) -> Option<&HostNode> {
        (handle.generation == self.generation)
            .then(|| self.nodes.get(&handle.id))
            .flatten()
    }

    pub fn parent(&self, handle: HostNodeHandle) -> Option<HostParent> {
        let node = self.node(handle)?;
        node.parent.map(|parent| self.external_parent(parent))
    }

    pub fn children(
        &self,
        handle: HostNodeHandle,
    ) -> Option<impl Iterator<Item = HostNodeHandle> + '_> {
        self.node(handle)
            .map(|node| node.children.iter().copied().map(|id| self.handle(id)))
    }

    pub fn next_sibling(&self, handle: HostNodeHandle) -> Option<HostNodeHandle> {
        self.sibling(handle, true)
    }

    pub fn text_content(&self, handle: HostNodeHandle) -> Option<DomString> {
        let node = self.node(handle)?;
        if let HostNodeKind::Text(data) = &node.kind {
            return Some(data.clone());
        }
        let mut result = DomString::default();
        let mut stack = node.children.iter().rev().copied().collect::<Vec<_>>();
        while let Some(id) = stack.pop() {
            let child = self.nodes.get(&id)?;
            match &child.kind {
                HostNodeKind::Element(_) => stack.extend(child.children.iter().rev().copied()),
                HostNodeKind::Text(data) => result.append(data),
            }
        }
        Some(result)
    }

    fn sibling(&self, handle: HostNodeHandle, next: bool) -> Option<HostNodeHandle> {
        let node = self.node(handle)?;
        let siblings = match node.parent? {
            ParentRef::Root => &self.root_children,
            ParentRef::Node(parent) => &self.nodes.get(&parent)?.children,
        };
        let position = siblings.iter().position(|id| *id == handle.id)?;
        let target = if next {
            siblings.get(position.checked_add(1)?)
        } else {
            position
                .checked_sub(1)
                .and_then(|index| siblings.get(index))
        }?;
        Some(self.handle(*target))
    }

    fn handle(&self, id: NodeId) -> HostNodeHandle {
        HostNodeHandle {
            generation: self.generation,
            id,
        }
    }

    fn external_parent(&self, parent: ParentRef) -> HostParent {
        match parent {
            ParentRef::Root => HostParent::Root,
            ParentRef::Node(id) => HostParent::Node(self.handle(id)),
        }
    }
}
