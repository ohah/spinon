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
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum TextFlowItem {
    Paragraph(ParagraphInput),
    Block(NodeId),
    OutOfFlow(TextAnchor),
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
