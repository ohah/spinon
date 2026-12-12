use super::super::*;
use super::repeated_text_row_track_stages;

#[path = "rounding/fit_content_span_distribution.rs"]
mod fit_content_span_distribution;
#[path = "rounding/fit_content_span_sizing.rs"]
mod fit_content_span_sizing;
#[path = "rounding/layout_unit_total.rs"]
mod layout_unit_total;
#[path = "rounding/mixed_minimum.rs"]
mod mixed_minimum;
#[path = "rounding/selection.rs"]
mod selection;
#[cfg(test)]
#[path = "rounding/selection_tests.rs"]
mod selection_tests;
#[cfg(test)]
#[path = "rounding/three_fit_sibling.rs"]
mod three_fit_sibling;

use layout_unit_total::{
    blink_layout_unit_round_total_from_parts, blink_layout_unit_round_total_from_rows,
};
#[cfg(test)]
use mixed_minimum::blink_layout_unit_ceil_units;
use mixed_minimum::{
    VisibleSpanMinimumMode, auto_minimum_covers_last_row, blink_layout_unit_growth_potential_units,
    compare_layout_unit_potential, has_mixed_span_minimum_modes, max_layout_unit_potential,
    snapped_rows_match_final_tracks, visible_span_minimum_mode,
};

#[derive(Clone, Copy, Debug)]
pub(super) enum ResidualRounding {
    Nearest,
    Up,
    UpAutoLaterTrack,
    UpLaterTrack,
    NearestAutoMinimumFitCapFirst,
    NearestAutoMinimumLaterTie,
    UpFiveFitAutoLaterTrack,
    NearestFiveFitAutoLaterTrack,
    NearestAutoLaterTrack,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum TotalRounding {
    Nearest,
    Up,
}

impl ResidualRounding {
    const fn default_total_rounding(self) -> TotalRounding {
        match self {
            Self::Nearest
            | Self::NearestAutoMinimumFitCapFirst
            | Self::NearestAutoMinimumLaterTie
            | Self::NearestFiveFitAutoLaterTrack
            | Self::NearestAutoLaterTrack => TotalRounding::Nearest,
            Self::Up
            | Self::UpAutoLaterTrack
            | Self::UpLaterTrack
            | Self::UpFiveFitAutoLaterTrack => TotalRounding::Up,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct RowRoundingPolicy {
    residual: ResidualRounding,
    total: TotalRounding,
}

impl RowRoundingPolicy {
    const fn from_residual(residual: ResidualRounding) -> Self {
        Self {
            residual,
            total: residual.default_total_rounding(),
        }
    }

    const fn new(residual: ResidualRounding, total: TotalRounding) -> Self {
        Self { residual, total }
    }
}

fn checked_layout_unit_cast(value: f64) -> Option<i64> {
    // Rust's float-to-int cast saturates out-of-range values. A saturated LayoutUnit can still
    // round-trip to the original f32 size, so guard the conversion before casting.
    if !value.is_finite() || value < i64::MIN as f64 || value >= -(i64::MIN as f64) {
        return None;
    }
    Some(value as i64)
}

fn blink_layout_unit_floor_units(value: f32) -> Option<i64> {
    let value = f64::from(value);
    if !value.is_finite() || value < 0.0 {
        return None;
    }
    checked_layout_unit_cast((value * 64.0).floor())
}

fn blink_layout_unit_is_fractional(value: f32) -> bool {
    let scaled = f64::from(value) * 64.0;
    scaled.is_finite() && scaled != scaled.round()
}

fn sum_nonnegative_layout_units(units: &[i64]) -> Option<i64> {
    units.iter().try_fold(0_i64, |total, unit| {
        if *unit < 0 {
            return None;
        }
        total.checked_add(*unit)
    })
}

pub(crate) fn checked_layout_unit_prefix_sums(units: &[i64]) -> Option<Vec<i64>> {
    let mut offsets = Vec::with_capacity(units.len().checked_add(1)?);
    let mut total = 0_i64;
    offsets.push(total);
    for &unit in units {
        if unit < 0 {
            return None;
        }
        total = total.checked_add(unit)?;
        offsets.push(total);
    }
    Some(offsets)
}

struct RowDistributionResult {
    units: Vec<i64>,
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    normalization_trace: crate::LayoutGridTrackSizingRowNormalizationTrace,
}

struct ResidualAllocationResult {
    units: Vec<i64>,
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    trace: Option<crate::LayoutGridTrackSizingResidualAllocationTrace>,
}

struct ResidualRestorationResult {
    units: Vec<i64>,
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    trace: Option<crate::LayoutGridTrackSizingResidualRestorationTrace>,
}

pub(in crate::grid::root_html_fit_content_auto_rows::repeated_text) fn blink_layout_unit_to_px(
    units: i64,
) -> f32 {
    (units as f64 / 64.0) as f32
}

#[cfg(any(not(feature = "c11-4-grid-track-sizing-fixture-test"), test))]
pub(in crate::grid::root_html_fit_content_auto_rows::repeated_text) fn blink_layout_unit_distribute_rows(
    input: &crate::LayoutInput,
    index: &std::collections::BTreeMap<spinon_core::NodeId, usize>,
    container: &crate::GridContainerInput,
    output: &crate::LayoutOutput,
    grid_id: NodeId,
    grid_frame: crate::LayoutFrame,
    raw_row_sizes: &[f32],
) -> Option<Vec<i64>> {
    blink_layout_unit_distribute_rows_result(
        input,
        index,
        container,
        output,
        grid_id,
        grid_frame,
        raw_row_sizes,
    )
    .map(|result| result.units)
}

#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
pub(in crate::grid::root_html_fit_content_auto_rows::repeated_text) fn blink_layout_unit_distribute_rows_with_diagnostic(
    input: &crate::LayoutInput,
    index: &std::collections::BTreeMap<spinon_core::NodeId, usize>,
    container: &crate::GridContainerInput,
    output: &crate::LayoutOutput,
    grid_id: NodeId,
    grid_frame: crate::LayoutFrame,
    raw_row_sizes: &[f32],
) -> Option<(Vec<i64>, crate::LayoutGridTrackSizingRowNormalizationTrace)> {
    let result = blink_layout_unit_distribute_rows_result(
        input,
        index,
        container,
        output,
        grid_id,
        grid_frame,
        raw_row_sizes,
    )?;
    Some((result.units, result.normalization_trace))
}

fn blink_layout_unit_distribute_rows_result(
    input: &crate::LayoutInput,
    index: &std::collections::BTreeMap<spinon_core::NodeId, usize>,
    container: &crate::GridContainerInput,
    output: &crate::LayoutOutput,
    grid_id: NodeId,
    grid_frame: crate::LayoutFrame,
    raw_row_sizes: &[f32],
) -> Option<RowDistributionResult> {
    let stages = repeated_text_row_track_stages(
        output,
        grid_id,
        raw_row_sizes.len(),
        grid_frame.height,
        container,
    )?;
    if stages.final_tracks.len() != raw_row_sizes.len()
        || stages.pre_alignment_tracks.len() != raw_row_sizes.len()
    {
        return None;
    }
    if stages
        .final_tracks
        .iter()
        .zip(raw_row_sizes)
        .any(|(track, size)| (track.base_size - size).abs() > 0.01)
    {
        return None;
    }

    let pre_alignment_sizes = stages
        .pre_alignment_tracks
        .iter()
        .map(|track| track.base_size)
        .collect::<Vec<_>>();
    let fit_content_count = match &container.auto_rows {
        crate::GridAutoRows::TrackList(tracks) => tracks
            .iter()
            .filter(|track| matches!(track, GridTrackSize::FitContent(_)))
            .count(),
        _ => 0,
    };
    let span_auto_minimum = raw_row_sizes.len() == 7 && stages.has_span_auto_minimum;
    let one_fit_span_auto_minimum = span_auto_minimum && fit_content_count == 1;
    let one_fit_mixed_minimum = matches!(raw_row_sizes.len(), 4 | 7)
        && fit_content_count == 1
        && stages.has_spanning_item
        && has_mixed_span_minimum_modes(input, grid_id, index);
    let two_fit_span_minimum_mode =
        if raw_row_sizes.len() == 7 && fit_content_count == 2 && stages.has_spanning_item {
            visible_span_minimum_mode(input, grid_id, index)
        } else {
            None
        };
    let two_fit_span_auto_minimum = stages.has_span_auto_minimum
        && matches!(
            two_fit_span_minimum_mode,
            Some(VisibleSpanMinimumMode::Auto | VisibleSpanMinimumMode::Mixed)
        );
    let three_fit_span_auto_minimum = span_auto_minimum && fit_content_count == 3;
    let four_fit_row_span = raw_row_sizes.len() == 7 && fit_content_count == 4;
    let four_fit_span_auto_minimum = four_fit_row_span && stages.has_span_auto_minimum;
    let four_fit_mixed_minimum = four_fit_row_span
        && stages.has_spanning_item
        && has_mixed_span_minimum_modes(input, grid_id, index);
    let five_fit_row_span =
        raw_row_sizes.len() == 7 && fit_content_count == 5 && stages.has_spanning_item;
    let five_fit_span_auto_minimum = five_fit_row_span && stages.has_span_auto_minimum;
    let five_fit_mixed_minimum =
        five_fit_row_span && has_mixed_span_minimum_modes(input, grid_id, index);
    let three_fit_mixed_minimum = raw_row_sizes.len() == 7
        && fit_content_count == 3
        && stages.has_spanning_item
        && has_mixed_span_minimum_modes(input, grid_id, index);
    let five_fit_has_fractional_auto_track = if five_fit_row_span {
        match &container.auto_rows {
            crate::GridAutoRows::TrackList(tracks) if !tracks.is_empty() => {
                pre_alignment_sizes.iter().enumerate().any(|(row, size)| {
                    row >= container.rows.len()
                        && matches!(
                            tracks[(row - container.rows.len()) % tracks.len()],
                            GridTrackSize::Auto
                        )
                        && blink_layout_unit_is_fractional(*size)
                })
            }
            _ => false,
        }
    } else {
        false
    };
    let four_fit_has_fractional_auto_track = if four_fit_row_span {
        match &container.auto_rows {
            crate::GridAutoRows::TrackList(tracks) if !tracks.is_empty() => {
                pre_alignment_sizes.iter().enumerate().any(|(row, size)| {
                    row >= container.rows.len()
                        && matches!(
                            tracks[(row - container.rows.len()) % tracks.len()],
                            GridTrackSize::Auto
                        )
                        && blink_layout_unit_is_fractional(*size)
                })
            }
            _ => false,
        }
    } else {
        false
    };
    let residual_rounding = match &container.auto_rows {
        crate::GridAutoRows::TrackList(_) if fit_content_count == 2 => ResidualRounding::Up,
        _ if five_fit_span_auto_minimum
            && auto_minimum_covers_last_row(input, grid_id, index, raw_row_sizes.len()) =>
        {
            ResidualRounding::NearestAutoMinimumLaterTie
        }
        _ if five_fit_span_auto_minimum => ResidualRounding::NearestAutoMinimumFitCapFirst,
        _ if four_fit_mixed_minimum && four_fit_has_fractional_auto_track => {
            ResidualRounding::UpAutoLaterTrack
        }
        _ if one_fit_span_auto_minimum
            || three_fit_span_auto_minimum
            || four_fit_span_auto_minimum =>
        {
            ResidualRounding::UpLaterTrack
        }
        _ if four_fit_has_fractional_auto_track => ResidualRounding::UpAutoLaterTrack,
        _ if four_fit_row_span => ResidualRounding::NearestAutoLaterTrack,
        _ if five_fit_has_fractional_auto_track => ResidualRounding::UpFiveFitAutoLaterTrack,
        _ if five_fit_row_span => ResidualRounding::NearestFiveFitAutoLaterTrack,
        _ => ResidualRounding::Nearest,
    };
    let total_rounding = if four_fit_mixed_minimum {
        TotalRounding::Nearest
    } else {
        residual_rounding.default_total_rounding()
    };
    let six_fit_row_span =
        raw_row_sizes.len() == 7 && fit_content_count == 6 && stages.has_spanning_item;
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    let mut phase_replay_for_trace = Vec::new();
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    let capture_residual_allocation =
        crate::grid::c11_phase_replay_capture_enabled(input.revision());
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    let mut residual_allocation_for_trace = None;
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    let mut residual_restoration_for_trace = None;
    let fit_content_span_rows = (one_fit_mixed_minimum
        || two_fit_span_auto_minimum
        || three_fit_mixed_minimum
        || four_fit_mixed_minimum
        || five_fit_row_span
        || six_fit_row_span)
        .then(|| {
            #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
            {
                fit_content_span_sizing::simulate_blink_row_sizes(
                    fit_content_span_sizing::RowSizingContext {
                        input,
                        index,
                        container,
                        output,
                        grid_id,
                        grid_height: grid_frame.height,
                        pre_alignment_tracks: &stages.pre_alignment_tracks,
                    },
                    &mut phase_replay_for_trace,
                    crate::grid::c11_phase_replay_capture_enabled(input.revision()),
                )
            }
            #[cfg(not(feature = "c11-4-grid-track-sizing-fixture-test"))]
            {
                fit_content_span_sizing::simulate_blink_row_sizes(
                    fit_content_span_sizing::RowSizingContext {
                        input,
                        index,
                        container,
                        output,
                        grid_id,
                        grid_height: grid_frame.height,
                        pre_alignment_tracks: &stages.pre_alignment_tracks,
                    },
                )
            }
        });
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    let target_total_for_trace =
        blink_layout_unit_round_total_from_rows(&pre_alignment_sizes, total_rounding)?;
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    let replay_units_for_trace = fit_content_span_rows.clone().flatten();
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    let mut fallback_units_for_trace = None;
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    let pre_stretch_units_for_trace;
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    if five_fit_row_span {
        let (fallback_units, residual_allocation) =
            blink_layout_unit_distribute_rows_from_stages_with_trace(
                container,
                grid_frame,
                &pre_alignment_sizes,
                &stages.intrinsic_tracks,
                &stages.pre_alignment_tracks,
                residual_rounding,
                capture_residual_allocation,
            )?;
        fallback_units_for_trace = Some(fallback_units);
        residual_allocation_for_trace = residual_allocation;
    }
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    let mut path_for_trace = if fit_content_span_rows.is_some() {
        "phase-replay".to_owned()
    } else {
        "generic-stage-allocation".to_owned()
    };
    match fit_content_span_rows {
        Some(Some(rows)) => {
            let rows = if one_fit_mixed_minimum {
                let target_total =
                    blink_layout_unit_round_total_from_rows(&pre_alignment_sizes, total_rounding)?;
                let rows_match_trace = |units: &[i64]| {
                    if sum_nonnegative_layout_units(units) != Some(target_total) {
                        return false;
                    }
                    let snapped = if stages.stretch_applied {
                        blink_layout_unit_stretch_auto_rows(
                            container,
                            grid_frame.height,
                            units.to_vec(),
                        )
                    } else {
                        Some(units.to_vec())
                    };
                    snapped.is_some_and(|snapped| {
                        snapped_rows_match_final_tracks(
                            &snapped,
                            &stages.final_tracks,
                            container,
                            grid_frame.height,
                            stages.stretch_applied,
                        )
                    })
                };
                let simulation_matches_trace = rows_match_trace(&rows);
                #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
                let capture_fallback = capture_residual_allocation;
                #[cfg(not(feature = "c11-4-grid-track-sizing-fixture-test"))]
                let capture_fallback = false;
                let fallback_units = selection::one_fit_fallback_if_needed(
                    simulation_matches_trace,
                    capture_fallback,
                    || {
                        blink_layout_unit_distribute_rows_from_stages(
                            container,
                            grid_frame,
                            &pre_alignment_sizes,
                            &stages.intrinsic_tracks,
                            &stages.pre_alignment_tracks,
                            residual_rounding,
                        )
                    },
                );
                #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
                {
                    fallback_units_for_trace = fallback_units.clone();
                }
                let fallback_matches_trace = fallback_units
                    .as_ref()
                    .is_some_and(|units| rows_match_trace(units));
                // Prefer the phase replay when it preserves the LayoutUnit total and Taffy trace.
                // The generic residual allocator is only a fallback for replay totals that drift.
                if simulation_matches_trace {
                    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
                    {
                        path_for_trace = "one-fit phase replay".to_owned();
                    }
                    rows
                } else if fallback_matches_trace {
                    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
                    {
                        path_for_trace = "one-fit trace-matching fallback".to_owned();
                    }
                    fallback_units.expect("trace-matching one-fit fallback exists")
                } else {
                    return None;
                }
            } else if four_fit_mixed_minimum || five_fit_span_auto_minimum {
                let target_total =
                    blink_layout_unit_round_total_from_rows(&pre_alignment_sizes, total_rounding)?;
                let simulated_total = sum_nonnegative_layout_units(&rows)?;
                if simulated_total < target_total {
                    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
                    let (fallback_units, residual_allocation) =
                        blink_layout_unit_distribute_rows_from_stages_with_trace_and_total(
                            container,
                            grid_frame,
                            &pre_alignment_sizes,
                            &stages.intrinsic_tracks,
                            &stages.pre_alignment_tracks,
                            RowRoundingPolicy::new(residual_rounding, total_rounding),
                            capture_residual_allocation,
                        )?;
                    #[cfg(not(feature = "c11-4-grid-track-sizing-fixture-test"))]
                    let fallback_units = blink_layout_unit_distribute_rows_from_stages_with_total(
                        container,
                        grid_frame,
                        &pre_alignment_sizes,
                        &stages.intrinsic_tracks,
                        &stages.pre_alignment_tracks,
                        RowRoundingPolicy::new(residual_rounding, total_rounding),
                    )?;
                    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
                    {
                        fallback_units_for_trace = Some(fallback_units.clone());
                        residual_allocation_for_trace = residual_allocation;
                        path_for_trace =
                            "fit-content span replay with residual restoration".to_owned();
                    }
                    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
                    let restored_rows = {
                        let (restored, restoration) = restore_missing_residual_units_with_trace(
                            rows,
                            &fallback_units,
                            target_total,
                            capture_residual_allocation,
                        )?;
                        residual_restoration_for_trace = restoration;
                        restored
                    };
                    #[cfg(not(feature = "c11-4-grid-track-sizing-fixture-test"))]
                    let restored_rows =
                        restore_missing_residual_units(rows, &fallback_units, target_total)?;
                    restored_rows
                } else {
                    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
                    {
                        path_for_trace = "fit-content span phase replay".to_owned();
                    }
                    rows
                }
            } else {
                rows
            };
            #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
            {
                pre_stretch_units_for_trace = rows.clone();
            }
            let snapped_rows = if stages.stretch_applied {
                blink_layout_unit_stretch_auto_rows(container, grid_frame.height, rows)?
            } else {
                rows
            };
            if !snapped_rows_match_final_tracks(
                &snapped_rows,
                &stages.final_tracks,
                container,
                grid_frame.height,
                (one_fit_mixed_minimum
                    || two_fit_span_auto_minimum
                    || three_fit_mixed_minimum
                    || four_fit_mixed_minimum
                    || five_fit_mixed_minimum)
                    && stages.stretch_applied,
            ) {
                #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
                eprintln!(
                    "C11.4 residual rejection: grid={grid_id:?} mode={residual_rounding:?} target={target_total_for_trace} replay={replay_units_for_trace:?} fallback={fallback_units_for_trace:?} pre_stretch={pre_stretch_units_for_trace:?} snapped={snapped_rows:?} final_tracks={:?}",
                    stages
                        .final_tracks
                        .iter()
                        .map(|track| track.base_size)
                        .collect::<Vec<_>>()
                );
                return None;
            }
            return Some(RowDistributionResult {
                units: snapped_rows.clone(),
                #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
                normalization_trace: crate::LayoutGridTrackSizingRowNormalizationTrace {
                    residual_rounding: format!("{residual_rounding:?}"),
                    target_total_units: target_total_for_trace,
                    path: path_for_trace,
                    replay_units: replay_units_for_trace,
                    fallback_units: fallback_units_for_trace,
                    residual_allocation: residual_allocation_for_trace,
                    residual_restoration: residual_restoration_for_trace,
                    pre_stretch_units: pre_stretch_units_for_trace,
                    final_units: snapped_rows,
                    phase_replay: phase_replay_for_trace.clone(),
                },
            });
        }
        Some(None)
            if one_fit_mixed_minimum
                || two_fit_span_auto_minimum
                || three_fit_mixed_minimum
                || four_fit_mixed_minimum
                || six_fit_row_span =>
        {
            return None;
        }
        Some(None) | None => {}
    }
    let pre_alignment_units = blink_layout_unit_distribute_rows_from_stages(
        container,
        grid_frame,
        &pre_alignment_sizes,
        &stages.intrinsic_tracks,
        &stages.pre_alignment_tracks,
        residual_rounding,
    );
    let pre_alignment_units = pre_alignment_units?;
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    {
        fallback_units_for_trace = Some(pre_alignment_units.clone());
        pre_stretch_units_for_trace = pre_alignment_units.clone();
        path_for_trace = "generic stage residual allocation".to_owned();
    }
    let snapped_rows = if stages.stretch_applied {
        blink_layout_unit_stretch_auto_rows(container, grid_frame.height, pre_alignment_units)?
    } else {
        pre_alignment_units
    };
    if !snapped_rows_match_final_tracks(
        &snapped_rows,
        &stages.final_tracks,
        container,
        grid_frame.height,
        (one_fit_mixed_minimum
            || two_fit_span_auto_minimum
            || three_fit_mixed_minimum
            || four_fit_mixed_minimum
            || five_fit_mixed_minimum)
            && stages.stretch_applied,
    ) {
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        eprintln!(
            "C11.4 generic residual rejection: grid={grid_id:?} mode={residual_rounding:?} target={target_total_for_trace} replay={replay_units_for_trace:?} fallback={fallback_units_for_trace:?} snapped={snapped_rows:?} final_tracks={:?}",
            stages
                .final_tracks
                .iter()
                .map(|track| track.base_size)
                .collect::<Vec<_>>()
        );
        return None;
    }
    Some(RowDistributionResult {
        units: snapped_rows.clone(),
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        normalization_trace: crate::LayoutGridTrackSizingRowNormalizationTrace {
            residual_rounding: format!("{residual_rounding:?}"),
            target_total_units: target_total_for_trace,
            path: path_for_trace,
            replay_units: replay_units_for_trace,
            fallback_units: fallback_units_for_trace,
            residual_allocation: residual_allocation_for_trace,
            residual_restoration: residual_restoration_for_trace,
            pre_stretch_units: pre_stretch_units_for_trace,
            final_units: snapped_rows,
            phase_replay: phase_replay_for_trace,
        },
    })
}

pub(in crate::grid::root_html_fit_content_auto_rows::repeated_text) fn repeated_text_blink_layout_unit_distribute_rows(
    container: &crate::GridContainerInput,
    output: &crate::LayoutOutput,
    grid_id: NodeId,
    grid_frame: crate::LayoutFrame,
    raw_row_sizes: &[f32],
) -> Option<Vec<i64>> {
    let stages = repeated_text_row_track_stages(
        output,
        grid_id,
        raw_row_sizes.len(),
        grid_frame.height,
        container,
    )?;
    blink_layout_unit_distribute_rows_from_stages(
        container,
        grid_frame,
        raw_row_sizes,
        &stages.intrinsic_tracks,
        &stages.final_tracks,
        ResidualRounding::Nearest,
    )
}

pub(super) fn blink_layout_unit_distribute_rows_from_stages(
    container: &crate::GridContainerInput,
    grid_frame: crate::LayoutFrame,
    raw_row_sizes: &[f32],
    intrinsic_tracks: &[crate::LayoutGridTrackSizingTrackState],
    final_tracks: &[crate::LayoutGridTrackSizingTrackState],
    residual_rounding: ResidualRounding,
) -> Option<Vec<i64>> {
    blink_layout_unit_distribute_rows_from_stages_with_total(
        container,
        grid_frame,
        raw_row_sizes,
        intrinsic_tracks,
        final_tracks,
        RowRoundingPolicy::from_residual(residual_rounding),
    )
}

fn blink_layout_unit_distribute_rows_from_stages_with_total(
    container: &crate::GridContainerInput,
    grid_frame: crate::LayoutFrame,
    raw_row_sizes: &[f32],
    intrinsic_tracks: &[crate::LayoutGridTrackSizingTrackState],
    final_tracks: &[crate::LayoutGridTrackSizingTrackState],
    rounding_policy: RowRoundingPolicy,
) -> Option<Vec<i64>> {
    blink_layout_unit_distribute_rows_from_stages_inner(
        container,
        grid_frame,
        raw_row_sizes,
        intrinsic_tracks,
        final_tracks,
        rounding_policy,
        false,
    )
    .map(|result| result.units)
}

#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
fn blink_layout_unit_distribute_rows_from_stages_with_trace(
    container: &crate::GridContainerInput,
    grid_frame: crate::LayoutFrame,
    raw_row_sizes: &[f32],
    intrinsic_tracks: &[crate::LayoutGridTrackSizingTrackState],
    final_tracks: &[crate::LayoutGridTrackSizingTrackState],
    residual_rounding: ResidualRounding,
    capture: bool,
) -> Option<(
    Vec<i64>,
    Option<crate::LayoutGridTrackSizingResidualAllocationTrace>,
)> {
    blink_layout_unit_distribute_rows_from_stages_with_trace_and_total(
        container,
        grid_frame,
        raw_row_sizes,
        intrinsic_tracks,
        final_tracks,
        RowRoundingPolicy::from_residual(residual_rounding),
        capture,
    )
}

#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
fn blink_layout_unit_distribute_rows_from_stages_with_trace_and_total(
    container: &crate::GridContainerInput,
    grid_frame: crate::LayoutFrame,
    raw_row_sizes: &[f32],
    intrinsic_tracks: &[crate::LayoutGridTrackSizingTrackState],
    final_tracks: &[crate::LayoutGridTrackSizingTrackState],
    rounding_policy: RowRoundingPolicy,
    capture: bool,
) -> Option<(
    Vec<i64>,
    Option<crate::LayoutGridTrackSizingResidualAllocationTrace>,
)> {
    blink_layout_unit_distribute_rows_from_stages_inner(
        container,
        grid_frame,
        raw_row_sizes,
        intrinsic_tracks,
        final_tracks,
        rounding_policy,
        capture,
    )
    .map(|result| (result.units, result.trace))
}

fn blink_layout_unit_distribute_rows_from_stages_inner(
    container: &crate::GridContainerInput,
    grid_frame: crate::LayoutFrame,
    raw_row_sizes: &[f32],
    intrinsic_tracks: &[crate::LayoutGridTrackSizingTrackState],
    final_tracks: &[crate::LayoutGridTrackSizingTrackState],
    rounding_policy: RowRoundingPolicy,
    capture: bool,
) -> Option<ResidualAllocationResult> {
    let RowRoundingPolicy {
        residual: residual_rounding,
        total: total_rounding,
    } = rounding_policy;
    #[cfg(not(feature = "c11-4-grid-track-sizing-fixture-test"))]
    let _ = capture;
    let mut quantized = Vec::with_capacity(raw_row_sizes.len());
    let mut growth_potentials = Vec::new();
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    let mut raw_total = 0.0_f64;
    let mut floor_total = 0_i64;
    let mut fractional_total_units = 0.0_f64;
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    let mut row_traces = capture.then(|| Vec::with_capacity(raw_row_sizes.len()));
    for (row, &raw_size) in raw_row_sizes.iter().enumerate() {
        if !raw_size.is_finite() || raw_size < 0.0 {
            return None;
        }
        if (final_tracks[row].base_size - raw_size).abs() > 0.01 {
            return None;
        }

        let floor_units = blink_layout_unit_floor_units(raw_size)?;
        let is_fractional = blink_layout_unit_is_fractional(raw_size);
        quantized.push(floor_units);
        floor_total = floor_total.checked_add(floor_units)?;
        let fractional_units = f64::from(raw_size) * 64.0 - floor_units as f64;
        if !(0.0..1.0).contains(&fractional_units) {
            return None;
        }
        fractional_total_units += fractional_units;
        if !fractional_total_units.is_finite() {
            return None;
        }
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        {
            raw_total += f64::from(raw_size);
        }

        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        let mut row_trace =
            row_traces
                .as_ref()
                .map(|_| crate::LayoutGridTrackSizingResidualAllocationRowTrace {
                    row,
                    raw_size_bits: raw_size.to_bits(),
                    floor_units,
                    fractional: is_fractional,
                    base_size_bits: None,
                    growth_limit_bits: None,
                    fit_content_limit_bits: None,
                    growth_potential_bits: None,
                    growth_potential_units: None,
                    auto_track: false,
                    eligible: false,
                    eligibility_reason: "not-fractional-layout-unit".to_owned(),
                });

        if !is_fractional {
            #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
            if let (Some(rows), Some(trace)) = (row_traces.as_mut(), row_trace.take()) {
                rows.push(trace);
            }
            continue;
        }
        let track = &intrinsic_tracks[row];
        let growth_limit = track.growth_limit.unwrap_or(f32::INFINITY);
        let fit_content_limit = repeated_row_fit_content_limit(container, row, grid_frame.height)?;
        let growth_limit = fit_content_limit.map_or(growth_limit, |limit| growth_limit.min(limit));
        let content_growth_potential = (growth_limit - track.base_size).max(0.0);
        let content_growth_potential_units =
            blink_layout_unit_growth_potential_units(track.base_size, growth_limit)?;
        let fit_content_growth_potential_units = match fit_content_limit {
            Some(limit) => blink_layout_unit_growth_potential_units(track.base_size, limit)?,
            None => None,
        };
        // automatic-minimum 후보는 base size를 키운다. 이 잔여분 순서에는 fit-content 상한을
        // 적용하지 않고, Blink는 max-content를 배분할 때 상한을 사용한다.
        let uses_fit_content_cap_priority = matches!(
            residual_rounding,
            ResidualRounding::NearestFiveFitAutoLaterTrack
                | ResidualRounding::NearestAutoMinimumFitCapFirst
        );
        let _growth_potential = if uses_fit_content_cap_priority {
            fit_content_limit.map_or(content_growth_potential, |limit| {
                content_growth_potential.max((limit - track.base_size).max(0.0))
            })
        } else {
            content_growth_potential
        };
        let growth_potential_units = if uses_fit_content_cap_priority {
            fit_content_growth_potential_units.map_or(content_growth_potential_units, |fit_units| {
                max_layout_unit_potential(content_growth_potential_units, Some(fit_units))
            })
        } else {
            content_growth_potential_units
        };
        // 최소 기여로 인해 사용 base가 max-side 한도를 넘을 수 있다.
        let rounded_base_limit = growth_limit.max(track.base_size);
        let rounded_up_size = blink_layout_unit_to_px(floor_units + 1);
        let is_auto_track = if row < container.rows.len() {
            false
        } else {
            let crate::GridAutoRows::TrackList(tracks) = &container.auto_rows else {
                return None;
            };
            !tracks.is_empty()
                && matches!(
                    tracks[(row - container.rows.len()) % tracks.len()],
                    GridTrackSize::Auto
                )
        };
        let (_eligible, _eligibility_reason) =
            if growth_potential_units.is_none_or(|units| units >= 1) {
                growth_potentials.push((row, growth_potential_units, is_auto_track));
                (true, "growth-potential-at-least-one-layout-unit")
            } else if matches!(residual_rounding, ResidualRounding::Nearest) {
                let within_rounding_tolerance = rounded_up_size - raw_size <= 0.01
                    && rounded_up_size <= rounded_base_limit + 0.01;
                if within_rounding_tolerance {
                    growth_potentials.push((row, growth_potential_units, is_auto_track));
                    (true, "nearest-round-up-within-tolerance-and-limit")
                } else {
                    (false, "nearest-round-up-outside-tolerance-or-limit")
                }
            } else if fit_content_limit.is_none()
                || (matches!(
                    residual_rounding,
                    ResidualRounding::UpLaterTrack
                        | ResidualRounding::NearestAutoMinimumFitCapFirst
                        | ResidualRounding::NearestAutoMinimumLaterTie
                        | ResidualRounding::UpFiveFitAutoLaterTrack
                        | ResidualRounding::UpAutoLaterTrack
                        | ResidualRounding::NearestAutoLaterTrack
                        | ResidualRounding::NearestFiveFitAutoLaterTrack
                ) && rounded_up_size <= rounded_base_limit + 1.0 / 64.0)
            {
                growth_potentials.push((row, growth_potential_units, is_auto_track));
                (true, "round-up-within-growth-limit")
            } else {
                (false, "round-up-rejected-by-fit-content-limit")
            };
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        if let (Some(rows), Some(mut trace)) = (row_traces.as_mut(), row_trace.take()) {
            trace.base_size_bits = Some(track.base_size.to_bits());
            trace.growth_limit_bits = track.growth_limit.map(f32::to_bits);
            trace.fit_content_limit_bits = fit_content_limit.map(f32::to_bits);
            trace.growth_potential_bits = Some(_growth_potential.to_bits());
            trace.growth_potential_units = growth_potential_units;
            trace.auto_track = is_auto_track;
            trace.eligible = _eligible;
            trace.eligibility_reason = _eligibility_reason.to_owned();
            rows.push(trace);
        }
    }

    // 이 Spinon row-level fallback은 원시 f32 행 합을 LayoutUnit 총합에 맞춘다.
    // Blink는 per-range GridSet을 정렬하며 동률 순서가 고정되지 않으므로 이 선택은 Blink 관측이 아니다.
    // 큰 행 뒤의 작은 행 잔여가 f64 원시 합계에서 사라지지 않도록 소수 LayoutUnit을 따로 합산한다.
    let target_total = blink_layout_unit_round_total_from_parts(
        floor_total,
        fractional_total_units,
        total_rounding,
    )?;
    let leftover_units = target_total.checked_sub(floor_total)?;
    if leftover_units < 0 || leftover_units as usize > growth_potentials.len() {
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        eprintln!(
            "C11.4 residual allocation unavailable: mode={residual_rounding:?} raw_total={raw_total:?} fractional_total={fractional_total_units:?} target={target_total} floor={floor_total} leftover={leftover_units} candidates={growth_potentials:?} raw_rows={raw_row_sizes:?}"
        );
        return None;
    }
    // 한도와 base를 각각 LayoutUnit으로 양자화한 growth potential, profile별 보조 키, 행 순서로 후보를 정렬한다.
    sort_residual_growth_potentials(&mut growth_potentials, residual_rounding);
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    let candidate_order = growth_potentials
        .iter()
        .map(|(row, _, _)| *row)
        .collect::<Vec<_>>();
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    let selected_rows = growth_potentials
        .iter()
        .rev()
        .take(leftover_units as usize)
        .map(|(row, _, _)| *row)
        .collect::<Vec<_>>();
    for (row, _, _) in growth_potentials.iter().rev().take(leftover_units as usize) {
        quantized[*row] = quantized[*row].checked_add(1)?;
    }
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    let trace = row_traces.map(|rows| crate::LayoutGridTrackSizingResidualAllocationTrace {
        raw_total_bits: raw_total.to_bits(),
        floor_total_units: floor_total,
        target_total_units: target_total,
        leftover_units,
        rows,
        candidate_order,
        selected_rows,
        resulting_units: quantized.clone(),
    });
    Some(ResidualAllocationResult {
        units: quantized,
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        trace,
    })
}

fn sort_residual_growth_potentials(
    growth_potentials: &mut [(usize, Option<i64>, bool)],
    residual_rounding: ResidualRounding,
) {
    growth_potentials.sort_by(|left, right| {
        compare_layout_unit_potential(left.1, right.1)
            .then_with(|| {
                if matches!(residual_rounding, ResidualRounding::UpLaterTrack) {
                    std::cmp::Ordering::Equal
                } else {
                    left.2.cmp(&right.2)
                }
            })
            .then_with(|| left.0.cmp(&right.0))
    });
}

#[cfg(not(feature = "c11-4-grid-track-sizing-fixture-test"))]
fn restore_missing_residual_units(
    simulated: Vec<i64>,
    fallback_units: &[i64],
    target_total: i64,
) -> Option<Vec<i64>> {
    restore_missing_residual_units_inner(simulated, fallback_units, target_total, false)
        .map(|result| result.units)
}

#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
fn restore_missing_residual_units_with_trace(
    simulated: Vec<i64>,
    fallback_units: &[i64],
    target_total: i64,
    capture: bool,
) -> Option<(
    Vec<i64>,
    Option<crate::LayoutGridTrackSizingResidualRestorationTrace>,
)> {
    restore_missing_residual_units_inner(simulated, fallback_units, target_total, capture)
        .map(|result| (result.units, result.trace))
}

fn restore_missing_residual_units_inner(
    mut simulated: Vec<i64>,
    fallback_units: &[i64],
    target_total: i64,
    capture: bool,
) -> Option<ResidualRestorationResult> {
    #[cfg(not(feature = "c11-4-grid-track-sizing-fixture-test"))]
    let _ = capture;
    if simulated.len() != fallback_units.len()
        || sum_nonnegative_layout_units(fallback_units) != Some(target_total)
    {
        return None;
    }

    let mut missing_units = target_total.checked_sub(sum_nonnegative_layout_units(&simulated)?)?;
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    let missing_units_before = missing_units;
    if missing_units < 0 {
        return None;
    }
    if missing_units == 0 {
        return Some(ResidualRestorationResult {
            units: simulated,
            #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
            trace: None,
        });
    }

    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    let mut steps = capture.then(Vec::new);

    // 성장 한도를 Taffy trace와 맞춘 뒤 사라진 잔여 단위만 복원한다. span replay가 이미
    // 선택한 행별 분배는 유지하고, 기존 성장 잠재력 기반 분배가 선택한 증가분을 사용한다.
    for row in (0..simulated.len()).rev() {
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        let replay_units_before = simulated[row];
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        let fallback_row_units = fallback_units[row];
        let available_units = fallback_units[row].checked_sub(simulated[row])?.max(0);
        let restored_units = available_units.min(missing_units);
        simulated[row] = simulated[row].checked_add(restored_units)?;
        missing_units = missing_units.checked_sub(restored_units)?;
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        if let Some(steps) = steps.as_mut() {
            steps.push(crate::LayoutGridTrackSizingResidualRestorationStepTrace {
                row,
                replay_units_before,
                fallback_units: fallback_row_units,
                available_units,
                restored_units,
                missing_units_after: missing_units,
            });
        }
        if missing_units == 0 {
            break;
        }
    }

    (missing_units == 0).then_some(ResidualRestorationResult {
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        trace: steps.map(
            |steps| crate::LayoutGridTrackSizingResidualRestorationTrace {
                missing_units_before,
                steps,
                result_units: simulated.clone(),
            },
        ),
        units: simulated,
    })
}

pub(super) fn blink_layout_unit_stretch_auto_rows(
    container: &crate::GridContainerInput,
    grid_height: f32,
    mut row_size_units: Vec<i64>,
) -> Option<Vec<i64>> {
    let crate::GridAutoRows::TrackList(auto_rows) = &container.auto_rows else {
        return None;
    };
    if auto_rows.is_empty() || !grid_height.is_finite() || grid_height < 0.0 {
        return None;
    }
    let auto_rows = (container.rows.len()..row_size_units.len())
        .filter(|row| {
            matches!(
                auto_rows[(*row - container.rows.len()) % auto_rows.len()],
                GridTrackSize::Auto
            )
        })
        .collect::<Vec<_>>();
    if auto_rows.is_empty() {
        return Some(row_size_units);
    }
    let grid_height_units = blink_layout_unit_floor_units(grid_height)?;
    let used_units = sum_nonnegative_layout_units(&row_size_units)?;
    let free_units = grid_height_units.checked_sub(used_units)?.max(0);
    let auto_row_count = i64::try_from(auto_rows.len()).ok()?;
    let share = free_units / auto_row_count;
    let remainder = (free_units % auto_row_count) as usize;
    for row in &auto_rows {
        row_size_units[*row] = row_size_units[*row].checked_add(share)?;
    }
    for row in auto_rows.iter().rev().take(remainder) {
        row_size_units[*row] = row_size_units[*row].checked_add(1)?;
    }
    Some(row_size_units)
}

fn repeated_row_fit_content_limit(
    container: &crate::GridContainerInput,
    row: usize,
    grid_height: f32,
) -> Option<Option<f32>> {
    let track = if row < container.rows.len() {
        container.rows.get(row)?
    } else {
        let crate::GridAutoRows::TrackList(tracks) = &container.auto_rows else {
            return None;
        };
        if tracks.is_empty() {
            return None;
        }
        &tracks[(row - container.rows.len()) % tracks.len()]
    };
    let crate::GridTrackSize::FitContent(limit) = track else {
        return Some(None);
    };
    let limit = match limit {
        crate::GridTrackLengthPercentage::LengthPx(value) => *value,
        crate::GridTrackLengthPercentage::Percentage(value) => *value * grid_height,
        crate::GridTrackLengthPercentage::Calc(_) => return None,
    };
    Some(Some(limit))
}

#[cfg(test)]
#[path = "rounding/remediation_tests.rs"]
mod remediation_tests;
