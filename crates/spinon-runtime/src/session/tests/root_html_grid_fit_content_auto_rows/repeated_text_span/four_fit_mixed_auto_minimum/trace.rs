use serde_json::{Value, json};

pub(super) fn diagnostics_json(
    revision: &spinon_layout::LayoutInputRevision,
    traces: &[spinon_layout::LayoutGridTrackSizingTrace],
    measurements: &[spinon_layout::LayoutIntrinsicMeasurement],
    item_inputs: &[spinon_layout::LayoutGridItemIntrinsicInput],
    item_text_layouts: &[spinon_layout::LayoutTextSnapshot],
    text_layout_snapshot_count: usize,
    item_frames: &[(spinon_core::NodeId, spinon_layout::LayoutFrame)],
) -> Value {
    json!({
        "traceCount": traces.len(),
        "revision": format!("{revision:?}"),
        "traces": traces.iter().map(trace_json).collect::<Vec<_>>(),
        "intrinsicMeasurements": measurements.iter().map(|measurement| json!({
            "nodeId": measurement.node.get(),
            "revision": format!("{:?}", measurement.revision),
            "source": format!("{:?}", measurement.source),
            "availableSpace": format!("{:?}", measurement.available_space),
            "knownDimensions": format!("{:?}", measurement.known_dimensions),
            "parentSize": format!("{:?}", measurement.parent_size),
            "contentSize": format!("{:?}", measurement.content_size),
        })).collect::<Vec<_>>(),
        "itemInputs": item_inputs.iter().map(|input| json!({
            "gridContainerNodeId": input.grid_container.get(),
            "nodeId": input.node.get(),
            "sourceOrder": input.source_order,
            "revision": format!("{:?}", input.revision),
            "source": format!("{:?}", input.source),
            "textSources": input.text_sources.iter().map(|source| json!({
                "nodeId": source.node.get(),
                "text": source.text,
            })).collect::<Vec<_>>(),
            "itemStyle": format!("{:?}", input.item_style),
        })).collect::<Vec<_>>(),
        "itemTextLayouts": item_text_layouts.iter().map(|snapshot| json!({
            "revision": format!("{:?}", snapshot.revision),
            "input": format!("{:?}", snapshot.input),
            "layout": format!("{:?}", snapshot.layout),
        })).collect::<Vec<_>>(),
        "textLayoutSnapshotCount": text_layout_snapshot_count,
        "itemFrames": item_frames.iter().map(|(node, frame)| json!({
            "nodeId": node.get(),
            "frameCssPx": [frame.x, frame.y, frame.width, frame.height],
        })).collect::<Vec<_>>(),
    })
}

fn trace_json(trace: &spinon_layout::LayoutGridTrackSizingTrace) -> Value {
    json!({
        "nodeId": trace.node.get(),
        "usedColumns": resolved_axis_json(&trace.used_columns),
        "usedRows": resolved_axis_json(&trace.used_rows),
        "passes": trace.passes.iter().map(pass_json).collect::<Vec<_>>(),
        "rowNormalization": trace.row_normalization_trace.as_ref().map(row_normalization_json),
    })
}

fn resolved_axis_json(axis: &spinon_layout::LayoutGridTrackSizingResolvedAxis) -> Value {
    json!({
        "usedTrackList": axis.used_track_list,
        "explicitTrackCount": axis.explicit_track_count,
        "negativeImplicitTrackCount": axis.negative_implicit_track_count,
        "positiveImplicitTrackCount": axis.positive_implicit_track_count,
        "collapsedTrackIndices": axis.collapsed_track_indices,
    })
}

