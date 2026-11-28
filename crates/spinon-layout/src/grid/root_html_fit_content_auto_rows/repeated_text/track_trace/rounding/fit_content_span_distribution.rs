use super::fit_content_span_sizing::{TrackFunctions, UnitTrack, layout_unit_from_px};

#[derive(Clone, Copy, Debug)]
pub(super) enum ContributionPhase {
    Minimum,
    ContentBasedMinimum,
    MaxContentMinimum,
    IntrinsicMaximum,
    MaxContentMaximum,
}

#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
pub(super) struct PhaseReplayCapture<'a> {
    pub(super) sync_growth_limits: bool,
    pub(super) phase_replay: &'a mut Vec<crate::LayoutGridTrackSizingPhaseReplayTrace>,
    pub(super) enabled: bool,
}

#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
struct FailedPhaseReplay {
    span: u16,
    phase: &'static str,
    sync_growth_limits: bool,
    tracks_before: Vec<crate::LayoutGridTrackSizingPhaseTrackTrace>,
    contributions: Vec<crate::LayoutGridTrackSizingPhaseContributionTrace>,
    failure_item: crate::NodeId,
    failure_reason: &'static str,
}

impl ContributionPhase {
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    pub(super) const fn trace_name(self) -> &'static str {
        match self {
            Self::Minimum => "minimum",
            Self::ContentBasedMinimum => "content-based-minimum",
            Self::MaxContentMinimum => "max-content-minimum",
            Self::IntrinsicMaximum => "intrinsic-maximum",
            Self::MaxContentMaximum => "max-content-maximum",
        }
    }

    pub(super) const fn contribution_kind(self) -> crate::LayoutGridTrackSizingContributionKind {
        match self {
            Self::Minimum => crate::LayoutGridTrackSizingContributionKind::Minimum,
            Self::ContentBasedMinimum | Self::IntrinsicMaximum => {
                crate::LayoutGridTrackSizingContributionKind::MinContent
            }
            Self::MaxContentMinimum | Self::MaxContentMaximum => {
                crate::LayoutGridTrackSizingContributionKind::MaxContent
            }
        }
    }

    pub(super) const fn grows_growth_limit(self) -> bool {
        matches!(self, Self::IntrinsicMaximum | Self::MaxContentMaximum)
    }

    pub(super) const fn grows_limit_in_beyond_step(self) -> bool {
        matches!(
            self,
            Self::Minimum | Self::ContentBasedMinimum | Self::MaxContentMinimum
        )
    }
}

fn item_row_range(
    items: &std::collections::BTreeMap<crate::NodeId, crate::GridItemInput>,
    item: crate::NodeId,
    expected_span: u16,
    track_count: usize,
) -> Option<std::ops::Range<usize>> {
    let placement = items.get(&item)?;
    let crate::GridPlacementInput::Line(start_line) = &placement.row_start else {
        return None;
    };
    let start = usize::try_from(start_line.checked_sub(1)?).ok()?;
    let end = match &placement.row_end {
        crate::GridPlacementInput::Span(span) => start.checked_add(usize::try_from(*span).ok()?)?,
        crate::GridPlacementInput::Line(end_line) => {
            usize::try_from(end_line.checked_sub(1)?).ok()?
        }
        _ => return None,
    };
    if start >= end || end > track_count || end - start != usize::from(expected_span) {
        return None;
    }
    Some(start..end)
}

