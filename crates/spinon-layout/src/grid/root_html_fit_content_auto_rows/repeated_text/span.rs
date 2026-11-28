use super::*;

pub(super) fn supports_topology(input: &LayoutInput, items: &[NodeId]) -> bool {
    implicit_row_count(input, items).is_some()
}

pub(super) fn supports_one_fit_item_minimums(input: &LayoutInput, items: &[NodeId]) -> bool {
    let Some(control_id) = items.first() else {
        return false;
    };
    let Some(control) = input.nodes().iter().find(|node| node.id == *control_id) else {
        return false;
    };
    if control.style.min_height != LayoutDimension::Fixed(0.0) {
        return false;
    }
    items.iter().copied().skip(1).all(|item_id| {
        input
            .nodes()
            .iter()
            .find(|node| node.id == item_id)
            .is_some_and(|item| {
                matches!(
                    item.style.min_height,
                    LayoutDimension::Fixed(0.0) | LayoutDimension::Auto
                )
            })
    })
}

pub(super) fn implicit_row_count(input: &LayoutInput, items: &[NodeId]) -> Option<usize> {
    if !matches!(items.len(), 3..=6) {
        return None;
    }
    let first = input.nodes().iter().find(|node| node.id == items[0])?;
    let first_placement = input.grid_items.get(&items[0])?;
    if !first.children.is_empty()
        || first_placement.row_start != GridPlacementInput::Line(1)
        || first_placement.row_end != GridPlacementInput::Line(2)
        || first_placement.column_start != GridPlacementInput::Line(1)
        || first_placement.column_end != GridPlacementInput::Line(2)
    {
        return None;
    }

    let mut placements = Vec::<(i32, u32)>::with_capacity(items.len() - 1);
    for item_id in items.iter().copied().skip(1) {
        let item = input.nodes().iter().find(|node| node.id == item_id)?;
        let placement = input.grid_items.get(&item_id)?;
        if placement.column_start != GridPlacementInput::Line(1)
            || placement.column_end != GridPlacementInput::Line(2)
        {
            return None;
        }
        let kind = match (&placement.row_start, &placement.row_end) {
            (GridPlacementInput::Line(start @ 2..=6), GridPlacementInput::Span(span @ 2..=3)) => {
                (*start, *span)
            }
            _ => return None,
        };
        let [payload] = item.children.as_slice() else {
            return None;
        };
        if !has_supported_text(input, *payload) {
            return None;
        }
        placements.push(kind);
    }

    let count = |candidate| {
        placements
            .iter()
            .filter(|placement| **placement == candidate)
            .count()
    };
    let exact = |expected: &[(i32, u32)]| {
        placements.len() == expected.len()
            && expected.iter().all(|placement| count(*placement) == 1)
    };
    if exact(&[(2, 2), (3, 2)]) || exact(&[(2, 2), (3, 2), (2, 3)]) {
        Some(3)
    } else if exact(&[(2, 2), (3, 2), (4, 2), (5, 2), (6, 2)])
        || exact(&[(2, 2), (3, 2), (4, 3), (5, 3)])
    {
        Some(6)
    } else {
        None
    }
}

