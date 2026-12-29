//! 같은 문서의 Flex·Grid 배분과 자손의 조건이 일치할 때만 결과를 반환한다.

use super::{RuntimeCalculation, WorkRequest, failed_calculation, layout_failure};
use spinon_core::NodeId;
use std::{collections::BTreeMap, sync::Arc};

pub(super) type Sizes = Arc<BTreeMap<NodeId, [f32; 2]>>;
const MAX_PASSES: usize = 8;

fn measure(result: &RuntimeCalculation) -> Result<BTreeMap<NodeId, [f32; 2]>, NodeId> {
    let mut sizes = BTreeMap::new();
    let Ok(layout) = &result.layout else {
        return Ok(sizes);
    };
    let mut frames = None;
    for style in result
        .roots
        .iter()
        .flat_map(|root| root.styles.elements.iter())
    {
        if !style.block_kind.needs_container_measurement() {
            continue;
        }
        let id = style.node_id;
        let by_id = frames.get_or_insert_with(|| {
            layout
                .frames
                .iter()
                .map(|frame| (frame.node_id, frame))
                .collect::<BTreeMap<_, _>>()
        });
        let frame = by_id.get(&id.get()).ok_or(id)?;
        let edges = layout.used_box_edges.get(&id).ok_or(id)?;
        let (b, p) = (edges.border, edges.padding);
        let width = frame.width - p.left - p.right - b.left - b.right;
        let height = frame.height - p.top - p.bottom - b.top - b.bottom;
        if ![width, height]
            .into_iter()
            .all(|v| v.is_finite() && v <= 1_000_000.)
        {
            return Err(id);
        }
        let height = if style.layout_dimensions.height == spinon_style::ComputedCssDimension::Auto
            && !matches!(
                style.block_kind,
                spinon_style::ComputedBlockKind::FlexColumnSize
                    | spinon_style::ComputedBlockKind::GridContainerItem {
                        both_axes: true,
                        ..
                    }
            ) {
            0.
        } else {
            height.max(0.)
        };
        sizes.insert(id, [width.max(0.), height]);
    }
    Ok(sizes)
}

fn failure(result: &RuntimeCalculation, id: Option<NodeId>) -> RuntimeCalculation {
    let grid = result
        .roots
        .iter()
        .flat_map(|r| r.styles.elements.iter())
        .any(|s| {
            id.is_none_or(|node| node == s.node_id)
                && matches!(
                    s.block_kind,
                    spinon_style::ComputedBlockKind::GridContainerItem { .. }
                )
        });
    failed_calculation(
        "같은 문서의 배치에서 기준 상자 크기를 확정할 수 없습니다".into(),
        layout_failure(
            if grid {
                "unresolved_grid_container"
            } else {
                "unresolved_flex_container"
            },
            id.map(NodeId::get),
            Some("container-type".into()),
        ),
    )
}

pub(super) fn resolve(
    request: &WorkRequest,
    mut compute: impl FnMut(&WorkRequest, &Sizes) -> Result<RuntimeCalculation, String>,
) -> Result<RuntimeCalculation, String> {
    let mut sizes = Sizes::default();
    let mut result = compute(request, &sizes)?;
    for pass in 1..=MAX_PASSES {
        if result.layout.is_err() {
            return Ok(result);
        }
        let next = match measure(&result) {
            Ok(next) => next,
            Err(id) => return Ok(failure(&result, Some(id))),
        };
        if next == *sizes {
            return Ok(result);
        }
        if pass == MAX_PASSES {
            return Ok(failure(&result, None));
        }
        sizes = Arc::new(next);
        // 앞선 변경의 스타일이나 첫 측정에서 확정되지 않은 자손을 재사용하지 않는다.
        let fresh = WorkRequest {
            key: request.key,
            snapshot: Arc::clone(&request.snapshot),
            viewport: request.viewport,
            force_full: true,
            previous_snapshot: None,
            previous_styles: None,
            invalidation: None,
        };
        let mut updated = compute(&fresh, &sizes)?;
        updated.cascade_duration_us = updated
            .cascade_duration_us
            .saturating_add(result.cascade_duration_us);
        updated.cascade_recomputed_style_elements = updated
            .cascade_recomputed_style_elements
            .saturating_add(result.cascade_recomputed_style_elements);
        updated.cascade_reused_style_elements = updated
            .cascade_reused_style_elements
            .saturating_add(result.cascade_reused_style_elements);
        updated.cascade_context_style_elements = updated
            .cascade_context_style_elements
            .saturating_add(result.cascade_context_style_elements);
        if let (Ok(last), Ok(first)) = (&mut updated.layout, &result.layout) {
            last.projection_duration_us = last
                .projection_duration_us
                .saturating_add(first.projection_duration_us);
        }
        result = updated;
    }
    unreachable!()
}
