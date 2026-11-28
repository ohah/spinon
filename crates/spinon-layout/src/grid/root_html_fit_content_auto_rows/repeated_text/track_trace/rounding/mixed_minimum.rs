use super::{
    blink_layout_unit_floor_units, blink_layout_unit_to_px, checked_layout_unit_cast,
    sum_nonnegative_layout_units,
};

pub(super) fn blink_layout_unit_ceil_units(value: f64) -> Option<i64> {
    if !value.is_finite() || value < 0.0 {
        return None;
    }
    let scaled = value * 64.0;
    checked_layout_unit_cast(scaled)?;
    let rounding_error_bound = f64::from(f32::EPSILON) * value.abs().max(1.0) * 4.0 * 64.0;
    checked_layout_unit_cast((scaled - rounding_error_bound).ceil())
}

pub(super) fn blink_layout_unit_growth_potential_units(
    base_size: f32,
    limit: f32,
) -> Option<Option<i64>> {
    if !base_size.is_finite() || base_size < 0.0 || limit.is_nan() || limit < 0.0 {
        return None;
    }
    if limit == f32::INFINITY {
        return Some(None);
    }
    let base_units = checked_layout_unit_cast((f64::from(base_size) * 64.0).round())?;
    let limit_units = checked_layout_unit_cast((f64::from(limit) * 64.0).round())?;
    Some(Some(limit_units.saturating_sub(base_units).max(0)))
}

pub(super) fn max_layout_unit_potential(left: Option<i64>, right: Option<i64>) -> Option<i64> {
    match (left, right) {
        (Some(left), Some(right)) => Some(left.max(right)),
        (None, _) | (_, None) => None,
    }
}

pub(super) fn compare_layout_unit_potential(
    left: Option<i64>,
    right: Option<i64>,
) -> std::cmp::Ordering {
    match (left, right) {
        (Some(left), Some(right)) => left.cmp(&right),
        (None, None) => std::cmp::Ordering::Equal,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (Some(_), None) => std::cmp::Ordering::Less,
    }
}