pub(super) fn normalize_layout_frames(
    input: &LayoutInput,
    output: &mut crate::LayoutOutput,
    grid_id: NodeId,
    container: &crate::GridContainerInput,
    items: &[NodeId],
    index: &BTreeMap<NodeId, usize>,
    positive_implicit_rows: usize,
) -> Result<(), LayoutError> {
    let unsupported_trace = || LayoutError::UnsupportedGridContainerStyle {
        node: grid_id,
        property: "C11.4 repeated text row-span track trace",
    };
    let grid_frame = output
        .frames
        .get(&grid_id)
        .copied()
        .ok_or(LayoutError::MissingComputedLayout(grid_id))?;
    let Some(grid_node_index) = index.get(&grid_id).copied() else {
        return Err(unsupported_trace());
    };
    let Some(grid_node) = input.nodes().get(grid_node_index) else {
        return Err(unsupported_trace());
    };
    let grid_border = grid_node.style.border;
    let content_frame = crate::LayoutFrame {
        x: grid_frame.x + grid_border.left,
        y: grid_frame.y + grid_border.top,
        width: grid_frame.width - grid_border.left - grid_border.right,
        height: grid_frame.height - grid_border.top - grid_border.bottom,
    };
    let expected_track_count = positive_implicit_rows + 1;
    let Some(row_sizes) = final_row_track_sizes(output, grid_id, positive_implicit_rows) else {
        return Err(unsupported_trace());
    };
    if row_sizes.len() != expected_track_count {
        return Err(unsupported_trace());
    }
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    let Some((snapped_row_size_units, row_normalization_trace)) =
        blink_layout_unit_distribute_rows_with_diagnostic(
            input,
            index,
            container,
            output,
            grid_id,
            content_frame,
            &row_sizes,
        )
    else {
        return Err(unsupported_trace());
    };
    #[cfg(not(feature = "c11-4-grid-track-sizing-fixture-test"))]
    let Some(snapped_row_size_units) = blink_layout_unit_distribute_rows(
        input,
        index,
        container,
        output,
        grid_id,
        content_frame,
        &row_sizes,
    ) else {
        return Err(unsupported_trace());
    };
    if snapped_row_size_units.len() != row_sizes.len() {
        return Err(unsupported_trace());
    }
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    {
        let trace = output
            .grid_track_sizing_traces
            .iter_mut()
            .find(|trace| trace.node == grid_id)
            .ok_or_else(unsupported_trace)?;
        trace.row_normalization_trace = Some(row_normalization_trace);
    }

    let mut raw_row_offsets = Vec::with_capacity(row_sizes.len() + 1);
    raw_row_offsets.push(0.0_f32);
    for &row_size in &row_sizes {
        let next = raw_row_offsets.last().copied().unwrap_or_default() + row_size;
        raw_row_offsets.push(next);
    }
    let snapped_row_offsets =
        super::track_trace::checked_layout_unit_prefix_sums(&snapped_row_size_units)
            .ok_or_else(unsupported_trace)?;

    let mut adjustments = Vec::with_capacity(items.len());
    for item_id in items.iter().copied() {
        let placement = input
            .grid_items
            .get(&item_id)
            .ok_or_else(unsupported_trace)?;
        let (row_start, row_end) = match (&placement.row_start, &placement.row_end) {
            (GridPlacementInput::Line(1), GridPlacementInput::Line(2)) => (0_usize, 1_usize),
            (GridPlacementInput::Line(start), GridPlacementInput::Span(span))
                if *start > 0 && *span > 0 =>
            {
                let start = usize::try_from(*start - 1).map_err(|_| unsupported_trace())?;
                let end = start
                    .checked_add(usize::try_from(*span).map_err(|_| unsupported_trace())?)
                    .ok_or_else(unsupported_trace)?;
                (start, end)
            }
            _ => return Err(unsupported_trace()),
        };
        if row_start >= row_end || row_end >= raw_row_offsets.len() {
            return Err(unsupported_trace());
        }
        let frame = output
            .frames
            .get(&item_id)
            .copied()
            .ok_or(LayoutError::MissingComputedLayout(item_id))?;
        let expected_raw_top = content_frame.y + raw_row_offsets[row_start];
        let expected_raw_height = raw_row_offsets[row_end] - raw_row_offsets[row_start];
        if (frame.y - expected_raw_top).abs() > 0.01
            || (frame.height - expected_raw_height).abs() > 0.01
        {
            return Err(unsupported_trace());
        }
        let snapped_top = content_frame.y + blink_layout_unit_to_px(snapped_row_offsets[row_start]);
        let snapped_height =
            blink_layout_unit_to_px(snapped_row_offsets[row_end] - snapped_row_offsets[row_start]);
        let delta_y = snapped_top - frame.y;

        let mut descendants = Vec::new();
        let mut pending = vec![item_id];
        while let Some(node_id) = pending.pop() {
            descendants.push(node_id);
            if let Some(&node_index) = index.get(&node_id) {
                pending.extend(input.nodes()[node_index].children.iter().copied());
            }
        }
        adjustments.push((item_id, delta_y, snapped_height, descendants));
    }

    for (item_id, delta_y, snapped_height, descendants) in adjustments {
        for node_id in descendants {
            if let Some(frame) = output.frames.get_mut(&node_id) {
                frame.y += delta_y;
                if node_id == item_id {
                    frame.height = snapped_height;
                }
            }
            if let Some(frame) = output.flow_frames.get_mut(&node_id) {
                frame.y += delta_y;
                if node_id == item_id {
                    frame.height = snapped_height;
                }
            }
        }
    }
    Ok(())
}