pub(super) fn apply_phase<'a>(
    tracks: &mut [UnitTrack],
    items: &std::collections::BTreeMap<crate::NodeId, crate::GridItemInput>,
    contributions: impl Iterator<Item = &'a crate::LayoutGridTrackSizingContributionTrace>,
    span: u16,
    phase: ContributionPhase,
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")] replay: PhaseReplayCapture<'_>,
) -> Option<()> {
    let grows_growth_limit = phase.grows_growth_limit();
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    let PhaseReplayCapture {
        sync_growth_limits,
        phase_replay,
        enabled: capture_phase_replay,
    } = replay;
    let mut planned_increases = vec![None::<i64>; tracks.len()];
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    let mut tracks_before = capture_phase_replay.then(|| phase_track_states(tracks));
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    let mut contribution_traces = Vec::new();
    for contribution in contributions {
        let Some(range) = item_row_range(items, contribution.item, span, tracks.len()) else {
            #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
            if capture_phase_replay {
                record_failed_phase_replay(
                    phase_replay,
                    tracks,
                    FailedPhaseReplay {
                        span,
                        phase: phase.trace_name(),
                        sync_growth_limits,
                        tracks_before: tracks_before
                            .take()
                            .expect("capture stores the phase start"),
                        contributions: contribution_traces,
                        failure_item: contribution.item,
                        failure_reason: "invalid_item_row_range",
                    },
                );
            }
            return None;
        };
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        let covered_rows = if capture_phase_replay {
            range.clone().collect::<Vec<_>>()
        } else {
            Vec::new()
        };
        let affected = range
            .clone()
            .filter(|index| is_affected(tracks[*index].functions, phase))
            .collect::<Vec<_>>();
        if affected.is_empty() {
            #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
            if capture_phase_replay {
                contribution_traces.push(crate::LayoutGridTrackSizingPhaseContributionTrace {
                    item: contribution.item,
                    value_units: layout_unit_from_px(contribution.value),
                    covered_rows,
                    affected_rows: Vec::new(),
                    skip_reason: Some("no_affected_tracks".to_owned()),
                    spanned_units: 0,
                    remaining_before_shares: 0,
                    initial_candidate_order: Vec::new(),
                    initial_share_potentials: Vec::new(),
                    initial_share_steps: Vec::new(),
                    initial_shares: Vec::new(),
                    remaining_after_initial_shares: 0,
                    beyond_candidate_order: Vec::new(),
                    beyond_share_potentials: Vec::new(),
                    beyond_share_steps: Vec::new(),
                    beyond_shares: Vec::new(),
                    remaining_after_beyond_shares: 0,
                });
            }
            continue;
        }
        let Some(contribution_size) = layout_unit_from_px(contribution.value) else {
            #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
            if capture_phase_replay {
                record_failed_phase_replay(
                    phase_replay,
                    tracks,
                    FailedPhaseReplay {
                        span,
                        phase: phase.trace_name(),
                        sync_growth_limits,
                        tracks_before: tracks_before
                            .take()
                            .expect("capture stores the phase start"),
                        contributions: contribution_traces,
                        failure_item: contribution.item,
                        failure_reason: "invalid_contribution_layout_unit",
                    },
                );
            }
            return None;
        };
        let spanned_size = range.clone().try_fold(0_i64, |total, index| {
            total.checked_add(if grows_growth_limit {
                tracks[index]
                    .growth_limit
                    .unwrap_or(tracks[index].base_size)
            } else {
                tracks[index].base_size
            })
        })?;
        let mut extra_space = contribution_size.checked_sub(spanned_size)?.max(0);
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        let remaining_before_shares = extra_space;

        let mut item_increases = vec![0_i64; tracks.len()];
        let mut distribution_order = affected.clone();
        distribution_order.sort_by(|left, right| {
            compare_potential(
                growth_potential(&tracks[*left], grows_growth_limit, false, 0),
                growth_potential(&tracks[*right], grows_growth_limit, false, 0),
            )
        });
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        let initial_candidate_order = if capture_phase_replay {
            distribution_order
                .iter()
                .map(|&index| {
                    (
                        index,
                        distribution_potential(
                            &tracks[index],
                            grows_growth_limit,
                            true,
                            item_increases[index],
                            None,
                        ),
                    )
                })
                .collect()
        } else {
            Vec::new()
        };
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        let initial_share_potentials = if capture_phase_replay {
            distribution_order
                .iter()
                .map(|&index| {
                    (
                        index,
                        distribution_potential(
                            &tracks[index],
                            grows_growth_limit,
                            true,
                            item_increases[index],
                            None,
                        ),
                    )
                })
                .collect()
        } else {
            Vec::new()
        };
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        let mut initial_share_steps = Vec::new();
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        let initial_before_shares = capture_phase_replay.then(|| item_increases.clone());
        distribute_shares(
            tracks,
            &distribution_order,
            ShareDistributionState {
                item_increases: &mut item_increases,
                extra_space: &mut extra_space,
            },
            grows_growth_limit,
            true,
            None,
            #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
            capture_phase_replay.then_some(&mut initial_share_steps),
        )?;
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        let initial_shares = if let Some(before) = initial_before_shares {
            item_increases
                .iter()
                .zip(before)
                .map(|(after, before)| after.checked_sub(before))
                .collect::<Option<Vec<_>>>()?
        } else {
            Vec::new()
        };
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        let remaining_after_initial_shares = extra_space;
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        let mut beyond_candidate_order = Vec::new();
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        let mut beyond_share_potentials = Vec::new();
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        let mut beyond_share_steps = Vec::new();
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        let mut beyond_shares = if capture_phase_replay {
            vec![0_i64; tracks.len()]
        } else {
            Vec::new()
        };

        if extra_space > 0 {
            let mut beyond_order = if phase.grows_limit_in_beyond_step() {
                affected
                    .iter()
                    .copied()
                    .filter(|index| should_grow_beyond(tracks[*index].functions, phase))
                    .collect::<Vec<_>>()
            } else {
                affected.clone()
            };
            if beyond_order.is_empty() {
                beyond_order = affected.clone();
            }
            beyond_order.sort_by(|left, right| {
                compare_potential(
                    distribution_potential(
                        &tracks[*left],
                        grows_growth_limit,
                        false,
                        0,
                        Some(phase),
                    ),
                    distribution_potential(
                        &tracks[*right],
                        grows_growth_limit,
                        false,
                        0,
                        Some(phase),
                    ),
                )
            });
            #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
            if capture_phase_replay {
                beyond_candidate_order = beyond_order
                    .iter()
                    .map(|&index| {
                        (
                            index,
                            distribution_potential(
                                &tracks[index],
                                grows_growth_limit,
                                false,
                                0,
                                Some(phase),
                            ),
                        )
                    })
                    .collect();
                beyond_share_potentials = beyond_order
                    .iter()
                    .map(|&index| {
                        (
                            index,
                            distribution_potential(
                                &tracks[index],
                                grows_growth_limit,
                                false,
                                item_increases[index],
                                Some(phase),
                            ),
                        )
                    })
                    .collect();
            }
            #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
            let beyond_before_shares = capture_phase_replay.then(|| item_increases.clone());
            distribute_shares(
                tracks,
                &beyond_order,
                ShareDistributionState {
                    item_increases: &mut item_increases,
                    extra_space: &mut extra_space,
                },
                grows_growth_limit,
                false,
                Some(phase),
                #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
                capture_phase_replay.then_some(&mut beyond_share_steps),
            )?;
            #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
            if let Some(before) = beyond_before_shares {
                beyond_shares = item_increases
                    .iter()
                    .zip(before)
                    .map(|(after, before)| after.checked_sub(before))
                    .collect::<Option<Vec<_>>>()?;
            }
        }

        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        if capture_phase_replay {
            contribution_traces.push(crate::LayoutGridTrackSizingPhaseContributionTrace {
                item: contribution.item,
                value_units: Some(contribution_size),
                covered_rows,
                affected_rows: affected.clone(),
                skip_reason: None,
                spanned_units: spanned_size,
                remaining_before_shares,
                initial_candidate_order,
                initial_share_potentials,
                initial_share_steps,
                initial_shares,
                remaining_after_initial_shares,
                beyond_candidate_order,
                beyond_share_potentials,
                beyond_share_steps,
                beyond_shares,
                remaining_after_beyond_shares: extra_space,
            });
        }

        for index in affected {
            // Taffy는 영향받은 각 track에 growth limit 증가량 0도 기록한다.
            // 한도가 무한대여도 이 기록은 현재 base size로 한도를 확정한다.
            let planned = &mut planned_increases[index];
            *planned = Some(planned.unwrap_or_default().max(item_increases[index]));
        }
    }
    for (index, track) in tracks.iter_mut().enumerate() {
        let Some(increase) = planned_increases[index] else {
            track.infinitely_growable = false;
            continue;
        };
        if grows_growth_limit {
            let was_infinite = track.growth_limit.is_none();
            let previous = track.growth_limit.unwrap_or(track.base_size);
            track.growth_limit = Some(previous.checked_add(increase)?);
            track.infinitely_growable =
                matches!(phase, ContributionPhase::IntrinsicMaximum) && was_infinite;
        } else {
            track.base_size = track.base_size.checked_add(increase)?;
            track.infinitely_growable = false;
        }
    }
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    if let Some(tracks_before) = tracks_before {
        phase_replay.push(crate::LayoutGridTrackSizingPhaseReplayTrace {
            attempt_succeeded: false,
            attempt_failure: None,
            sync_growth_limits,
            phase_succeeded: true,
            failure_reason: None,
            failure_item: None,
            span,
            phase: phase.trace_name().to_owned(),
            tracks_before,
            contributions: contribution_traces,
            tracks_after: phase_track_states(tracks),
        });
    }
    Some(())
}

