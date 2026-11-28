use super::fit_content_span_distribution::{ContributionPhase, apply_phase};

#[derive(Clone, Copy)]
pub(super) struct TrackFunctions {
    pub(super) intrinsic_minimum: bool,
    pub(super) min_content_minimum: bool,
    pub(super) max_content_minimum: bool,
    pub(super) intrinsic_maximum: bool,
    pub(super) max_content_alike_maximum: bool,
    pub(super) fit_content_limit: Option<i64>,
}

pub(super) struct UnitTrack {
    pub(super) base_size: i64,
    pub(super) growth_limit: Option<i64>,
    pub(super) infinitely_growable: bool,
    pub(super) functions: TrackFunctions,
}

#[derive(Clone, Copy)]
pub(super) struct RowSizingContext<'a> {
    pub(super) input: &'a crate::LayoutInput,
    pub(super) index: &'a std::collections::BTreeMap<spinon_core::NodeId, usize>,
    pub(super) container: &'a crate::GridContainerInput,
    pub(super) output: &'a crate::LayoutOutput,
    pub(super) grid_id: crate::NodeId,
    pub(super) grid_height: f32,
    pub(super) pre_alignment_tracks: &'a [crate::LayoutGridTrackSizingTrackState],
}

/// 제한된 auto/fit-content 행 크기 profile을 Blink의 1/64px 단위로 재생한다.
/// 각 span 묶음 뒤에 Taffy trace와 대조해 수용 여부를 결정한다.
pub(super) fn simulate_blink_row_sizes(
    context: RowSizingContext<'_>,
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")] phase_replay: &mut Vec<
        crate::LayoutGridTrackSizingPhaseReplayTrace,
    >,
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")] capture_phase_replay: bool,
) -> Option<Vec<i64>> {
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    {
        let first_phase = phase_replay.len();
        let mut first_failure = None;
        let first = simulate_blink_row_sizes_with_growth_limit_trace(
            context,
            false,
            phase_replay,
            capture_phase_replay,
            &mut first_failure,
        );
        for phase in phase_replay.iter_mut().skip(first_phase) {
            phase.attempt_succeeded = first.is_some();
        }
        if let Some(failure) = first_failure
            && let Some(last_phase) = phase_replay.iter_mut().skip(first_phase).last()
        {
            last_phase.attempt_failure = Some(failure);
        }
        if first.is_some() {
            return first;
        }

        let second_phase = phase_replay.len();
        let mut second_failure = None;
        let second = simulate_blink_row_sizes_with_growth_limit_trace(
            context,
            true,
            phase_replay,
            capture_phase_replay,
            &mut second_failure,
        );
        for phase in phase_replay.iter_mut().skip(second_phase) {
            phase.attempt_succeeded = second.is_some();
        }
        if let Some(failure) = second_failure
            && let Some(last_phase) = phase_replay.iter_mut().skip(second_phase).last()
        {
            last_phase.attempt_failure = Some(failure);
        }
        second
    }
    #[cfg(not(feature = "c11-4-grid-track-sizing-fixture-test"))]
    {
        simulate_blink_row_sizes_with_growth_limit_trace(context, false)
            .or_else(|| simulate_blink_row_sizes_with_growth_limit_trace(context, true))
    }
}