fn final_row_track_sizes(
    output: &crate::LayoutOutput,
    grid_id: NodeId,
    positive_implicit_rows: usize,
) -> Option<Vec<f32>> {
    let mut traces = output
        .grid_track_sizing_traces
        .iter()
        .filter(|trace| trace.node == grid_id);
    let trace = traces.next()?;
    if traces.next().is_some()
        || trace.used_rows.explicit_track_count != 1
        || trace.used_rows.negative_implicit_track_count != 0
        || usize::from(trace.used_rows.positive_implicit_track_count) != positive_implicit_rows
        || !trace.used_rows.collapsed_track_indices.is_empty()
    {
        return None;
    }
    let pass = trace
        .passes
        .iter()
        .filter(|pass| pass.axis == crate::LayoutGridTrackSizingAxis::Rows)
        .max_by_key(|pass| pass.sequence)?;
    let final_stage = pass.stages.last()?;
    let tracks = final_stage
        .tracks
        .iter()
        .filter(|track| !track.is_gutter)
        .collect::<Vec<_>>();
    if tracks.len() != positive_implicit_rows + 1
        || tracks.iter().enumerate().any(|(index, track)| {
            usize::from(track.internal_index) != index * 2 + 1
                || track.is_collapsed
                || !track.base_size.is_finite()
                || track.base_size < 0.0
        })
    {
        return None;
    }
    Some(tracks.into_iter().map(|track| track.base_size).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        GridAutoRows, GridContainerInput, GridItemInput, GridPlacementInput, GridPlacementMode,
        GridTrackLengthPercentage, GridTrackSize, LayoutGridTrackSizingPassTrace,
        LayoutGridTrackSizingResolvedAxis, LayoutGridTrackSizingStageTrace,
        LayoutGridTrackSizingTrackState, LayoutInputRevision, LayoutNode, LayoutSourceRevision,
        LayoutStyle, RootSizingPolicy, Viewport,
    };
    use spinon_core::{EnvironmentRevision, NodeId, Revision, StyleRevision};
    use std::collections::BTreeMap;

    fn id(value: u64) -> NodeId {
        NodeId::new(value).unwrap()
    }

    fn input(grid: NodeId, item: NodeId) -> LayoutInput {
        LayoutInput {
            root: grid,
            revision: LayoutInputRevision::new(
                LayoutSourceRevision::Tree(Revision::default()),
                StyleRevision::default(),
                EnvironmentRevision::default(),
            ),
            viewport: Viewport {
                width: 40.0,
                height: 220.0,
            },
            root_sizing: RootSizingPolicy::Match,
            nodes: vec![
                LayoutNode {
                    id: grid,
                    children: vec![item],
                    style: LayoutStyle::default(),
                },
                LayoutNode {
                    id: item,
                    children: Vec::new(),
                    style: LayoutStyle::default(),
                },
            ],
            css_math: Vec::new(),
            positioning: BTreeMap::new(),
            grid_containers: BTreeMap::new(),
            grid_items: BTreeMap::new(),
            text_paragraphs: BTreeMap::new(),
        }
    }

    fn row_span_input(grid: NodeId, item: NodeId) -> LayoutInput {
        let mut input = input(grid, item);
        input.grid_items.insert(
            item,
            GridItemInput {
                row_start: GridPlacementInput::Line(2),
                row_end: GridPlacementInput::Span(2),
                column_start: GridPlacementInput::Line(1),
                column_end: GridPlacementInput::Line(2),
            },
        );
        input
    }

    fn node_index(input: &LayoutInput) -> BTreeMap<NodeId, usize> {
        input
            .nodes
            .iter()
            .enumerate()
            .map(|(index, node)| (node.id, index))
            .collect()
    }

    fn row_span_container() -> GridContainerInput {
        GridContainerInput {
            rows: vec![GridTrackSize::LengthPx(10.0)],
            auto_rows: GridAutoRows::TrackList(vec![
                GridTrackSize::FitContent(GridTrackLengthPercentage::LengthPx(0.0)),
                GridTrackSize::FitContent(GridTrackLengthPercentage::Percentage(0.0)),
                GridTrackSize::MinContent,
                GridTrackSize::MinContent,
                GridTrackSize::MaxContent,
                GridTrackSize::Auto,
            ]),
            placement_mode: GridPlacementMode::RootHtmlFitContentAutoRowsV1,
            ..GridContainerInput::default()
        }
    }

    fn output(
        grid: NodeId,
        item: NodeId,
        traces: Vec<LayoutGridTrackSizingTrace>,
    ) -> crate::LayoutOutput {
        let mut output = crate::LayoutOutput::default();
        output.frames.insert(
            grid,
            crate::LayoutFrame {
                x: 0.0,
                y: 0.0,
                width: 40.0,
                height: 220.0,
            },
        );
        output.frames.insert(
            item,
            crate::LayoutFrame {
                x: 0.0,
                y: 10.0,
                width: 40.0,
                height: 20.0,
            },
        );
        output.flow_frames = output.frames.clone();
        output.grid_track_sizing_traces = traces;
        output
    }

    fn trace(grid: NodeId, row_sizes: &[f32]) -> LayoutGridTrackSizingTrace {
        let tracks = row_sizes
            .iter()
            .enumerate()
            .map(|(index, base_size)| LayoutGridTrackSizingTrackState {
                internal_index: (index as u16) * 2 + 1,
                is_gutter: false,
                is_collapsed: false,
                base_size: *base_size,
                growth_limit: Some(*base_size),
                infinitely_growable: false,
            })
            .collect::<Vec<_>>();
        LayoutGridTrackSizingTrace {
            node: grid,
            passes: vec![LayoutGridTrackSizingPassTrace {
                sequence: 1,
                axis: crate::LayoutGridTrackSizingAxis::Rows,
                stages: vec![
                    LayoutGridTrackSizingStageTrace {
                        stage: crate::LayoutGridTrackSizingStageKind::Initialize,
                        tracks: tracks.clone(),
                    },
                    LayoutGridTrackSizingStageTrace {
                        stage: crate::LayoutGridTrackSizingStageKind::IntrinsicSizingComplete,
                        tracks: tracks.clone(),
                    },
                    LayoutGridTrackSizingStageTrace {
                        stage: crate::LayoutGridTrackSizingStageKind::MaximizeTracks,
                        tracks: tracks.clone(),
                    },
                    LayoutGridTrackSizingStageTrace {
                        stage: crate::LayoutGridTrackSizingStageKind::ExpandFlexibleTracks,
                        tracks: tracks.clone(),
                    },
                    LayoutGridTrackSizingStageTrace {
                        stage: crate::LayoutGridTrackSizingStageKind::StretchAutoTracks {
                            applied: false,
                        },
                        tracks,
                    },
                ],
                contributions: Vec::new(),
                #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
                fixture_phase: None,
                #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
                fixture_auto_repeat_count: None,
                #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
                auto_repeat_count: None,
                #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
                fixture_percentage_basis: None,
            }],
            used_columns: LayoutGridTrackSizingResolvedAxis::default(),
            used_rows: LayoutGridTrackSizingResolvedAxis {
                used_track_list: row_sizes
                    .iter()
                    .map(|size| format!("{size}px"))
                    .collect::<Vec<_>>()
                    .join(" "),
                explicit_track_count: 1,
                negative_implicit_track_count: 0,
                positive_implicit_track_count: u16::try_from(row_sizes.len() - 1).unwrap(),
                collapsed_track_indices: Vec::new(),
            },
            #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
            row_normalization_trace: None,
        }
    }

    fn assert_trace_error_is_atomic(
        traces: Vec<LayoutGridTrackSizingTrace>,
        positive_implicit_rows: usize,
    ) {
        let grid = id(1);
        let item = id(2);
        let input = row_span_input(grid, item);
        let index = node_index(&input);
        let mut output = output(grid, item, traces);
        let frames_before = output.frames.clone();
        let flow_frames_before = output.flow_frames.clone();
        let error = normalize_layout_frames(
            &input,
            &mut output,
            grid,
            &row_span_container(),
            &[item],
            &index,
            positive_implicit_rows,
        )
        .expect_err("missing or inconsistent row trace must fail closed");
        assert!(matches!(
            error,
            LayoutError::UnsupportedGridContainerStyle {
                property: "C11.4 repeated text row-span track trace",
                ..
            }
        ));
        assert_eq!(output.frames, frames_before, "frames remain unpublished");
        assert_eq!(
            output.flow_frames, flow_frames_before,
            "flow frames remain unpublished"
        );
    }

    #[test]
    fn repeated_text_row_span_missing_or_stale_owner_trace_rejects_atomically() {
        assert_trace_error_is_atomic(Vec::new(), 3);
        assert_trace_error_is_atomic(vec![trace(id(99), &[10.0, 0.0, 20.0, 15.0])], 3);
    }

    #[test]
    fn repeated_text_row_span_wrong_track_count_or_internal_index_rejects_atomically() {
        assert_trace_error_is_atomic(vec![trace(id(1), &[10.0, 0.0, 20.0])], 3);
        let mut mismatched = trace(id(1), &[10.0, 0.0, 20.0, 15.0]);
        mismatched.passes[0].stages[1].tracks[2].internal_index = 17;
        assert_trace_error_is_atomic(vec![mismatched], 3);
    }

    fn assert_row_span_trace_rejects_atomically(trace: LayoutGridTrackSizingTrace) {
        let grid = id(1);
        let item = id(2);
        let input = row_span_input(grid, item);
        let index = node_index(&input);
        let mut output = output(grid, item, vec![trace]);
        let frames_before = output.frames.clone();
        let flow_frames_before = output.flow_frames.clone();
        let error = super::normalize_layout_frames(
            &input,
            &mut output,
            grid,
            &row_span_container(),
            &[item],
            &index,
            3,
        )
        .expect_err("malformed row-span stages must fail before frame normalization");
        assert!(matches!(
            error,
            LayoutError::UnsupportedGridContainerStyle {
                property: "C11.4 repeated text row-span track trace",
                ..
            }
        ));
        assert_eq!(output.frames, frames_before, "frames remain unpublished");
        assert_eq!(
            output.flow_frames, flow_frames_before,
            "flow frames remain unpublished"
        );
    }

    #[test]
    fn repeated_text_row_span_duplicate_same_owner_trace_rejects_atomically() {
        let trace = trace(id(1), &[10.0, 0.0, 20.0, 15.0]);
        assert_trace_error_is_atomic(vec![trace.clone(), trace], 3);
    }

    #[test]
    fn repeated_text_row_span_missing_required_stage_rejects_atomically() {
        let mut trace = trace(id(1), &[10.0, 0.0, 20.0, 15.0]);
        trace.passes[0]
            .stages
            .retain(|stage| stage.stage != crate::LayoutGridTrackSizingStageKind::MaximizeTracks);
        assert_row_span_trace_rejects_atomically(trace);
    }

    #[test]
    fn repeated_text_row_span_duplicate_intrinsic_stage_rejects_atomically() {
        let mut trace = trace(id(1), &[10.0, 0.0, 20.0, 15.0]);
        let intrinsic_stage = trace.passes[0].stages[1].clone();
        trace.passes[0].stages.insert(2, intrinsic_stage);
        assert_row_span_trace_rejects_atomically(trace);
    }

    #[test]
    fn repeated_text_row_span_reordered_final_stage_rejects_atomically() {
        let mut trace = trace(id(1), &[10.0, 0.0, 20.0, 15.0]);
        trace.passes[0].stages.swap(3, 4);
        assert_row_span_trace_rejects_atomically(trace);
    }

    #[test]
    fn repeated_text_row_span_stale_output_revision_rejects_atomically() {
        let grid = id(1);
        let item = id(2);
        let mut input = input(grid, item);
        input.revision = LayoutInputRevision::new(
            LayoutSourceRevision::Tree(Revision::default()),
            StyleRevision::INITIAL.checked_next().unwrap(),
            EnvironmentRevision::default(),
        );
        input.grid_containers.insert(grid, row_span_container());
        let mut output = output(grid, item, Vec::new());
        let frames_before = output.frames.clone();
        let flow_frames_before = output.flow_frames.clone();
        let error = super::super::normalize_layout_frames(&input, &mut output)
            .expect_err("stale trace revision must fail before row-span frames are published");
        assert!(matches!(
            error,
            LayoutError::UnsupportedGridContainerStyle {
                property: "C11.4 repeated text track trace",
                ..
            }
        ));
        assert_eq!(output.frames, frames_before, "frames remain unpublished");
        assert_eq!(
            output.flow_frames, flow_frames_before,
            "flow frames remain unpublished"
        );
    }

    #[test]
    fn repeated_text_row_span_later_item_error_does_not_partially_adjust_earlier_frames() {
        let grid = id(1);
        let first_item = id(2);
        let second_item = id(3);
        let row_sizes = [10.0, 0.503, 20.0, 15.0];
        let mut container = row_span_container();
        let GridAutoRows::TrackList(auto_rows) = &mut container.auto_rows else {
            unreachable!("row-span test container uses a repeated track list");
        };
        auto_rows[0] = GridTrackSize::FitContent(GridTrackLengthPercentage::LengthPx(100.0));
        auto_rows[1] = GridTrackSize::FitContent(GridTrackLengthPercentage::Percentage(100.0));
        let mut input = row_span_input(grid, first_item);
        input.nodes[0].children.push(second_item);
        input.nodes.push(LayoutNode {
            id: second_item,
            children: Vec::new(),
            style: LayoutStyle::default(),
        });
        input.grid_items.insert(
            second_item,
            GridItemInput {
                row_start: GridPlacementInput::Line(3),
                row_end: GridPlacementInput::Span(2),
                column_start: GridPlacementInput::Line(1),
                column_end: GridPlacementInput::Line(2),
            },
        );
        let index = node_index(&input);
        let mut trace = trace(grid, &row_sizes);
        for stage in &mut trace.passes[0].stages {
            for track in &mut stage.tracks {
                track.growth_limit = Some(100.0);
            }
        }
        let mut output = output(grid, first_item, vec![trace]);
        output.frames.insert(
            first_item,
            crate::LayoutFrame {
                x: 0.0,
                y: 10.0,
                width: 40.0,
                height: 20.503,
            },
        );
        output.flow_frames = output.frames.clone();
        output.frames.insert(
            second_item,
            crate::LayoutFrame {
                x: 0.0,
                y: 100.0,
                width: 40.0,
                height: 35.0,
            },
        );
        output.flow_frames = output.frames.clone();

        let mut first_only_output = output.clone();
        normalize_layout_frames(
            &input,
            &mut first_only_output,
            grid,
            &container,
            &[first_item],
            &index,
            3,
        )
        .expect("first item has a valid raw frame and trace");
        assert_ne!(
            first_only_output.frames[&first_item], output.frames[&first_item],
            "the first item would receive a snapped adjustment before the later error"
        );

        let frames_before = output.frames.clone();
        let flow_frames_before = output.flow_frames.clone();
        assert!(
            normalize_layout_frames(
                &input,
                &mut output,
                grid,
                &container,
                &[first_item, second_item],
                &index,
                3,
            )
            .is_err()
        );
        assert_eq!(output.frames, frames_before, "frames remain unpublished");
        assert_eq!(
            output.flow_frames, flow_frames_before,
            "flow frames remain unpublished"
        );
    }

    #[test]
    fn repeated_text_row_span_trace_accepts_only_the_expected_three_or_six_rows() {
        let grid = id(1);
        for (positive_implicit_rows, row_sizes) in [
            (3, vec![10.0, 0.0, 20.0, 15.0]),
            (6, vec![10.0, 2.0, 4.0, 6.0, 8.0, 10.0, 12.0]),
        ] {
            let mut output = crate::LayoutOutput::default();
            output
                .grid_track_sizing_traces
                .push(trace(grid, &row_sizes));
            assert_eq!(
                final_row_track_sizes(&output, grid, positive_implicit_rows),
                Some(row_sizes.clone()),
                "expected {positive_implicit_rows} positive implicit rows"
            );
            assert_eq!(
                final_row_track_sizes(
                    &output,
                    grid,
                    if positive_implicit_rows == 3 { 6 } else { 3 }
                ),
                None,
                "a trace for a different topology must fail closed"
            );
        }
    }
}