#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
fn record_failed_phase_replay(
    phase_replay: &mut Vec<crate::LayoutGridTrackSizingPhaseReplayTrace>,
    tracks: &[UnitTrack],
    failure: FailedPhaseReplay,
) {
    phase_replay.push(crate::LayoutGridTrackSizingPhaseReplayTrace {
        attempt_succeeded: false,
        attempt_failure: None,
        sync_growth_limits: failure.sync_growth_limits,
        phase_succeeded: false,
        failure_reason: Some(failure.failure_reason.to_owned()),
        failure_item: Some(failure.failure_item),
        span: failure.span,
        phase: failure.phase.to_owned(),
        tracks_before: failure.tracks_before,
        contributions: failure.contributions,
        tracks_after: phase_track_states(tracks),
    });
}

#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
fn phase_track_states(tracks: &[UnitTrack]) -> Vec<crate::LayoutGridTrackSizingPhaseTrackTrace> {
    tracks
        .iter()
        .enumerate()
        .map(
            |(index, track)| crate::LayoutGridTrackSizingPhaseTrackTrace {
                index,
                base_units: track.base_size,
                growth_limit_units: track.growth_limit,
                infinitely_growable: track.infinitely_growable,
                intrinsic_minimum: track.functions.intrinsic_minimum,
                min_content_minimum: track.functions.min_content_minimum,
                max_content_minimum: track.functions.max_content_minimum,
                intrinsic_maximum: track.functions.intrinsic_maximum,
                max_content_alike_maximum: track.functions.max_content_alike_maximum,
                fit_content_limit_units: track.functions.fit_content_limit,
            },
        )
        .collect()
}

