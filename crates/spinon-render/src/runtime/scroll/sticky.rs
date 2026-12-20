mod constraint;
pub use constraint::{RuntimeStickyConstraint, RuntimeStickyEdge};

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use super::{
    CssRect, NodeId, RuntimeRenderBox, RuntimeRenderError, RuntimeScrollContainer,
    RuntimeScrollRenderMetadata, scroll_offset_sum,
};

#[derive(Clone, Copy, Default)]
struct StickyDelta {
    x: f32,
    y: f32,
}

/// 그리기 순서에 의존하지 않고 원본 레이아웃에서 한 번만 구한 보정량입니다.
pub(super) struct StickyMotion<'a> {
    owners: &'a [NodeId],
    external_owners: &'a [NodeId],
    port_delta: StickyDelta,
    ancestor: Option<NodeId>,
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
        let mut pending = BTreeMap::new();
        for (item, meta) in boxes.iter().zip(metadata) {
            let Some(sticky) = meta.sticky_constraint() else {
                continue;
            };
            if pending.insert(item.node_id(), (meta, sticky)).is_some() {
                return Err(RuntimeRenderError::InvalidScrollState);
            }
        }

        // 그리기 순서와 무관하게 미해결 조상까지만 올라갔다가 부모부터 계산합니다.
        // 이미 꺼낸 노드를 다시 요구하면 순환 또는 누락된 조상입니다.
        let mut motions = BTreeMap::new();
        let mut chain = Vec::new();
        while let Some(&node) = pending.keys().next() {
            let mut cursor = Some(node);
            while let Some(id) = cursor {
                if motions.contains_key(&id) {
                    break;
                }
                let (meta, sticky) = pending
                    .remove(&id)
                    .ok_or(RuntimeRenderError::InvalidScrollState)?;
                chain.push((id, meta, sticky));
                cursor = meta.sticky_ancestor;
            }
            while let Some((id, meta, sticky)) = chain.pop() {
                let ancestor = meta
                    .sticky_ancestor
                    .map(|id| {
                        motions
                            .get(&id)
                            .ok_or(RuntimeRenderError::InvalidScrollState)
                    })
                    .transpose()?;
                let motion = Self::resolve_one(meta, sticky, scroll_containers, offsets, ancestor)?;
                motions.insert(id, motion);
            }
        }
        Self::validate_scrollports(boxes, metadata, &motions, offsets)?;
        Ok(motions)
    }

    // 스크롤 조상 목록의 끝이 같아도 다른 고정 분기의 영역을 참조할 수 있습니다.
    // 자손에서 바깥으로 올라가며 각 영역의 잘림과 실제 소유 상자를 함께 확인합니다.
    fn validate_scrollports(
        boxes: &[RuntimeRenderBox],
        metadata: &[RuntimeScrollRenderMetadata],
        motions: &BTreeMap<NodeId, Self>,
        offsets: &BTreeMap<NodeId, (f32, f32)>,
    ) -> Result<(), RuntimeRenderError> {
        if motions.is_empty()
            && metadata.iter().all(|m| {
                m.sticky_ancestor.is_none()
                    && m.clip_layers()
                        .iter()
                        .all(|c| c.sticky_scrollport.is_none())
            })
        {
            return Ok(());
        }
        let mut ports = BTreeMap::new();
        for (item, meta) in boxes.iter().zip(metadata) {
            if meta.sticky_ancestor.is_some()
                && meta.sticky_constraint().is_none()
                && offsets.contains_key(&item.node_id())
            {
                ports.insert(item.node_id(), meta);
            }
        }
        for (item, meta) in boxes.iter().zip(metadata) {
            let mut remaining = meta.scroll_ancestors();
            let ancestor = meta
                .sticky_ancestor
                .map(|id| {
                    motions
                        .get(&id)
                        .ok_or(RuntimeRenderError::InvalidScrollState)
                })
                .transpose()?;
            if let Some(parent) = ancestor
                && !remaining.ends_with(parent.owners)
            {
                return Err(RuntimeRenderError::InvalidScrollState);
            }
            let mut enclosing = meta.sticky_ancestor;
            for layer in meta.clip_layers() {
                if let Some(id) = layer.sticky_scrollport {
                    // 영역 안에 있는 고정 요소들은 그 영역을 옮길 수 없습니다.
                    while let Some(root) = enclosing {
                        let motion = motions
                            .get(&root)
                            .ok_or(RuntimeRenderError::InvalidScrollState)?;
                        if motion.owners != remaining {
                            break;
                        }
                        enclosing = motion.ancestor;
                    }
                    let owner = ports
                        .get(&id)
                        .ok_or(RuntimeRenderError::InvalidScrollState)?;
                    if id == item.node_id()
                        || layer.sticky_owner != owner.sticky_ancestor
                        || enclosing != owner.sticky_ancestor
                        || remaining.split_first() != Some((&id, owner.scroll_ancestors()))
                    {
                        return Err(RuntimeRenderError::InvalidScrollState);
                    }
                    remaining = owner.scroll_ancestors();
                }
                if layer.sticky_owner.is_some() && layer.scroll_ancestors() != remaining {
                    return Err(RuntimeRenderError::InvalidScrollState);
                }
            }
            if let Some(parent) = ancestor {
                if remaining != parent.external_owners {
                    return Err(RuntimeRenderError::InvalidScrollState);
                }
                if let Some(sticky) = meta.sticky_constraint()
                    && sticky.containing_block_scroll_ancestors() != meta.scroll_ancestors()
                {
                    // 스크롤 영역이 직접 부모인 경우 부모 상자는 그 안의 콘텐츠를 따라가지 않습니다.
                    let port = ports
                        .get(&sticky.owner())
                        .ok_or(RuntimeRenderError::InvalidScrollState)?;
                    if port.sticky_ancestor != meta.sticky_ancestor
                        || port.base_frame_css_px() != sticky.containing_block_frame_css_px()
                        || port.scroll_ancestors() != sticky.containing_block_scroll_ancestors()
                    {
                        return Err(RuntimeRenderError::InvalidScrollState);
                    }
                }
            }
        }
        Ok(())
    }

    fn resolve_one(
        metadata: &'a RuntimeScrollRenderMetadata,
        sticky: &crate::RuntimeStickyConstraint,
        scroll_containers: &[RuntimeScrollContainer],
        offsets: &BTreeMap<NodeId, (f32, f32)>,
        ancestor: Option<&Self>,
    ) -> Result<Self, RuntimeRenderError> {
        let owners = metadata.scroll_ancestors();
        if owners.first().copied() != Some(sticky.owner()) {
            return Err(RuntimeRenderError::InvalidScrollState);
        }
        let inherited = ancestor.map(|m| m.delta).unwrap_or_default();
        let external_owners = ancestor.map_or(owners, |m| m.external_owners);
        // 같은 영역이면 기존 기준선을 유지하고 새 영역을 만나면 그 바깥 고정 이동을 받습니다.
        let port_delta = ancestor
            .filter(|m| owners == m.owners)
            .map_or(inherited, |m| m.port_delta);
        let frame = metadata.base_frame_css_px();
        let edge = sticky.edge;
        let axis_offset = |ancestors: &[NodeId]| {
            scroll_offset_sum(ancestors, offsets).map(|(x, y)| edge.axis(x, y))
        };
        let base = edge.start(frame) - axis_offset(metadata.scroll_ancestors())?;
        let correction = edge.axis(inherited.x, inherited.y);
        let normal = base + correction;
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
        let origin = edge.start(scrollport) - axis_offset(&owners[1..])?
            + edge.axis(port_delta.x, port_delta.y);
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
        let parent_offset = axis_offset(sticky.containing_block_scroll_ancestors())? - correction;
        let [before, after] = sticky.content_insets_css_px;
        let content_size = edge.length(parent) - before - after;
        let min_start = edge.start(parent) + before - parent_offset;
        let max_start = edge.start(parent) + edge.length(parent) - after - parent_offset - size;
        let start = if from_end {
            normal.min(threshold).max(min_start)
        } else {
            normal.max(threshold).min(max_start)
        };
        // 자손은 원본 프레임에 누적 보정량을 한 번만 더합니다.
        let shift = start - base;
        if !normal.is_finite()
            || !threshold.is_finite()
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
            RuntimeStickyEdge::Left | RuntimeStickyEdge::Right => StickyDelta {
                x: shift,
                ..inherited
            },
            RuntimeStickyEdge::Top | RuntimeStickyEdge::Bottom => StickyDelta {
                y: shift,
                ..inherited
            },
        };
        Ok(Self {
            owners,
            external_owners,
            port_delta,
            ancestor: metadata.sticky_ancestor,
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
    ) -> Result<CssRect, RuntimeRenderError> {
        let (x, y) = if metadata.sticky_constraint().is_some() {
            let root = motions
                .get(&node)
                .ok_or(RuntimeRenderError::InvalidScrollState)?;
            match root.edge {
                RuntimeStickyEdge::Left | RuntimeStickyEdge::Right => {
                    (root.start, frame.y() + root.delta.y)
                }
                RuntimeStickyEdge::Top | RuntimeStickyEdge::Bottom => {
                    (frame.x() + root.delta.x, root.start)
                }
            }
        } else if let Some(ancestor) = metadata.sticky_ancestor {
            if motions.contains_key(&node) {
                return Err(RuntimeRenderError::InvalidScrollState);
            }
            let delta = motions
                .get(&ancestor)
                .ok_or(RuntimeRenderError::InvalidScrollState)?
                .delta;
            (frame.x() + delta.x, frame.y() + delta.y)
        } else {
            return Ok(frame);
        };
        CssRect::new(x, y, frame.width(), frame.height())
            .map_err(|_| RuntimeRenderError::InvalidScrollState)
    }

    /// 가장 가까운 잘림부터 바깥으로 이동하므로 이미 지나친 분기는 다시 참조할 수 없습니다.
    pub(super) fn clip_delta(
        motions: &BTreeMap<NodeId, Self>,
        cursor: &mut Option<NodeId>,
        owner: NodeId,
    ) -> Result<(f32, f32), RuntimeRenderError> {
        while let Some(id) = *cursor {
            let motion = motions
                .get(&id)
                .ok_or(RuntimeRenderError::InvalidScrollState)?;
            if id == owner {
                return Ok((motion.delta.x, motion.delta.y));
            }
            *cursor = motion.ancestor;
        }
        Err(RuntimeRenderError::InvalidScrollState)
    }
}