fn pass_json(pass: &spinon_layout::LayoutGridTrackSizingPassTrace) -> Value {
    json!({
        "sequence": pass.sequence,
        "axis": format!("{:?}", pass.axis),
        "fixturePhase": pass.fixture_phase.map(|phase| format!("{:?}", phase)),
        "fixtureAutoRepeatCount": pass.fixture_auto_repeat_count,
        "autoRepeatCount": pass.auto_repeat_count,
        "fixturePercentageBasis": pass.fixture_percentage_basis,
        "stages": pass.stages.iter().map(stage_json).collect::<Vec<_>>(),
        "contributions": pass.contributions.iter().map(contribution_json).collect::<Vec<_>>(),
    })
}

fn stage_json(stage: &spinon_layout::LayoutGridTrackSizingStageTrace) -> Value {
    json!({
        "stage": format!("{:?}", stage.stage),
        "tracks": stage.tracks.iter().map(track_state_json).collect::<Vec<_>>(),
    })
}

fn track_state_json(track: &spinon_layout::LayoutGridTrackSizingTrackState) -> Value {
    json!({
        "internalIndex": track.internal_index,
        "isGutter": track.is_gutter,
        "isCollapsed": track.is_collapsed,
        "baseSize": track.base_size,
        "growthLimit": track.growth_limit,
        "infinitelyGrowable": track.infinitely_growable,
    })
}

fn contribution_json(
    contribution: &spinon_layout::LayoutGridTrackSizingContributionTrace,
) -> Value {
    json!({
        "itemNodeId": contribution.item.get(),
        "kind": format!("{:?}", contribution.kind),
        "span": contribution.span,
        "crossesFlexibleTrack": contribution.crosses_flexible_track,
        "value": contribution.value,
        "minimumSource": contribution.minimum_source.as_ref().map(|source| format!("{:?}", source)),
    })
}

fn row_normalization_json(
    trace: &spinon_layout::LayoutGridTrackSizingRowNormalizationTrace,
) -> Value {
    json!({
        "residualRounding": trace.residual_rounding,
        "targetTotalUnits": trace.target_total_units,
        "path": trace.path,
        "replayUnits": trace.replay_units,
        "fallbackUnits": trace.fallback_units,
        "residualAllocation": trace.residual_allocation.as_ref().map(residual_allocation_json),
        "residualRestoration": trace.residual_restoration.as_ref().map(residual_restoration_json),
        "preStretchUnits": trace.pre_stretch_units,
        "finalUnits": trace.final_units,
        "phaseReplay": trace.phase_replay.iter().map(phase_replay_json).collect::<Vec<_>>(),
    })
}

fn residual_allocation_json(
    allocation: &spinon_layout::LayoutGridTrackSizingResidualAllocationTrace,
) -> Value {
    json!({
        "rawTotalBits": allocation.raw_total_bits,
        "floorTotalUnits": allocation.floor_total_units,
        "targetTotalUnits": allocation.target_total_units,
        "leftoverUnits": allocation.leftover_units,
        "rows": allocation.rows.iter().map(|row| json!({
            "row": row.row,
            "rawSizeBits": row.raw_size_bits,
            "floorUnits": row.floor_units,
            "fractional": row.fractional,
            "baseSizeBits": row.base_size_bits,
            "growthLimitBits": row.growth_limit_bits,
            "fitContentLimitBits": row.fit_content_limit_bits,
            "growthPotentialBits": row.growth_potential_bits,
            "growthPotentialUnits": row.growth_potential_units,
            "autoTrack": row.auto_track,
            "eligible": row.eligible,
            "eligibilityReason": row.eligibility_reason,
        })).collect::<Vec<_>>(),
        "candidateOrder": allocation.candidate_order,
        "selectedRows": allocation.selected_rows,
        "resultingUnits": allocation.resulting_units,
    })
}

fn residual_restoration_json(
    restoration: &spinon_layout::LayoutGridTrackSizingResidualRestorationTrace,
) -> Value {
    json!({
        "missingUnitsBefore": restoration.missing_units_before,
        "steps": restoration.steps.iter().map(|step| json!({
            "row": step.row,
            "replayUnitsBefore": step.replay_units_before,
            "fallbackUnits": step.fallback_units,
            "availableUnits": step.available_units,
            "restoredUnits": step.restored_units,
            "missingUnitsAfter": step.missing_units_after,
        })).collect::<Vec<_>>(),
        "resultUnits": restoration.result_units,
    })
}

