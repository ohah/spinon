//! 스타일이 요소의 내용 앞뒤에 덧붙인 상자를 문서 사본에 넣습니다.

use std::collections::{BTreeMap, BTreeSet};

use crate::{NodeId, id::GeneratedSlot};

use super::{DomString, HostDocumentSnapshot, HostElement, HostNode, HostNodeKind, ParentRef};

const HTML_NAMESPACE: &str = "http://www.w3.org/1999/xhtml";

/// 요소의 어느 쪽에 덧붙인 상자인지 나타냅니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GeneratedPlace {
    /// 첫 자식의 앞. `::before`가 만든다.
    Before,
    /// 마지막 자식의 뒤. `::after`가 만든다.
    After,
}

impl GeneratedPlace {
    /// 덧붙인 상자나 글이면 요소의 어느 쪽에 있는지 돌려줍니다.
    pub const fn of(node: NodeId) -> Option<Self> {
        match node.generated_slot() {
            Some(
                GeneratedSlot::BeforeBox | GeneratedSlot::BeforeItem | GeneratedSlot::BeforeText,
            ) => Some(Self::Before),
            Some(GeneratedSlot::AfterBox | GeneratedSlot::AfterItem | GeneratedSlot::AfterText) => {
                Some(Self::After)
            }
            None => None,
        }
    }

    /// `element`의 이쪽에 덧붙인 상자의 ID입니다.
    pub const fn node_id(self, element: NodeId) -> Option<NodeId> {
        element.generated(match self {
            Self::Before => GeneratedSlot::BeforeBox,
            Self::After => GeneratedSlot::AfterBox,
        })
    }

    /// 덧붙인 상자 안에서 글을 감싸는 익명 항목의 ID입니다.
    pub const fn item_id(self, element: NodeId) -> Option<NodeId> {
        element.generated(match self {
            Self::Before => GeneratedSlot::BeforeItem,
            Self::After => GeneratedSlot::AfterItem,
        })
    }

    const fn text_id(self, element: NodeId) -> Option<NodeId> {
        element.generated(match self {
            Self::Before => GeneratedSlot::BeforeText,
            Self::After => GeneratedSlot::AfterText,
        })
    }
}

/// 요소의 내용 앞이나 뒤에 덧붙일 상자입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GeneratedBox<'a> {
    pub element: NodeId,
    pub place: GeneratedPlace,
    pub text: &'a str,
    /// 글을 [`GeneratedPlace::item_id`]의 요소로 한 번 더 감쌀지 여부입니다. 글이 비어도 감쌉니다.
    pub wraps_text: bool,
}

impl HostDocumentSnapshot {
    /// `boxes`를 `span` 요소와 글로 넣은 사본입니다. 리비전과 나머지 노드는 그대로입니다.
    ///
    /// 문서에 없는 요소에 덧붙이거나 번호를 만들지 못한 상자는 넣지 않습니다.
    pub fn with_generated_boxes<'a>(
        &self,
        boxes: impl IntoIterator<Item = GeneratedBox<'a>>,
    ) -> Self {
        let mut copy = self.clone();
        for GeneratedBox {
            element,
            place,
            text,
            wraps_text,
        } in boxes
        {
            let ids = (
                place.node_id(element),
                place.item_id(element),
                place.text_id(element),
            );
            let ((Some(box_id), Some(item_id), Some(text_id)), Some(parent)) =
                (ids, copy.nodes.get_mut(&element))
            else {
                continue;
            };
            let owner = parent.owner;
            match place {
                GeneratedPlace::Before => parent.children.insert(0, box_id),
                GeneratedPlace::After => parent.children.push(box_id),
            }
            let mut parent = element;
            for (id, is_needed, kind) in [
                (box_id, true, HostNodeKind::Element(anonymous_element())),
                (
                    item_id,
                    wraps_text,
                    HostNodeKind::Element(anonymous_element()),
                ),
                (
                    text_id,
                    !text.is_empty(),
                    HostNodeKind::Text(DomString::from_rust_str(text)),
                ),
            ] {
                if !is_needed {
                    continue;
                }
                // 요소의 자식으로는 이미 넣었다.
                if parent != element
                    && let Some(parent) = copy.nodes.get_mut(&parent)
                {
                    parent.children.push(id);
                }
                let node = HostNode {
                    id,
                    owner,
                    parent: Some(ParentRef::Node(parent)),
                    children: Vec::new(),
                    kind,
                };
                copy.nodes.insert(id, node);
                parent = id;
            }
        }
        copy
    }
}

fn anonymous_element() -> HostElement {
    HostElement {
        namespace: HTML_NAMESPACE.to_owned(),
        local_name: "span".to_owned(),
        attributes: BTreeMap::new(),
        attribute_order: Vec::new(),
        states: BTreeSet::new(),
        selection: None,
        input_value: None,
        input_trim: Default::default(),
        custom_validity: None,
        stylesheet: None,
    }
}