struct ShareDistributionState<'a> {
    item_increases: &'a mut [i64],
    extra_space: &'a mut i64,
}

fn distribute_shares(
    tracks: &[UnitTrack],
    order: &[usize],
    state: ShareDistributionState<'_>,
    grows_growth_limit: bool,
    enforce_infinite_growth: bool,
    beyond_phase: Option<ContributionPhase>,
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")] mut share_steps: Option<
        &mut Vec<crate::LayoutGridTrackSizingShareStepTrace>,
    >,
) -> Option<()> {
    let ShareDistributionState {
        item_increases,
        extra_space,
    } = state;
    let mut growable_count = order
        .iter()
        .filter(|index| {
            is_positive_potential(distribution_potential(
                &tracks[**index],
                grows_growth_limit,
                enforce_infinite_growth,
                item_increases[**index],
                beyond_phase,
            ))
        })
        .count();
    let mut share_ratio_sum = growable_count;
    for (order_position, &index) in order.iter().enumerate() {
        #[cfg(not(feature = "c11-4-grid-track-sizing-fixture-test"))]
        let _ = order_position;
        if growable_count == 0 || *extra_space == 0 {
            #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
            if let Some(steps) = share_steps.as_deref_mut() {
                let disposition = if *extra_space == 0 {
                    "no_remaining_space"
                } else {
                    "no_growable_tracks"
                };
                for (tail_position, &tail_index) in order.iter().enumerate().skip(order_position) {
                    let potential = distribution_potential(
                        &tracks[tail_index],
                        grows_growth_limit,
                        enforce_infinite_growth,
                        item_increases[tail_index],
                        beyond_phase,
                    );
                    steps.push(crate::LayoutGridTrackSizingShareStepTrace {
                        order_position: tail_position,
                        track_index: tail_index,
                        potential_units: potential,
                        eligible: is_positive_potential(potential),
                        eligible_count_before: growable_count,
                        share_ratio_sum_before: share_ratio_sum,
                        remaining_before_units: *extra_space,
                        share_units: 0,
                        remaining_after_units: *extra_space,
                        disposition: disposition.to_owned(),
                    });
                }
            }
            break;
        }
        let potential = distribution_potential(
            &tracks[index],
            grows_growth_limit,
            enforce_infinite_growth,
            item_increases[index],
            beyond_phase,
        );
        if !is_positive_potential(potential) {
            #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
            if let Some(steps) = share_steps.as_deref_mut() {
                steps.push(crate::LayoutGridTrackSizingShareStepTrace {
                    order_position,
                    track_index: index,
                    potential_units: potential,
                    eligible: false,
                    eligible_count_before: growable_count,
                    share_ratio_sum_before: share_ratio_sum,
                    remaining_before_units: *extra_space,
                    share_units: 0,
                    remaining_after_units: *extra_space,
                    disposition: "ineligible".to_owned(),
                });
            }
            continue;
        }
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        let remaining_before = *extra_space;
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        let eligible_count_before = growable_count;
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        let share_ratio_sum_before = share_ratio_sum;
        let share = if share_ratio_sum == 1 {
            *extra_space
        } else {
            *extra_space / i64::try_from(share_ratio_sum).expect("small track count")
        };
        let share = potential.map_or(share, |limit| share.min(limit));
        item_increases[index] = item_increases[index].checked_add(share)?;
        *extra_space = extra_space.checked_sub(share)?;
        growable_count -= 1;
        share_ratio_sum -= 1;
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        if let Some(steps) = share_steps.as_deref_mut() {
            steps.push(crate::LayoutGridTrackSizingShareStepTrace {
                order_position,
                track_index: index,
                potential_units: potential,
                eligible: true,
                eligible_count_before,
                share_ratio_sum_before,
                remaining_before_units: remaining_before,
                share_units: share,
                remaining_after_units: *extra_space,
                disposition: "shared".to_owned(),
            });
        }
    }
    Some(())
}

