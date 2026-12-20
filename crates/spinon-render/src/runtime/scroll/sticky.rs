#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use super::{
    CssRect, NodeId, RuntimeRenderBox, RuntimeRenderError, RuntimeScrollContainer,
    RuntimeScrollRenderMetadata, scroll_offset_sum,
};

/// 페인트 순서에 의존하지 않고 원본 레이아웃에서 한 번만 구한 세로 보정량입니다.
pub(super) struct StickyMotion<'a> {
    owners: &'a [NodeId],
    top: f32,
    delta: f32,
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
        let (_, offset_y) = scroll_offset_sum(metadata.scroll_ancestors(), offsets)?;
        let normal_y = frame.y() - offset_y;
        let owner = scroll_containers
            .iter()
            .find(|container| container.owner() == sticky.owner())
            .ok_or(RuntimeRenderError::InvalidScrollState)?;
        if owner.max_offset_y_css_px() <= 0.0 {
            return Err(RuntimeRenderError::InvalidScrollState);
        }
        let (_farther_x, farther_y) =
            scroll_offset_sum(&metadata.scroll_ancestors()[1..], offsets)?;
        let scrollport = owner.scrollport_css_px();
        let viewport_top = scrollport.y() - farther_y;
        let sticky_threshold = if sticky.bottom {
            viewport_top + scrollport.height()
                - sticky.edge_padding_css_px()
                - sticky.edge_inset_css_px()
                - frame.height()
        } else {
            viewport_top + sticky.edge_padding_css_px() + sticky.edge_inset_css_px()
        };
        let (containing_block_x, containing_block_y) =
            scroll_offset_sum(sticky.containing_block_scroll_ancestors(), offsets)?;
        if !containing_block_x.is_finite() {
            return Err(RuntimeRenderError::InvalidScrollState);
        }
        let containing_block = sticky.containing_block_frame_css_px();
        let containing_block_bottom = containing_block.y() + containing_block.height()
            - sticky.containing_block_content_bottom_inset_css_px()
            - containing_block_y;
        let containing_block_content_height = containing_block.height()
            - sticky.containing_block_content_top_inset_css_px()
            - sticky.containing_block_content_bottom_inset_css_px();
        let max_sticky_top = containing_block_bottom - frame.height();
        let min_sticky_top = containing_block.y()
            + sticky.containing_block_content_top_inset_css_px()
            - containing_block_y;
        let sticky_top = if sticky.bottom {
            normal_y.min(sticky_threshold).max(min_sticky_top)
        } else {
            normal_y.max(sticky_threshold).min(max_sticky_top)
        };
        if !sticky_threshold.is_finite()
            || !containing_block_bottom.is_finite()
            || !containing_block_content_height.is_finite()
            || containing_block_content_height <= 0.0
            || frame.height() > containing_block_content_height
            || !min_sticky_top.is_finite()
            || !max_sticky_top.is_finite()
            || !sticky_top.is_finite()
        {
            return Err(RuntimeRenderError::InvalidScrollState);
        }
        let delta = sticky_top - normal_y;
        if !delta.is_finite() {
            return Err(RuntimeRenderError::InvalidScrollState);
        }
        Ok(Self {
            owners: metadata.scroll_ancestors(),
            top: sticky_top,
            delta,
        })
    }

    pub(super) fn apply(
        motions: &BTreeMap<NodeId, Self>,
        node: NodeId,
        metadata: &RuntimeScrollRenderMetadata,
        frame: CssRect,
    ) -> Result<(CssRect, Option<f32>), RuntimeRenderError> {
        let (top, inherited) = if let Some(ancestor) = metadata.sticky_ancestor {
            let root = motions
                .get(&ancestor)
                .ok_or(RuntimeRenderError::InvalidScrollState)?;
            if motions.contains_key(&node) || metadata.scroll_ancestors() != root.owners {
                return Err(RuntimeRenderError::InvalidScrollState);
            }
            (frame.y() + root.delta, Some(root.delta))
        } else if metadata.sticky_constraint().is_some() {
            (
                motions
                    .get(&node)
                    .ok_or(RuntimeRenderError::InvalidScrollState)?
                    .top,
                None,
            )
        } else {
            return Ok((frame, None));
        };
        let projected = CssRect::new(frame.x(), top, frame.width(), frame.height())
            .map_err(|_| RuntimeRenderError::InvalidScrollState)?;
        Ok((projected, inherited))
    }
}
