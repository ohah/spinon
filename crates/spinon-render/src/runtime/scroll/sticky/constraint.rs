use super::{CssRect, NodeId, RuntimeRenderError};
use std::sync::Arc;

/// 한 고정 블록에 적용할 물리 경계입니다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimeStickyEdge {
    Top,
    Bottom,
    Left,
    Right,
}

impl RuntimeStickyEdge {
    pub(super) fn axis(self, x: f32, y: f32) -> f32 {
        if matches!(self, Self::Left | Self::Right) {
            x
        } else {
            y
        }
    }

    pub(super) fn start(self, rect: CssRect) -> f32 {
        self.axis(rect.x(), rect.y())
    }

    pub(super) fn length(self, rect: CssRect) -> f32 {
        self.axis(rect.width(), rect.height())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RuntimeStickyConstraint {
    owner: NodeId,
    containing_block_frame_css_px: CssRect,
    containing_block_scroll_ancestors: Arc<[NodeId]>,
    pub(super) content_insets_css_px: [f32; 2],
    pub(super) edge: RuntimeStickyEdge,
    edge_padding_css_px: f32,
    edge_inset_css_px: f32,
}

impl RuntimeStickyConstraint {
    /// 상단 고정 블록의 제약입니다.
    pub fn new(
        owner: NodeId,
        containing_block_frame_css_px: CssRect,
        containing_block_scroll_ancestors: Vec<NodeId>,
        content_top: f32,
        content_bottom: f32,
        edge_padding_css_px: f32,
        edge_inset_css_px: f32,
    ) -> Result<Self, RuntimeRenderError> {
        Self::for_edge(
            owner,
            containing_block_frame_css_px,
            containing_block_scroll_ancestors,
            RuntimeStickyEdge::Top,
            [content_top, content_bottom],
            edge_padding_css_px,
            edge_inset_css_px,
        )
    }

    /// 콘텐츠 경계는 선택한 축의 시작과 끝에서 각각 잰 거리입니다.
    pub fn for_edge(
        owner: NodeId,
        containing_block_frame_css_px: CssRect,
        containing_block_scroll_ancestors: Vec<NodeId>,
        edge: RuntimeStickyEdge,
        content_insets_css_px: [f32; 2],
        edge_padding_css_px: f32,
        edge_inset_css_px: f32,
    ) -> Result<Self, RuntimeRenderError> {
        let [start, end] = content_insets_css_px;
        if [start, end, edge_padding_css_px, edge_inset_css_px]
            .into_iter()
            .any(|v| !v.is_finite() || v < 0.)
            || start + end >= edge.length(containing_block_frame_css_px)
        {
            return Err(RuntimeRenderError::InvalidScrollState);
        }
        Ok(Self {
            owner,
            containing_block_frame_css_px,
            containing_block_scroll_ancestors: containing_block_scroll_ancestors.into(),
            content_insets_css_px,
            edge,
            edge_padding_css_px,
            edge_inset_css_px,
        })
    }

    pub const fn owner(&self) -> NodeId {
        self.owner
    }

    pub const fn containing_block_frame_css_px(&self) -> CssRect {
        self.containing_block_frame_css_px
    }

    pub fn containing_block_scroll_ancestors(&self) -> &[NodeId] {
        &self.containing_block_scroll_ancestors
    }

    pub const fn edge_padding_css_px(&self) -> f32 {
        self.edge_padding_css_px
    }

    pub const fn edge_inset_css_px(&self) -> f32 {
        self.edge_inset_css_px
    }
}