pub(super) fn has_mixed_span_minimum_modes(
    input: &crate::LayoutInput,
    grid_id: crate::NodeId,
    index: &std::collections::BTreeMap<spinon_core::NodeId, usize>,
) -> bool {
    let grid_index = match index.get(&grid_id).copied() {
        Some(index) => index,
        None => return false,
    };
    let grid = match input
        .nodes()
        .get(grid_index)
        .filter(|node| node.id == grid_id)
    {
        Some(grid) => grid,
        None => return false,
    };
    let mut has_zero_minimum = false;
    let mut has_auto_minimum = false;
    let mut skipped_first_visible_item = false;
    for item_id in grid.children.iter().copied() {
        let item_index = match index.get(&item_id).copied() {
            Some(index) => index,
            None => return false,
        };
        let item = match input
            .nodes()
            .get(item_index)
            .filter(|node| node.id == item_id)
        {
            Some(item) => item,
            None => return false,
        };
        if item.style.display == crate::LayoutDisplay::None {
            continue;
        }
        if !skipped_first_visible_item {
            skipped_first_visible_item = true;
            continue;
        }
        match item.style.min_height {
            crate::LayoutDimension::Auto => has_auto_minimum = true,
            crate::LayoutDimension::Fixed(0.0) => has_zero_minimum = true,
            _ => {}
        }
    }
    has_zero_minimum && has_auto_minimum
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum VisibleSpanMinimumMode {
    Zero,
    Auto,
    Mixed,
}

pub(super) fn visible_span_minimum_mode(
    input: &crate::LayoutInput,
    grid_id: crate::NodeId,
    index: &std::collections::BTreeMap<spinon_core::NodeId, usize>,
) -> Option<VisibleSpanMinimumMode> {
    let grid_index = index.get(&grid_id).copied()?;
    let grid = input
        .nodes()
        .get(grid_index)
        .filter(|node| node.id == grid_id)?;
    let mut has_zero_minimum = false;
    let mut has_auto_minimum = false;
    let mut visible_items = 0;
    let mut skipped_first_visible_item = false;
    for item_id in grid.children.iter().copied() {
        let item_index = index.get(&item_id).copied()?;
        let item = input
            .nodes()
            .get(item_index)
            .filter(|node| node.id == item_id)?;
        if item.style.display == crate::LayoutDisplay::None {
            continue;
        }
        if !skipped_first_visible_item {
            skipped_first_visible_item = true;
            continue;
        }
        visible_items += 1;
        match item.style.min_height {
            crate::LayoutDimension::Auto => has_auto_minimum = true,
            crate::LayoutDimension::Fixed(0.0) => has_zero_minimum = true,
            _ => return None,
        }
    }
    match (visible_items > 0, has_zero_minimum, has_auto_minimum) {
        (true, true, true) => Some(VisibleSpanMinimumMode::Mixed),
        (true, true, false) => Some(VisibleSpanMinimumMode::Zero),
        (true, false, true) => Some(VisibleSpanMinimumMode::Auto),
        _ => None,
    }
}

pub(super) fn auto_minimum_covers_last_row(
    input: &crate::LayoutInput,
    grid_id: crate::NodeId,
    index: &std::collections::BTreeMap<spinon_core::NodeId, usize>,
    row_count: usize,
) -> bool {
    let Some(last_row) = row_count.checked_sub(1) else {
        return false;
    };
    let Some(grid_index) = index.get(&grid_id).copied() else {
        return false;
    };
    let Some(grid) = input
        .nodes()
        .get(grid_index)
        .filter(|node| node.id == grid_id)
    else {
        return false;
    };

    grid.children.iter().copied().any(|item_id| {
        let Some(item_index) = index.get(&item_id).copied() else {
            return false;
        };
        let Some(item) = input
            .nodes()
            .get(item_index)
            .filter(|node| node.id == item_id)
        else {
            return false;
        };
        if item.style.display == crate::LayoutDisplay::None
            || item.style.min_height != crate::LayoutDimension::Auto
        {
            return false;
        }
        let Some(placement) = input.grid_items.get(&item_id) else {
            return false;
        };
        let crate::GridPlacementInput::Line(start_line) = &placement.row_start else {
            return false;
        };
        let Some(start) = start_line
            .checked_sub(1)
            .and_then(|line| usize::try_from(line).ok())
        else {
            return false;
        };
        let end = match &placement.row_end {
            crate::GridPlacementInput::Span(span) => usize::try_from(*span)
                .ok()
                .and_then(|span| start.checked_add(span)),
            crate::GridPlacementInput::Line(end_line) => end_line
                .checked_sub(1)
                .and_then(|line| usize::try_from(line).ok()),
            _ => None,
        };
        end.is_some_and(|end| start <= last_row && last_row < end)
    })
}

fn singleton_stretched_auto_row_index(
    container: &crate::GridContainerInput,
    row_count: usize,
) -> Option<usize> {
    let crate::GridAutoRows::TrackList(auto_rows) = &container.auto_rows else {
        return None;
    };
    if auto_rows.is_empty() {
        return None;
    }
    let stretched_rows = (container.rows.len()..row_count)
        .filter(|row| {
            matches!(
                auto_rows[(*row - container.rows.len()) % auto_rows.len()],
                crate::GridTrackSize::Auto
            )
        })
        .collect::<Vec<_>>();
    match stretched_rows.as_slice() {
        [row] => Some(*row),
        _ => None,
    }
}

fn mixed_span_stretch_rows_match_trace(
    row_size_units: &[i64],
    final_tracks: &[crate::LayoutGridTrackSizingTrackState],
    container: &crate::GridContainerInput,
    grid_height: f32,
) -> bool {
    if row_size_units.len() != final_tracks.len() {
        return false;
    }
    let Some(stretched_row) = singleton_stretched_auto_row_index(container, row_size_units.len())
    else {
        return false;
    };
    let Some(normalized_total_units) = sum_nonnegative_layout_units(row_size_units) else {
        return false;
    };
    let Some(grid_height_units) = blink_layout_unit_floor_units(grid_height) else {
        return false;
    };
    if normalized_total_units != grid_height_units {
        return false;
    }

    let mut non_stretched_delta = 0.0_f64;
    for (row, (units, track)) in row_size_units.iter().zip(final_tracks).enumerate() {
        if row == stretched_row {
            continue;
        }
        let delta = f64::from(blink_layout_unit_to_px(*units)) - f64::from(track.base_size);
        if delta.abs() > 0.02 {
            return false;
        }
        non_stretched_delta += delta;
    }

    // Blink rounds intrinsic rows to 1/64px before it assigns the remaining block size to
    // the singleton auto tail. That tail absorbs the other rows' rounding residual.
    let normalized_total = normalized_total_units as f64 / 64.0;
    let traced_total = final_tracks
        .iter()
        .map(|track| f64::from(track.base_size))
        .sum::<f64>();
    let expected_tail_delta = normalized_total - traced_total - non_stretched_delta;
    let actual_tail_delta = f64::from(blink_layout_unit_to_px(row_size_units[stretched_row]))
        - f64::from(final_tracks[stretched_row].base_size);
    (actual_tail_delta - expected_tail_delta).abs() <= 0.001
}

pub(super) fn snapped_rows_match_final_tracks(
    row_size_units: &[i64],
    final_tracks: &[crate::LayoutGridTrackSizingTrackState],
    container: &crate::GridContainerInput,
    grid_height: f32,
    allow_mixed_auto_tail_residual: bool,
) -> bool {
    if row_size_units.len() != final_tracks.len() {
        return false;
    }
    if allow_mixed_auto_tail_residual
        && singleton_stretched_auto_row_index(container, row_size_units.len()).is_some()
    {
        return mixed_span_stretch_rows_match_trace(
            row_size_units,
            final_tracks,
            container,
            grid_height,
        );
    }
    row_size_units
        .iter()
        .zip(final_tracks)
        .all(|(units, track)| (blink_layout_unit_to_px(*units) - track.base_size).abs() <= 0.02)
}

#[cfg(test)]
mod tests {
    use super::{VisibleSpanMinimumMode, has_mixed_span_minimum_modes, visible_span_minimum_mode};
    use crate::{
        LayoutDimension, LayoutDisplay, LayoutInput, LayoutNode, LayoutStyle, RootSizingPolicy,
        Viewport,
    };
    use spinon_core::NodeId;
    use std::collections::BTreeMap;

    fn id(value: u64) -> NodeId {
        NodeId::new(value).unwrap()
    }

    fn node_index(input: &LayoutInput) -> BTreeMap<NodeId, usize> {
        input
            .nodes
            .iter()
            .enumerate()
            .map(|(index, node)| (node.id, index))
            .collect()
    }

    fn input(zero_display: LayoutDisplay) -> (LayoutInput, NodeId) {
        let grid = id(1);
        let control = id(2);
        let zero = id(3);
        let auto = id(4);
        let control_style = LayoutStyle {
            display: LayoutDisplay::Block,
            ..LayoutStyle::default()
        };
        let zero_style = LayoutStyle {
            display: zero_display,
            min_height: LayoutDimension::Fixed(0.0),
            ..LayoutStyle::default()
        };
        let auto_style = LayoutStyle {
            display: LayoutDisplay::Block,
            min_height: LayoutDimension::Auto,
            ..LayoutStyle::default()
        };

        let input = LayoutInput {
            root: grid,
            revision: Default::default(),
            viewport: Viewport {
                width: 40.0,
                height: 220.0,
            },
            root_sizing: RootSizingPolicy::Match,
            nodes: vec![
                LayoutNode {
                    id: grid,
                    children: vec![control, zero, auto],
                    style: LayoutStyle {
                        display: LayoutDisplay::Grid,
                        ..LayoutStyle::default()
                    },
                },
                LayoutNode {
                    id: control,
                    children: Vec::new(),
                    style: control_style,
                },
                LayoutNode {
                    id: zero,
                    children: Vec::new(),
                    style: zero_style,
                },
                LayoutNode {
                    id: auto,
                    children: Vec::new(),
                    style: auto_style,
                },
            ],
            css_math: Vec::new(),
            positioning: BTreeMap::new(),
            grid_containers: BTreeMap::new(),
            grid_items: BTreeMap::new(),
            text_paragraphs: BTreeMap::new(),
        };
        (input, grid)
    }

    #[test]
    fn two_fit_mixed_minimum_selector_ignores_display_none_children() {
        let (hidden_zero, grid) = input(LayoutDisplay::None);
        let hidden_zero_index = node_index(&hidden_zero);
        assert!(!has_mixed_span_minimum_modes(
            &hidden_zero,
            grid,
            &hidden_zero_index
        ));
        assert_eq!(
            visible_span_minimum_mode(&hidden_zero, grid, &hidden_zero_index),
            Some(VisibleSpanMinimumMode::Auto)
        );

        let (mut hidden_leading, grid) = input(LayoutDisplay::Block);
        let hidden_id = id(5);
        hidden_leading.nodes[0].children.insert(0, hidden_id);
        hidden_leading.nodes.insert(
            1,
            LayoutNode {
                id: hidden_id,
                children: Vec::new(),
                style: LayoutStyle {
                    display: LayoutDisplay::None,
                    min_height: LayoutDimension::Fixed(0.0),
                    ..LayoutStyle::default()
                },
            },
        );
        let hidden_leading_index = node_index(&hidden_leading);
        assert!(has_mixed_span_minimum_modes(
            &hidden_leading,
            grid,
            &hidden_leading_index
        ));
        assert_eq!(
            visible_span_minimum_mode(&hidden_leading, grid, &hidden_leading_index),
            Some(VisibleSpanMinimumMode::Mixed)
        );

        let (visible_zero, grid) = input(LayoutDisplay::Block);
        let visible_zero_index = node_index(&visible_zero);
        assert_eq!(
            visible_span_minimum_mode(&visible_zero, grid, &visible_zero_index),
            Some(VisibleSpanMinimumMode::Mixed)
        );

        let (mut all_zero, grid) = input(LayoutDisplay::Block);
        all_zero
            .nodes
            .iter_mut()
            .find(|node| node.id == id(4))
            .expect("visible auto item exists")
            .style
            .min_height = LayoutDimension::Fixed(0.0);
        let all_zero_index = node_index(&all_zero);
        assert_eq!(
            visible_span_minimum_mode(&all_zero, grid, &all_zero_index),
            Some(VisibleSpanMinimumMode::Zero)
        );

        let (mut unsupported, grid) = input(LayoutDisplay::Block);
        unsupported
            .nodes
            .iter_mut()
            .find(|node| node.id == id(3))
            .expect("visible zero item exists")
            .style
            .min_height = LayoutDimension::Fixed(1.0);
        let unsupported_index = node_index(&unsupported);
        assert_eq!(
            visible_span_minimum_mode(&unsupported, grid, &unsupported_index),
            None
        );
    }
}
