mod constraint;
pub use constraint::{RuntimeStickyConstraint, RuntimeStickyEdge};

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use super::{
    CssRect, NodeId, RuntimeRenderBox, RuntimeRenderError, RuntimeScrollContainer,
    RuntimeScrollRenderMetadata, scroll_offset_sum,
};

#[derive(Clone, Copy)]
pub(super) struct StickyDelta {
    pub(super) x: f32,
    pub(super) y: f32,
}

/// 그리기 순서에 의존하지 않고 원본 레이아웃에서 한 번만 구한 보정량입니다.
pub(super) struct StickyMotion<'a> {
    owners: &'a [NodeId],
    edge: RuntimeStickyEdge,
    start: f32,
    delta: StickyDelta,
}

impl<'a> StickyMotion<'a> {
    pub(super) fn resolve(
        boxes: &[RuntimeRenderBox],
        metadata: &'a [RuntimeScrollRenderMetadata],
        scroll_containers: &[RuntimeScrollContainer],
        offsets: &BTreeMap<NodeId, (f32, f32)>,
    ) -> Result<BTreeMap<NodeId, Self>, RuntimeRenderError> {
        if boxes.len() != metadata.len() {
            return Err(RuntimeRenderError::InvalidScrollState);
        }
        let mut motions = BTreeMap::new();
        for (item, meta) in boxes.iter().zip(metadata) {
            let Some(sticky) = meta.sticky_constraint() else {
                continue;
            };
            let motion = Self::resolve_one(meta, sticky, scroll_containers, offsets)?;
            if motions.insert(item.node_id(), motion).is_some() {
                return Err(RuntimeRenderError::InvalidScrollState);
            }
        }
        Ok(motions)
    }

    fn resolve_one(
        metadata: &'a RuntimeScrollRenderMetadata,
        sticky: &crate::RuntimeStickyConstraint,
        scroll_containers: &[RuntimeScrollContainer],
        offsets: &BTreeMap<NodeId, (f32, f32)>,
    ) -> Result<Self, RuntimeRenderError> {
        if metadata.sticky_ancestor.is_some()
            || metadata.scroll_ancestors().first().copied() != Some(sticky.owner())
        {
            return Err(RuntimeRenderError::InvalidScrollState);
        }
        let frame = metadata.base_frame_css_px();
        let edge = sticky.edge;
        let axis_offset = |ancestors: &[NodeId]| {
            scroll_offset_sum(ancestors, offsets).map(|(x, y)| edge.axis(x, y))
        };
        let normal = edge.start(frame) - axis_offset(metadata.scroll_ancestors())?;
        let owner = scroll_containers
            .iter()
            .find(|container| container.owner() == sticky.owner())
            .ok_or(RuntimeRenderError::InvalidScrollState)?;
        let scrollport = owner.scrollport_css_px();
        let size = edge.length(frame);
        if edge.axis(owner.max_offset_x_css_px(), owner.max_offset_y_css_px()) <= 0.
            || size > edge.length(scrollport)
        {
            return Err(RuntimeRenderError::InvalidScrollState);
        }
        // 가장 가까운 스크롤 영역의 기준선은 그 바깥 조상만 움직입니다.
        let origin = edge.start(scrollport) - axis_offset(&metadata.scroll_ancestors()[1..])?;
        let from_end = matches!(edge, RuntimeStickyEdge::Bottom | RuntimeStickyEdge::Right);
        let threshold = if from_end {
            origin + edge.length(scrollport)
                - sticky.edge_padding_css_px()
                - sticky.edge_inset_css_px()
                - size
        } else {
            origin + sticky.edge_padding_css_px() + sticky.edge_inset_css_px()
        };
        let parent = sticky.containing_block_frame_css_px();
        let parent_offset = axis_offset(sticky.containing_block_scroll_ancestors())?;
        let [before, after] = sticky.content_insets_css_px;
        let content_size = edge.length(parent) - before - after;
        let min_start = edge.start(parent) + before - parent_offset;
        let max_start = edge.start(parent) + edge.length(parent) - after - parent_offset - size;
        let start = if from_end {
            normal.min(threshold).max(min_start)
        } else {
            normal.max(threshold).min(max_start)
        };
        let shift = start - normal;
        if !threshold.is_finite()
            || !content_size.is_finite()
            || content_size <= 0.
            || size > content_size
            || !min_start.is_finite()
            || !max_start.is_finite()
            || !shift.is_finite()
        {
            return Err(RuntimeRenderError::InvalidScrollState);
        }
        let delta = match edge {
            RuntimeStickyEdge::Left | RuntimeStickyEdge::Right => StickyDelta { x: shift, y: 0. },
            RuntimeStickyEdge::Top | RuntimeStickyEdge::Bottom => StickyDelta { x: 0., y: shift },
        };
        Ok(Self {
            owners: metadata.scroll_ancestors(),
            edge,
            start,
            delta,
        })
    }

    pub(super) fn apply(
        motions: &BTreeMap<NodeId, Self>,
        node: NodeId,
        metadata: &RuntimeScrollRenderMetadata,
        frame: CssRect,
    ) -> Result<(CssRect, Option<StickyDelta>), RuntimeRenderError> {
        let (x, y, inherited) = if let Some(ancestor) = metadata.sticky_ancestor {
            let root = motions
                .get(&ancestor)
                .ok_or(RuntimeRenderError::InvalidScrollState)?;
            if motions.contains_key(&node) || metadata.scroll_ancestors() != root.owners {
                return Err(RuntimeRenderError::InvalidScrollState);
            }
            (
                frame.x() + root.delta.x,
                frame.y() + root.delta.y,
                Some(root.delta),
            )
        } else if metadata.sticky_constraint().is_some() {
            let root = motions
                .get(&node)
                .ok_or(RuntimeRenderError::InvalidScrollState)?;
            match root.edge {
                RuntimeStickyEdge::Left | RuntimeStickyEdge::Right => (root.start, frame.y(), None),
                RuntimeStickyEdge::Top | RuntimeStickyEdge::Bottom => (frame.x(), root.start, None),
            }
        } else {
            return Ok((frame, None));
        };
        let projected = CssRect::new(x, y, frame.width(), frame.height())
            .map_err(|_| RuntimeRenderError::InvalidScrollState)?;
        Ok((projected, inherited))
    }
}