fn distribution_potential(
    track: &UnitTrack,
    grows_growth_limit: bool,
    enforce_infinite_growth: bool,
    item_increase: i64,
    beyond_phase: Option<ContributionPhase>,
) -> Option<i64> {
    if !grows_growth_limit {
        match beyond_phase {
            Some(ContributionPhase::Minimum | ContributionPhase::ContentBasedMinimum) => {
                // Grid's minimum and content-based-minimum contributions may grow intrinsic
                // max tracks beyond their growth limit; fit-content limits do not apply here.
                return None;
            }
            Some(ContributionPhase::MaxContentMinimum) => {
                // Max-content contributions remain limited by fit-content() where present.
                return track.functions.fit_content_limit.map(|limit| {
                    remaining_growth_potential(limit, track.base_size, item_increase)
                });
            }
            Some(ContributionPhase::IntrinsicMaximum | ContributionPhase::MaxContentMaximum)
            | None => {}
        }
    }
    growth_potential(
        track,
        grows_growth_limit,
        enforce_infinite_growth,
        item_increase,
    )
}

fn is_affected(functions: TrackFunctions, phase: ContributionPhase) -> bool {
    match phase {
        ContributionPhase::Minimum => functions.intrinsic_minimum,
        ContributionPhase::ContentBasedMinimum => functions.min_content_minimum,
        ContributionPhase::MaxContentMinimum => functions.max_content_minimum,
        ContributionPhase::IntrinsicMaximum => functions.intrinsic_maximum,
        ContributionPhase::MaxContentMaximum => functions.max_content_alike_maximum,
    }
}