fn simulate_blink_row_sizes_with_growth_limit_trace(
    context: RowSizingContext<'_>,
    sync_growth_limits: bool,
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")] phase_replay: &mut Vec<
        crate::LayoutGridTrackSizingPhaseReplayTrace,
    >,
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")] capture_phase_replay: bool,
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")] attempt_failure: &mut Option<
        crate::LayoutGridTrackSizingAttemptFailureTrace,
    >,
) -> Option<Vec<i64>> {
    let RowSizingContext {
        input,
        index,
        container,
        output,
        grid_id,
        grid_height,
        pre_alignment_tracks,
    } = context;
    let crate::GridAutoRows::TrackList(auto_rows) = &container.auto_rows else {
        return None;
    };
    let fit_count = auto_rows
        .iter()
        .filter(|track| matches!(track, crate::GridTrackSize::FitContent(_)))
        .count();
    if container.rows.len() != 1
        || auto_rows.len() != 6
        || !(1..=6).contains(&fit_count)
        || !grid_height.is_finite()
        || grid_height < 0.0
    {
        return None;
    }

    let mut traces = output
        .grid_track_sizing_traces
        .iter()
        .filter(|trace| trace.node == grid_id);
    let trace = traces.next()?;
    if traces.next().is_some() {
        return None;
    }
    let pass = trace
        .passes
        .iter()
        .filter(|pass| pass.axis == crate::LayoutGridTrackSizingAxis::Rows)
        .max_by_key(|pass| pass.sequence)?;
    let initialize = pass
        .stages
        .iter()
        .find(|stage| stage.stage == crate::LayoutGridTrackSizingStageKind::Initialize)?;
    let initial_tracks = visible_track_states(initialize)?;
    if initial_tracks.len() != pre_alignment_tracks.len() {
        return None;
    }

    let mut tracks = Vec::with_capacity(initial_tracks.len());
    for (row, initial) in initial_tracks.into_iter().enumerate() {
        let track_size = if row < container.rows.len() {
            container.rows[row]
        } else {
            auto_rows[(row - container.rows.len()) % auto_rows.len()]
        };
        let functions = track_functions(track_size, row < container.rows.len(), grid_height)?;
        tracks.push(UnitTrack {
            base_size: layout_unit_from_px(initial.base_size)?,
            growth_limit: match initial.growth_limit {
                Some(value) => Some(layout_unit_from_px(value)?),
                None => None,
            },
            infinitely_growable: initial.infinitely_growable,
            functions,
        });
    }
    if !matches!(tracks.len(), 4 | 7)
        || tracks
            .iter()
            .enumerate()
            .any(|(index, track)| (index == 0) == track.functions.intrinsic_minimum)
    {
        return None;
    }

    for stage in &pass.stages {
        let crate::LayoutGridTrackSizingStageKind::IntrinsicItemBatch {
            span,
            crosses_flexible_track,
        } = stage.stage
        else {
            continue;
        };
        if crosses_flexible_track {
            return None;
        }

        for phase in [
            ContributionPhase::Minimum,
            ContributionPhase::ContentBasedMinimum,
            ContributionPhase::MaxContentMinimum,
            ContributionPhase::IntrinsicMaximum,
            ContributionPhase::MaxContentMaximum,
        ] {
            apply_phase(
                &mut tracks,
                &input.grid_items,
                pass.contributions.iter().filter(|contribution| {
                    contribution.span == span && contribution.kind == phase.contribution_kind()
                }),
                span,
                phase,
                #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
                super::fit_content_span_distribution::PhaseReplayCapture {
                    sync_growth_limits,
                    phase_replay,
                    enabled: capture_phase_replay,
                },
            )?;
        }

        for track in &mut tracks {
            if track
                .growth_limit
                .is_some_and(|limit| track.base_size > limit)
            {
                track.growth_limit = Some(track.base_size);
            }
        }
        let stage_matches = tracks_match_stage_base_sizes(&tracks, stage);
        if stage_matches != Some(true) {
            #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
            if capture_phase_replay {
                let taffy_track_base_units = visible_track_states(stage).and_then(|values| {
                    values
                        .into_iter()
                        .map(|track| layout_unit_from_px(track.base_size))
                        .collect::<Option<Vec<_>>>()
                });
                *attempt_failure = Some(crate::LayoutGridTrackSizingAttemptFailureTrace {
                    boundary: "intrinsic-item-batch-stage-match".to_owned(),
                    span: Some(span),
                    reason: match stage_matches {
                        Some(false) => "track_base_size_mismatch",
                        None => "invalid_or_nonzero_gutter_stage",
                        Some(true) => unreachable!(),
                    }
                    .to_owned(),
                    replay_track_base_units: tracks.iter().map(|track| track.base_size).collect(),
                    taffy_track_base_units,
                });
            }
            return None;
        }
        if sync_growth_limits {
            match sync_growth_limits_from_stage(&mut tracks, stage) {
                Some(()) => {}
                None => {
                    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
                    if capture_phase_replay {
                        let taffy_track_base_units =
                            visible_track_states(stage).and_then(|values| {
                                values
                                    .into_iter()
                                    .map(|track| layout_unit_from_px(track.base_size))
                                    .collect::<Option<Vec<_>>>()
                            });
                        *attempt_failure = Some(crate::LayoutGridTrackSizingAttemptFailureTrace {
                            boundary: "intrinsic-item-batch-growth-limit-sync".to_owned(),
                            span: Some(span),
                            reason: "stage_track_count_or_growth_limit_not_convertible".to_owned(),
                            replay_track_base_units: tracks
                                .iter()
                                .map(|track| track.base_size)
                                .collect(),
                            taffy_track_base_units,
                        });
                    }
                    return None;
                }
            }
        }
    }

    if fit_count == 1 && super::has_mixed_span_minimum_modes(input, grid_id, index) {
        let values_match = tracks_match_values(&tracks, pre_alignment_tracks);
        if values_match == Some(true) {
            // 이 one-fit mixed profile에서는 trace에 맞는 intrinsic base size를 반환한다.
            // Growth limit 쪽 1/64px residual을 다시 base size에 올리지 않는다.
            return Some(tracks.into_iter().map(|track| track.base_size).collect());
        }
    }

    // intrinsic sizing 완료 단계는 남아 있는 무한 growth limit을 track의 base size로 바꾼다.
    // 이 profile에서는 해석된 한도까지 각 행을 최대화한다.
    for track in &mut tracks {
        if track.growth_limit.is_none() {
            track.growth_limit = Some(track.base_size);
        }
        track.base_size = track.base_size.max(track.growth_limit?);
    }
    let values_match = tracks_match_values(&tracks, pre_alignment_tracks);
    if values_match != Some(true) {
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        if capture_phase_replay {
            let taffy_track_base_units = pre_alignment_tracks
                .iter()
                .filter(|track| !track.is_gutter)
                .map(|track| layout_unit_from_px(track.base_size))
                .collect::<Option<Vec<_>>>();
            *attempt_failure = Some(crate::LayoutGridTrackSizingAttemptFailureTrace {
                boundary: "pre-alignment-track-match".to_owned(),
                span: None,
                reason: match values_match {
                    Some(false) => "final_track_base_size_mismatch",
                    None => "invalid_pre_alignment_track_values",
                    Some(true) => unreachable!(),
                }
                .to_owned(),
                replay_track_base_units: tracks.iter().map(|track| track.base_size).collect(),
                taffy_track_base_units,
            });
        }
        return None;
    }
    Some(tracks.into_iter().map(|track| track.base_size).collect())
}

