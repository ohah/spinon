use std::collections::BTreeSet;

use spinon_core::NodeId;
use spinon_text_layout::{ParagraphInput, ParagraphStyle};

use crate::LayoutGridItemTextSource;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum TextParagraphInput {
    Paragraph(ParagraphInput),
    AnonymousGridText {
        grid_container: NodeId,
        paragraph: ParagraphInput,
        source_nodes: Vec<LayoutGridItemTextSource>,
    },
    Flow(TextFlowInput),
}

impl TextParagraphInput {
    /// 글이 든 문단입니다.
    pub(crate) fn paragraphs(&self) -> impl Iterator<Item = &ParagraphInput> {
        let (paragraph, items) = match self {
            Self::Paragraph(paragraph) | Self::AnonymousGridText { paragraph, .. } => {
                (Some(paragraph), &[][..])
            }
            Self::Flow(flow) => (None, flow.items.as_slice()),
        };
        let flow = items.iter().filter_map(|item| match item {
            TextFlowItem::Paragraph(paragraph) => Some(paragraph),
            TextFlowItem::Block(_) | TextFlowItem::OutOfFlow(_) => None,
        });
        paragraph.into_iter().chain(flow)
    }

    /// 글 사이에 놓은 상자입니다.
    pub(crate) fn boxes(&self) -> impl Iterator<Item = NodeId> + '_ {
        let items = match self {
            Self::Flow(flow) => flow.items.as_slice(),
            Self::Paragraph(_) | Self::AnonymousGridText { .. } => &[],
        };
        items.iter().flat_map(TextFlowItem::boxes)
    }

    #[cfg(test)]
    pub(crate) fn paragraph(&self) -> Option<&ParagraphInput> {
        match self {
            Self::Paragraph(paragraph) | Self::AnonymousGridText { paragraph, .. } => {
                Some(paragraph)
            }
            Self::Flow(_) => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TextFlowInput {
    pub owner: NodeId,
    pub items: Vec<TextFlowItem>,
    /// 글 사이에 놓은 `button`입니다. 넘친 내용을 잘라도 안쪽 글의 기준선을 바깥 글에 맞춥니다.
    pub buttons: BTreeSet<NodeId>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum TextFlowItem {
    Paragraph(ParagraphInput),
    Block(NodeId),
    OutOfFlow(TextAnchor),
}

impl TextFlowItem {
    /// 이 문단의 글 사이에 놓은 상자를 문서 순서로 돌려줍니다.
    pub(crate) fn boxes(&self) -> impl Iterator<Item = NodeId> + '_ {
        let paragraph = match self {
            Self::Paragraph(paragraph) => Some(paragraph),
            Self::Block(_) | Self::OutOfFlow(_) => None,
        };
        paragraph.into_iter().flat_map(|paragraph| {
            let sources = paragraph.sources.iter().map(|source| source.node);
            sources.filter(|node| paragraph.boxes.get(node).is_some_and(|size| !size.is_break))
        })
    }
}

/// 문서의 흐름에서 빠진 상자가 글 사이에서 원래 있던 자리입니다.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TextAnchor {
    pub node: NodeId,
    /// 이 자리가 있는 `TextFlowItem::Paragraph`의 번호입니다. 글이 없으면 `None`입니다.
    pub paragraph: Option<usize>,
    /// 문단에서 이 상자보다 앞에 있는 `sources`의 개수입니다.
    pub preceding: usize,
    /// 이 상자를 감싸는 인라인 요소입니다.
    pub inline_ancestors: Vec<NodeId>,
    /// 원래 인라인이던 상자는 앞 글자의 바로 뒤에, 블록이던 상자는 그 줄의 아래에 놓습니다.
    pub is_inline_level: bool,
    /// 글이 없는 줄에서 정렬과 들여쓰기로 자리를 정합니다.
    pub style: ParagraphStyle,
}