fn phase_replay_json(replay: &spinon_layout::LayoutGridTrackSizingPhaseReplayTrace) -> Value {
    json!({
        "attemptSucceeded": replay.attempt_succeeded,
        "attemptFailure": replay.attempt_failure.as_ref().map(|failure| json!({
            "boundary": failure.boundary,
            "span": failure.span,
            "reason": failure.reason,
            "replayTrackBaseUnits": failure.replay_track_base_units,
            "taffyTrackBaseUnits": failure.taffy_track_base_units,
        })),
        "syncGrowthLimits": replay.sync_growth_limits,
        "phaseSucceeded": replay.phase_succeeded,
        "failureReason": replay.failure_reason,
        "failureItemNodeId": replay.failure_item.map(|node| node.get()),
        "span": replay.span,
        "phase": replay.phase,
        "tracksBefore": replay.tracks_before.iter().map(phase_track_json).collect::<Vec<_>>(),
        "contributions": replay.contributions.iter().map(phase_contribution_json).collect::<Vec<_>>(),
        "tracksAfter": replay.tracks_after.iter().map(phase_track_json).collect::<Vec<_>>(),
    })
}

fn phase_track_json(track: &spinon_layout::LayoutGridTrackSizingPhaseTrackTrace) -> Value {
    json!({
        "index": track.index,
        "baseUnits": track.base_units,
        "growthLimitUnits": track.growth_limit_units,
        "infinitelyGrowable": track.infinitely_growable,
        "intrinsicMinimum": track.intrinsic_minimum,
        "minContentMinimum": track.min_content_minimum,
        "maxContentMinimum": track.max_content_minimum,
        "intrinsicMaximum": track.intrinsic_maximum,
        "maxContentAlikeMaximum": track.max_content_alike_maximum,
        "fitContentLimitUnits": track.fit_content_limit_units,
    })
}

fn phase_contribution_json(
    contribution: &spinon_layout::LayoutGridTrackSizingPhaseContributionTrace,
) -> Value {
    json!({
        "itemNodeId": contribution.item.get(),
        "valueUnits": contribution.value_units,
        "coveredRows": contribution.covered_rows,
        "affectedRows": contribution.affected_rows,
        "skipReason": contribution.skip_reason,
        "spannedUnits": contribution.spanned_units,
        "remainingBeforeShares": contribution.remaining_before_shares,
        "initialCandidateOrder": contribution.initial_candidate_order,
        "initialSharePotentials": contribution.initial_share_potentials,
        "initialShareSteps": contribution.initial_share_steps.iter().map(share_step_json).collect::<Vec<_>>(),
        "initialShares": contribution.initial_shares,
        "remainingAfterInitialShares": contribution.remaining_after_initial_shares,
        "beyondCandidateOrder": contribution.beyond_candidate_order,
        "beyondSharePotentials": contribution.beyond_share_potentials,
        "beyondShareSteps": contribution.beyond_share_steps.iter().map(share_step_json).collect::<Vec<_>>(),
        "beyondShares": contribution.beyond_shares,
        "remainingAfterBeyondShares": contribution.remaining_after_beyond_shares,
    })
}

fn share_step_json(step: &spinon_layout::LayoutGridTrackSizingShareStepTrace) -> Value {
    json!({
        "orderPosition": step.order_position,
        "trackIndex": step.track_index,
        "potentialUnits": step.potential_units,
        "eligible": step.eligible,
        "eligibleCountBefore": step.eligible_count_before,
        "shareRatioSumBefore": step.share_ratio_sum_before,
        "remainingBeforeUnits": step.remaining_before_units,
        "shareUnits": step.share_units,
        "remainingAfterUnits": step.remaining_after_units,
        "disposition": step.disposition,
    })
}