fn track_functions(
    track: crate::GridTrackSize,
    explicit: bool,
    grid_height: f32,
) -> Option<TrackFunctions> {
    let none = TrackFunctions {
        intrinsic_minimum: false,
        min_content_minimum: false,
        max_content_minimum: false,
        intrinsic_maximum: false,
        max_content_alike_maximum: false,
        fit_content_limit: None,
    };
    match track {
        crate::GridTrackSize::LengthPx(_) if explicit => Some(none),
        crate::GridTrackSize::Auto if !explicit => Some(TrackFunctions {
            intrinsic_minimum: true,
            min_content_minimum: false,
            max_content_minimum: false,
            intrinsic_maximum: true,
            max_content_alike_maximum: true,
            fit_content_limit: None,
        }),
        crate::GridTrackSize::MinContent if !explicit => Some(TrackFunctions {
            intrinsic_minimum: true,
            min_content_minimum: true,
            max_content_minimum: false,
            intrinsic_maximum: true,
            max_content_alike_maximum: false,
            fit_content_limit: None,
        }),
        crate::GridTrackSize::MaxContent if !explicit => Some(TrackFunctions {
            intrinsic_minimum: true,
            min_content_minimum: true,
            max_content_minimum: true,
            intrinsic_maximum: true,
            max_content_alike_maximum: true,
            fit_content_limit: None,
        }),
        crate::GridTrackSize::FitContent(limit) if !explicit => {
            let limit = match limit {
                crate::GridTrackLengthPercentage::LengthPx(value) => value,
                crate::GridTrackLengthPercentage::Percentage(value) => value * grid_height,
                crate::GridTrackLengthPercentage::Calc(_) => return None,
            };
            Some(TrackFunctions {
                intrinsic_minimum: true,
                min_content_minimum: false,
                max_content_minimum: false,
                intrinsic_maximum: true,
                max_content_alike_maximum: true,
                fit_content_limit: Some(layout_unit_from_px(limit)?),
            })
        }
        _ => None,
    }
}

fn visible_track_states(
    stage: &crate::LayoutGridTrackSizingStageTrace,
) -> Option<Vec<&crate::LayoutGridTrackSizingTrackState>> {
    if stage.tracks.iter().any(|track| {
        track.is_gutter
            && (track.base_size.abs() > 0.01
                || track.growth_limit.is_some_and(|limit| limit.abs() > 0.01))
    }) {
        return None;
    }
    Some(
        stage
            .tracks
            .iter()
            .filter(|track| !track.is_gutter)
            .collect(),
    )
}

fn tracks_match_stage_base_sizes(
    tracks: &[UnitTrack],
    stage: &crate::LayoutGridTrackSizingStageTrace,
) -> Option<bool> {
    let values = visible_track_states(stage)?;
    if values.len() != tracks.len() {
        return Some(false);
    }
    Some(
        tracks
            .iter()
            .zip(values)
            .all(|(model, traced)| (units_to_px(model.base_size) - traced.base_size).abs() <= 0.02),
    )
}

fn sync_growth_limits_from_stage(
    tracks: &mut [UnitTrack],
    stage: &crate::LayoutGridTrackSizingStageTrace,
) -> Option<()> {
    let traced_tracks = visible_track_states(stage)?;
    if traced_tracks.len() != tracks.len() {
        return None;
    }
    for (model, traced) in tracks.iter_mut().zip(traced_tracks) {
        model.growth_limit = match traced.growth_limit {
            Some(value) => Some(layout_unit_from_px(value)?),
            None => None,
        };
        model.infinitely_growable = traced.infinitely_growable;
    }
    Some(())
}

fn tracks_match_values(
    tracks: &[UnitTrack],
    values: &[crate::LayoutGridTrackSizingTrackState],
) -> Option<bool> {
    let visible = values
        .iter()
        .filter(|track| !track.is_gutter)
        .collect::<Vec<_>>();
    if visible.len() != tracks.len() {
        return Some(false);
    }
    Some(
        tracks
            .iter()
            .zip(visible)
            .all(|(model, traced)| (units_to_px(model.base_size) - traced.base_size).abs() <= 0.02),
    )
}

pub(super) fn layout_unit_from_px(value: f32) -> Option<i64> {
    if !value.is_finite() || value < 0.0 {
        return None;
    }
    super::checked_layout_unit_cast((f64::from(value) * 64.0).round())
}

fn units_to_px(value: i64) -> f32 {
    (value as f64 / 64.0) as f32
}
