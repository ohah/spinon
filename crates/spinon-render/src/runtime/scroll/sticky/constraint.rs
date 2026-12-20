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
    fn index(self) -> usize {
        usize::from(matches!(self, Self::Top | Self::Bottom))
    }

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

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct StickyLimit {
    pub padding: f32,
    pub inset: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct StickyAxis {
    pub content: [f32; 2],
    pub start: Option<StickyLimit>,
    pub end: Option<StickyLimit>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RuntimeStickyConstraint {
    owner: NodeId,
    containing_block_frame_css_px: CssRect,
    containing_block_scroll_ancestors: Arc<[NodeId]>,
    axes: [Option<StickyAxis>; 2],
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
        Self {
            owner,
            containing_block_frame_css_px,
            containing_block_scroll_ancestors: containing_block_scroll_ancestors.into(),
            axes: [None; 2],
        }
        .with_edge(
            edge,
            content_insets_css_px,
            edge_padding_css_px,
            edge_inset_css_px,
        )
    }

    /// 같은 소유자와 부모에 남은 방향을 추가합니다. 한 축의 부모 경계는 양쪽에서 같아야 합니다.
    pub fn with_edge(
        mut self,
        edge: RuntimeStickyEdge,
        content: [f32; 2],
        padding: f32,
        inset: f32,
    ) -> Result<Self, RuntimeRenderError> {
        // 고정 기준선은 스크롤 영역 바깥에 둘 수 있지만 상자 두께는 음수가 될 수 없습니다.
        if !inset.is_finite()
            || [content[0], content[1], padding]
                .into_iter()
                .any(|v| !v.is_finite() || v < 0.)
            || content[0] + content[1] >= edge.length(self.containing_block_frame_css_px)
        {
            return Err(RuntimeRenderError::InvalidScrollState);
        }
        let axis = self.axes[edge.index()].get_or_insert(StickyAxis {
            content,
            start: None,
            end: None,
        });
        if axis.content != content {
            return Err(RuntimeRenderError::InvalidScrollState);
        }
        let slot = match edge {
            RuntimeStickyEdge::Left | RuntimeStickyEdge::Top => &mut axis.start,
            RuntimeStickyEdge::Right | RuntimeStickyEdge::Bottom => &mut axis.end,
        };
        if slot.is_some() {
            return Err(RuntimeRenderError::InvalidScrollState);
        }
        *slot = Some(StickyLimit { padding, inset });
        Ok(self)
    }

    pub(super) fn axis(&self, direction: RuntimeStickyEdge) -> Option<StickyAxis> {
        self.axes[direction.index()]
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

    /// 지정된 방향의 스크롤 영역 패딩과 고정 거리입니다. auto이면 값이 없습니다.
    pub fn edge_css_px(&self, edge: RuntimeStickyEdge) -> Option<(f32, f32)> {
        let axis = self.axis(edge)?;
        let limit = match edge {
            RuntimeStickyEdge::Left | RuntimeStickyEdge::Top => axis.start,
            RuntimeStickyEdge::Right | RuntimeStickyEdge::Bottom => axis.end,
        }?;
        Some((limit.padding, limit.inset))
    }
}