fn should_grow_beyond(functions: TrackFunctions, phase: ContributionPhase) -> bool {
    match phase {
        ContributionPhase::Minimum | ContributionPhase::ContentBasedMinimum => {
            functions.intrinsic_maximum
        }
        ContributionPhase::MaxContentMinimum => functions.max_content_alike_maximum,
        ContributionPhase::IntrinsicMaximum | ContributionPhase::MaxContentMaximum => false,
    }
}

fn remaining_growth_potential(limit: i64, base_size: i64, item_increase: i64) -> i64 {
    base_size
        .checked_add(item_increase)
        .and_then(|used| limit.checked_sub(used))
        .unwrap_or(0)
        .max(0)
}

/// `None`은 무한 growth potential을 나타내며 유한 potential은 0 아래로 내려가지 않는다.
fn growth_potential(
    track: &UnitTrack,
    grows_growth_limit: bool,
    enforce_infinite_growth: bool,
    item_increase: i64,
) -> Option<i64> {
    if grows_growth_limit {
        if enforce_infinite_growth && track.growth_limit.is_some() && !track.infinitely_growable {
            return Some(0);
        }
        track.functions.fit_content_limit.map(|limit| {
            remaining_growth_potential(
                limit,
                track.growth_limit.unwrap_or(track.base_size),
                item_increase,
            )
        })
    } else {
        track
            .growth_limit
            .map(|limit| remaining_growth_potential(limit, track.base_size, item_increase))
    }
}

fn is_positive_potential(potential: Option<i64>) -> bool {
    potential.is_none_or(|value| value > 0)
}

fn compare_potential(left: Option<i64>, right: Option<i64>) -> std::cmp::Ordering {
    match (left, right) {
        (Some(left), Some(right)) => left.cmp(&right),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    }
}

#[cfg(all(test, feature = "c11-4-grid-track-sizing-fixture-test"))]
mod tests {
    use super::*;
    use crate::{GridItemInput, GridPlacementInput, LayoutGridTrackSizingContributionTrace};
    use std::collections::BTreeMap;

    fn track(base_size: i64, growth_limit: Option<i64>) -> UnitTrack {
        UnitTrack {
            base_size,
            growth_limit,
            infinitely_growable: false,
            functions: TrackFunctions {
                intrinsic_minimum: true,
                min_content_minimum: false,
                max_content_minimum: false,
                intrinsic_maximum: false,
                max_content_alike_maximum: false,
                fit_content_limit: None,
            },
        }
    }

    #[test]
    fn apply_phase_rejects_an_overflowing_spanned_row_total() {
        let item = spinon_core::NodeId::new(1).unwrap();
        let items = BTreeMap::from([(
            item,
            GridItemInput {
                row_start: GridPlacementInput::Line(1),
                row_end: GridPlacementInput::Span(2),
                ..GridItemInput::default()
            },
        )]);
        let contribution = LayoutGridTrackSizingContributionTrace {
            item,
            kind: crate::LayoutGridTrackSizingContributionKind::Minimum,
            span: 2,
            crosses_flexible_track: false,
            value: 0.0,
            minimum_source: None,
        };
        let mut tracks = vec![track(i64::MAX, Some(i64::MAX)), track(1, Some(1))];
        let mut phase_replay = Vec::new();

        assert!(
            apply_phase(
                &mut tracks,
                &items,
                std::iter::once(&contribution),
                2,
                ContributionPhase::Minimum,
                PhaseReplayCapture {
                    sync_growth_limits: false,
                    phase_replay: &mut phase_replay,
                    enabled: false,
                },
            )
            .is_none()
        );
    }

    #[test]
    fn distribute_shares_rejects_an_overflowing_accumulated_share() {
        let tracks = [track(0, None)];
        let mut item_increases = [i64::MAX];
        let mut extra_space = 1;
        let mut share_steps = Vec::new();

        assert!(
            distribute_shares(
                &tracks,
                &[0],
                ShareDistributionState {
                    item_increases: &mut item_increases,
                    extra_space: &mut extra_space,
                },
                false,
                false,
                None,
                Some(&mut share_steps),
            )
            .is_none()
        );
    }
}
