//! Implements the track sizing algorithm
//! <https://www.w3.org/TR/css-grid-1/#layout-algorithm>
use super::types::{GridItem, GridTrack, GridTrackKind, TrackCounts};
use super::{GridTrackSizingStageKind, GridTrackSizingTrace};
use crate::geometry::{AbstractAxis, Line, Size};
use crate::style::{AlignContent, AlignContentKeyword, AlignItemsKeyword, AvailableSpace};
use crate::style_helpers::TaffyMinContent;
use crate::tree::{LayoutPartialTree, LayoutPartialTreeExt, SizingMode};
use crate::util::sys::{f32_max, f32_min, Vec};
use crate::util::{FrontBackVecBuilder, MaybeMath, ResolveOrZero};
use crate::CompactLength;

/// Takes an axis, and a list of grid items sorted firstly by whether they cross a flex track
/// in the specified axis (items that don't cross a flex track first) and then by the number
/// of tracks they cross in specified axis (ascending order).
///
/// The list holds references so that the `GridItem`s themselves stay in document order and
/// only the (pointer-sized) references are sorted.
struct ItemBatcher {
    /// The axis in which the ItemBatcher is operating. Used when querying properties from items.
    axis: AbstractAxis,
    /// The starting index of the current batch
    index_offset: usize,
    /// The span of the items in the current batch
    current_span: u16,
    /// Whether the current batch of items cross a flexible track
    current_is_flex: bool,
}

impl ItemBatcher {
    /// Create a new ItemBatcher for the specified axis
    #[inline(always)]
    fn new(axis: AbstractAxis) -> Self {
        ItemBatcher {
            index_offset: 0,
            axis,
            current_span: 1,
            current_is_flex: false,
        }
    }

    /// This is basically a manual version of Iterator::next which passes `items`
    /// in as a parameter on each iteration to work around borrow checker rules
    #[inline]
    fn next<'items, 'a>(
        &mut self,
        items: &'items mut [&'a mut GridItem],
    ) -> Option<(&'items mut [&'a mut GridItem], bool)> {
        if self.current_is_flex || self.index_offset >= items.len() {
            return None;
        }

        let item = &items[self.index_offset];
        self.current_span = item.span(self.axis);
        self.current_is_flex = item.crosses_flexible_track(self.axis);

        let next_index_offset = if self.current_is_flex {
            items.len()
        } else {
            items
                .iter()
                .position(|item: &&mut GridItem| {
                    item.crosses_flexible_track(self.axis)
                        || item.span(self.axis) > self.current_span
                })
                .unwrap_or(items.len())
        };

        let batch_range = self.index_offset..next_index_offset;
        self.index_offset = next_index_offset;

        let batch = &mut items[batch_range];
        Some((batch, self.current_is_flex))
    }
}

/// This struct captures a bunch of variables which are used to compute the intrinsic sizes of children so that those variables
/// don't have to be passed around all over the place below. It then has methods that implement the intrinsic sizing computations
struct IntrinsicSizeMeasurer<'tree, 'oat, 'trace, Tree, EstimateFunction>
where
    Tree: LayoutPartialTree,
    EstimateFunction: Fn(&GridTrack, Option<f32>, &Tree) -> Option<f32>,
{
    /// The layout tree
    tree: &'tree mut Tree,
    /// The tracks in the opposite axis to the one we are currently sizing
    other_axis_tracks: &'oat [GridTrack],
    /// A function that computes an estimate of an other-axis track's size which is passed to
    /// the child size measurement functions
    get_track_size_estimate: EstimateFunction,
    /// The axis we are currently sizing
    axis: AbstractAxis,
    /// The available grid space
    inner_node_size: Size<Option<f32>>,
    /// item contribution 관찰값을 받는 선택적 제한 trace입니다.
    trace: Option<&'trace mut GridTrackSizingTrace>,
}

impl<Tree, EstimateFunction> IntrinsicSizeMeasurer<'_, '_, '_, Tree, EstimateFunction>
where
    Tree: LayoutPartialTree,
    EstimateFunction: Fn(&GridTrack, Option<f32>, &Tree) -> Option<f32>,
{
    /// Compute the available_space to be passed to the child sizing functions
    /// These are estimates based on either the max track sizing function or the provisional base size in the opposite
    /// axis to the one currently being sized.
    /// https://www.w3.org/TR/css-grid-1/#algo-overview
    #[inline(always)]
    fn grid_area_size(&self, item: &mut GridItem, axis_tracks: &[GridTrack]) -> Size<Option<f32>> {
        item.grid_area_size_cached(
            self.axis,
            axis_tracks,
            self.other_axis_tracks,
            self.inner_node_size,
            |track, basis| (self.get_track_size_estimate)(track, basis, self.tree),
            &|val, basis| self.tree.calc(val, basis),
        )
    }

    /// Compute the item's resolved margins for size contributions. Horizontal percentage margins always resolve
    /// to zero if the container size is indefinite as otherwise this would introduce a cyclic dependency.
    #[inline(always)]
    fn margins_axis_sums_with_baseline_shims(
        &self,
        item: &GridItem,
        percentage_basis: Option<f32>,
    ) -> Size<f32> {
        item.margins_axis_sums_with_baseline_shims(percentage_basis, self.tree)
    }

    /// Simple pass-through function to `LayoutPartialTreeExt::calc`
    #[inline(always)]
    fn calc(&self, val: *const (), basis: f32) -> f32 {
        self.tree.calc(val, basis)
    }

    /// Retrieve the item's min content contribution from the cache or compute it using the provided parameters
    #[inline(always)]
    fn min_content_contribution(&mut self, item: &mut GridItem, axis_tracks: &[GridTrack]) -> f32 {
        let grid_area_size = self.grid_area_size(item, axis_tracks);
        let available_space = grid_area_size.with(self.axis, None);
        let margin_axis_sums =
            self.margins_axis_sums_with_baseline_shims(item, available_space.width);
        let contribution = item.min_content_contribution_cached(
            self.axis,
            self.tree,
            grid_area_size,
            available_space,
        );
        let contribution = contribution + margin_axis_sums.get(self.axis);
        self.record_contribution(
            item,
            super::GridTrackSizingContributionKind::MinContent,
            contribution,
            None,
        );
        contribution
    }

    /// Retrieve the item's max content contribution from the cache or compute it using the provided parameters
    #[inline(always)]
    fn max_content_contribution(&mut self, item: &mut GridItem, axis_tracks: &[GridTrack]) -> f32 {
        let grid_area_size = self.grid_area_size(item, axis_tracks);
        let available_space = grid_area_size.with(self.axis, None);
        let margin_axis_sums =
            self.margins_axis_sums_with_baseline_shims(item, available_space.width);
        let contribution = item.max_content_contribution_cached(
            self.axis,
            self.tree,
            grid_area_size,
            available_space,
        );
        let contribution = contribution + margin_axis_sums.get(self.axis);
        self.record_contribution(
            item,
            super::GridTrackSizingContributionKind::MaxContent,
            contribution,
            None,
        );
        contribution
    }

    /// The minimum contribution of an item is the smallest outer size it can have.
    /// Specifically:
    ///   - If the item’s computed preferred size behaves as auto or depends on the size of its containing block in the relevant axis:
    ///     Its minimum contribution is the outer size that would result from assuming the item’s used minimum size as its preferred size;
    ///   - Else the item’s minimum contribution is its min-content contribution.
    ///
    /// Because the minimum contribution often depends on the size of the item’s content, it is considered a type of intrinsic size contribution.
    #[inline(always)]
    fn minimum_contribution(&mut self, item: &mut GridItem, axis_tracks: &[GridTrack]) -> f32 {
        let grid_area_size = self.grid_area_size(item, axis_tracks);
        let available_space = grid_area_size.with(self.axis, None);
        let margin_axis_sums =
            self.margins_axis_sums_with_baseline_shims(item, available_space.width);
        let contribution = item.minimum_contribution_cached(
            self.tree,
            self.axis,
            axis_tracks,
            self.other_axis_tracks,
            grid_area_size,
            self.inner_node_size,
        );
        // 자동 최소 높이의 고정 상한은 기준선 보정량까지 포함합니다.
        // 행을 여러 개 차지하면 내부 간격도 상한에 이미 반영돼 있습니다.
        // 상한이 0인 경우에도 보정량 자체와 바깥 여백은 남깁니다.
        let inner = match contribution.source {
            super::GridTrackSizingMinimumContributionSource::AutomaticMinimum {
                fixed_track_limit: Some(limit),
                ..
            } if self.axis == AbstractAxis::Block && item.baseline_shim > 0.0 => f32_min(
                contribution.value,
                f32_max(0.0, limit as f32 - item.baseline_shim),
            ),
            _ => contribution.value,
        };
        let value = inner + margin_axis_sums.get(self.axis);
        self.record_contribution(
            item,
            super::GridTrackSizingContributionKind::Minimum,
            value,
            Some(contribution.source),
        );
        value
    }

    #[inline(always)]
    /// trace가 켜졌을 때 item contribution 질의를 하나 저장합니다.
    fn record_contribution(
        &mut self,
        item: &GridItem,
        kind: super::GridTrackSizingContributionKind,
        value: f32,
        minimum_source: Option<super::GridTrackSizingMinimumContributionSource>,
    ) {
        if let Some(trace) = self.trace.as_deref_mut() {
            trace.record_contribution(
                item.node,
                kind,
                item.span(self.axis),
                item.crosses_flexible_track(self.axis),
                value,
                minimum_source,
            );
        }
    }
}

/// When applying the track sizing algorithm and estimating the size in the other axis for content sizing items
/// we should take into account align-content/justify-content if both the grid container and all items in the
/// other axis have definite sizes. This function computes such a per-gutter additional size adjustment.
#[inline(always)]
pub(super) fn compute_alignment_gutter_adjustment(
    alignment: AlignContent,
    axis_inner_node_size: Option<f32>,
    get_track_size_estimate: impl Fn(&GridTrack, Option<f32>) -> Option<f32>,
    tracks: &[GridTrack],
) -> f32 {
    if tracks.len() <= 1 {
        return 0.0;
    }

    // As items never cross the outermost gutters in a grid, we can simplify our calculations by
    // treating Start and End the same. The safety modifier doesn't influence gutter weight;
    // overflow fallback is handled when offsets are computed.
    let outer_gutter_weight = match alignment.keyword() {
        AlignContentKeyword::Start
        | AlignContentKeyword::FlexStart
        | AlignContentKeyword::End
        | AlignContentKeyword::FlexEnd
        | AlignContentKeyword::Center => 1,
        // Normal is resolved to Stretch in `compute_grid_layout`
        AlignContentKeyword::Normal | AlignContentKeyword::Stretch => 0,
        AlignContentKeyword::SpaceBetween => 0,
        AlignContentKeyword::SpaceAround => 1,
        AlignContentKeyword::SpaceEvenly => 1,
    };

    let inner_gutter_weight = match alignment.keyword() {
        AlignContentKeyword::FlexStart
        | AlignContentKeyword::Start
        | AlignContentKeyword::FlexEnd
        | AlignContentKeyword::End
        | AlignContentKeyword::Center
        | AlignContentKeyword::Normal
        | AlignContentKeyword::Stretch => 0,
        AlignContentKeyword::SpaceBetween => 1,
        AlignContentKeyword::SpaceAround => 2,
        AlignContentKeyword::SpaceEvenly => 1,
    };

    if inner_gutter_weight == 0 {
        return 0.0;
    }

    if let Some(axis_inner_node_size) = axis_inner_node_size {
        let free_space = tracks
            .iter()
            .map(|track| get_track_size_estimate(track, Some(axis_inner_node_size)))
            .sum::<Option<f32>>()
            .map(|track_size_sum| f32_max(0.0, axis_inner_node_size - track_size_sum))
            .unwrap_or(0.0);

        let weighted_track_count = (((tracks.len() - 3) / 2) * inner_gutter_weight as usize)
            + (2 * outer_gutter_weight as usize);

        if weighted_track_count == 0 {
            return 0.0;
        }
        let spacing = (free_space / weighted_track_count as f32) * inner_gutter_weight as f32;
        return super::alignment::grid_alignment_offset(spacing, alignment.keyword());
    }

    0.0
}

/// Convert origin-zero coordinates track placement in grid track vector indexes
#[inline(always)]
pub(super) fn resolve_item_track_indexes(
    items: &mut [GridItem],
    column_counts: TrackCounts,
    row_counts: TrackCounts,
) {
    for item in items {
        item.column_indexes = item
            .column
            .map(|line| line.into_track_vec_index(column_counts) as u16);
        item.row_indexes = item
            .row
            .map(|line| line.into_track_vec_index(row_counts) as u16);
    }
}

/// Determine (in each axis) whether the item crosses any flexible tracks
#[inline(always)]
pub(super) fn determine_if_item_crosses_flexible_or_intrinsic_tracks(
    items: &mut Vec<GridItem>,
    columns: &[GridTrack],
    rows: &[GridTrack],
) {
    for item in items {
        item.crosses_flexible_column = item
            .track_range_excluding_lines(AbstractAxis::Inline)
            .any(|i| columns[i].is_flexible());
        item.crosses_intrinsic_column = item
            .track_range_excluding_lines(AbstractAxis::Inline)
            .any(|i| columns[i].has_intrinsic_sizing_function());
        item.crosses_flexible_row = item
            .track_range_excluding_lines(AbstractAxis::Block)
            .any(|i| rows[i].is_flexible());
        item.crosses_intrinsic_row = item
            .track_range_excluding_lines(AbstractAxis::Block)
            .any(|i| rows[i].has_intrinsic_sizing_function());
    }
}

/// Track sizing algorithm
/// Note: Gutters are treated as empty fixed-size tracks for the purpose of the track sizing algorithm.
#[allow(clippy::too_many_arguments)]
pub(super) fn track_sizing_algorithm<Tree: LayoutPartialTree>(
    tree: &mut Tree,
    axis: AbstractAxis,
    axis_min_size: Option<f32>,
    axis_max_size: Option<f32>,
    axis_alignment: AlignContent,
    other_axis_alignment: AlignContent,
    available_grid_space: Size<AvailableSpace>,
    inner_node_size: Size<Option<f32>>,
    axis_tracks: &mut [GridTrack],
    other_axis_tracks: &mut [GridTrack],
    items: &mut [GridItem],
    get_track_size_estimate: fn(&GridTrack, Option<f32>, &Tree) -> Option<f32>,
    has_baseline_aligned_item: bool,
    preserve_existing_base_sizes: bool,
    fixture_trace_context: super::GridTrackSizingPassContextOption,
    mut trace: Option<&mut GridTrackSizingTrace>,
) {
    // 11.4 Initialise Track sizes
    // Initialize each track’s base size and growth limit.
    let percentage_basis = inner_node_size.get(axis).or(axis_min_size);
    if let Some(trace) = trace.as_deref_mut() {
        trace.begin_pass(axis, fixture_trace_context, percentage_basis);
    }
    let axis_inner_node_size = inner_node_size.get(axis);
    initialize_track_sizes(
        tree,
        axis_tracks,
        percentage_basis,
        axis_inner_node_size,
        preserve_existing_base_sizes,
    );

    // Resolve fit-content() limits against the container's inner size (these are fixed for the rest of this pass)
    for track in axis_tracks.iter_mut() {
        track.resolve_fit_content_limit(axis_inner_node_size, |val, basis| tree.calc(val, basis));
        if track.max_track_sizing_function.is_fit_content() {
            track.fit_content_limit = super::alignment::floor_grid_length(track.fit_content_limit);
        }
    }
    if let Some(trace) = trace.as_deref_mut() {
        trace.record_stage(GridTrackSizingStageKind::Initialize, axis_tracks);
    }

    // 11.5.1 Shim item baselines
    if has_baseline_aligned_item {
        resolve_item_baselines(tree, axis, items, inner_node_size);
    }

    // If all tracks have a fixed min track sizing function and base_size = growth_limit,
    // then the track sizes are already final and we can skip the rest of this function.
    // Note that tracks with an intrinsic min track sizing function can still grow beyond
    // a fixed growth limit (e.g. minmax(auto, 0px)), so they cannot be skipped.
    if axis_tracks.iter().all(|track| {
        track.base_size == track.growth_limit
            && track
                .min_track_sizing_function
                .definite_value(percentage_basis, |val, basis| tree.calc(val, basis))
                .is_some()
    }) {
        if let Some(trace) = trace.as_deref_mut() {
            trace.record_stage(GridTrackSizingStageKind::FixedTrackEarlyReturn, axis_tracks);
        }
        return;
    }

    // Pre-computations for 11.5 Resolve Intrinsic Track Sizes

    // Compute an additional amount to add to each spanned gutter when computing item's estimated size in the
    // in the opposite axis based on the alignment, container size, and estimated track sizes in that axis
    let gutter_alignment_adjustment = compute_alignment_gutter_adjustment(
        other_axis_alignment,
        inner_node_size.get(axis.other()),
        |track, basis| get_track_size_estimate(track, basis, tree),
        other_axis_tracks,
    );
    if other_axis_tracks.len() > 3 {
        let len = other_axis_tracks.len();
        let inner_gutter_tracks = other_axis_tracks[2..len].iter_mut().step_by(2);
        for track in inner_gutter_tracks {
            track.content_alignment_adjustment = gutter_alignment_adjustment;
        }
    }

    // 11.5 Resolve Intrinsic Track Sizes
    resolve_intrinsic_track_sizes(
        tree,
        axis,
        axis_tracks,
        other_axis_tracks,
        items,
        available_grid_space.get(axis),
        inner_node_size,
        get_track_size_estimate,
        trace.as_deref_mut(),
    );
    if let Some(trace) = trace.as_deref_mut() {
        trace.record_stage(
            GridTrackSizingStageKind::IntrinsicSizingComplete,
            axis_tracks,
        );
    }

    // 11.6. Maximise Tracks
    // Distributes free space (if any) to tracks with FINITE growth limits, up to their limits.
    maximise_tracks(axis_tracks, available_grid_space.get(axis));
    if let Some(trace) = trace.as_deref_mut() {
        trace.record_stage(GridTrackSizingStageKind::MaximizeTracks, axis_tracks);
    }

    // For the purpose of the final two expansion steps ("Expand Flexible Tracks" and "Stretch auto Tracks"), we only want to expand
    // into space generated by the grid container's size (as defined by either it's preferred size style or by it's parent node through
    // something like stretch alignment), not just any available space. To do this we map definite available space to AvailableSpace::MaxContent
    // in the case that inner_node_size is None. A min-content constraint in the block axis is also mapped to AvailableSpace::MaxContent,
    // as the min-content block size of a grid container is its max-content block size.
    let axis_available_space_for_expansion =
        if let Some(available_space) = inner_node_size.get(axis) {
            AvailableSpace::Definite(available_space)
        } else {
            match available_grid_space.get(axis) {
                AvailableSpace::MinContent if axis == AbstractAxis::Inline => {
                    AvailableSpace::MinContent
                }
                _ => AvailableSpace::MaxContent,
            }
        };

    // 11.7. Expand Flexible Tracks
    // This step sizes flexible tracks using the largest value it can assign to an fr without exceeding the available space.
    expand_flexible_tracks(
        tree,
        axis,
        axis_tracks,
        other_axis_tracks,
        items,
        axis_min_size,
        axis_max_size,
        axis_available_space_for_expansion,
        inner_node_size,
        get_track_size_estimate,
        trace.as_deref_mut(),
    );
    if let Some(trace) = trace.as_deref_mut() {
        trace.record_stage(GridTrackSizingStageKind::ExpandFlexibleTracks, axis_tracks);
    }

    // 11.8. Stretch auto Tracks
    // This step expands tracks that have an auto max track sizing function by dividing any remaining positive, definite free space equally amongst them.
    if axis_alignment == AlignContent::STRETCH {
        stretch_auto_tracks(
            axis_tracks,
            axis_min_size,
            axis_available_space_for_expansion,
        );
    }
    if let Some(trace) = trace {
        trace.record_stage(
            GridTrackSizingStageKind::StretchAutoTracks {
                applied: axis_alignment == AlignContent::STRETCH,
            },
            axis_tracks,
        );
    }
}

/// Whether it is a minimum or maximum size's space being distributed
/// This controls behaviour of the space distribution algorithm when distributing beyond limits
/// See "distributing space beyond limits" at https://www.w3.org/TR/css-grid-1/#extra-space
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum IntrinsicContributionType {
    /// It's a minimum size's space being distributed
    Minimum,
    /// It's a maximum size's space being distributed
    Maximum,
}

/// Add any planned base size increases to the base size after a round of distributing space to base sizes
/// Reset the planed base size increase to zero ready for the next round.
#[inline(always)]
fn flush_planned_base_size_increases(tracks: &mut [GridTrack]) {
    for track in tracks {
        track.base_size += track.base_size_planned_increase;
        track.base_size_planned_increase = 0.0;
    }
}

/// Add any planned growth limit increases to the growth limit after a round of distributing space to growth limits
/// Reset the planed growth limit increase to zero ready for the next round.
#[inline(always)]
fn flush_planned_growth_limit_increases(tracks: &mut [GridTrack], set_infinitely_growable: bool) {
    for track in tracks {
        if track.growth_limit_was_affected {
            let growth_limit_was_infinite = track.growth_limit == f32::INFINITY;
            track.growth_limit = if growth_limit_was_infinite {
                track.base_size + track.growth_limit_planned_increase
            } else {
                track.growth_limit + track.growth_limit_planned_increase
            };
            track.infinitely_growable = set_infinitely_growable && growth_limit_was_infinite;
        } else {
            track.infinitely_growable = false;
        }
        track.growth_limit_planned_increase = 0.0;
        track.growth_limit_was_affected = false;
    }
}

/// 11.4 Initialise Track sizes
/// Initialize each track’s base size and growth limit.
#[inline(always)]
fn initialize_track_sizes(
    tree: &impl LayoutPartialTree,
    axis_tracks: &mut [GridTrack],
    percentage_basis: Option<f32>,
    axis_inner_node_size: Option<f32>,
    preserve_existing_base_sizes: bool,
) {
    for track in axis_tracks.iter_mut() {
        let previous_base_size = track.base_size;
        // Grid 고유 크기 계산에서 순환 백분율 gap은 0으로 기여한다.
        // 확정된 최소 크기가 다른 track의 백분율 기준으로 쓰여도 gutter에는 적용하지 않는다.
        // 이렇게 하면 calc()의 고정 길이 항은 보존하면서 순환 백분율 항만 제외할 수 있다.
        let track_percentage_basis =
            if track.kind == GridTrackKind::Gutter && axis_inner_node_size.is_none() {
                Some(0.0)
            } else {
                percentage_basis
            };

        // For each track, if the track’s min track sizing function is:
        // - A fixed sizing function
        //     Resolve to an absolute length and use that size as the track’s initial base size.
        //     Note: Indefinite lengths cannot occur, as they’re treated as auto.
        // - An intrinsic sizing function
        //     Use an initial base size of zero.
        let root_html_cyclic_calc_minimum_is_auto = track.cyclic_calc_minimum_is_auto
            && axis_inner_node_size.is_none()
            && percentage_basis.is_none();
        let resolved_minimum = if root_html_cyclic_calc_minimum_is_auto {
            // 이 opt-in profile은 cyclic calc 최소값 전체를 intrinsic 크기 계산에서 auto로 둡니다.
            0.0
        } else {
            track
                .min_track_sizing_function
                .definite_value(track_percentage_basis, |val, basis| tree.calc(val, basis))
                .or_else(|| {
                    // 일반 Grid에서는 calc()의 절대 항을 보존합니다.
                    (track.kind == GridTrackKind::Track
                        && axis_inner_node_size.is_none()
                        && track.min_track_sizing_function.uses_percentage())
                    .then(|| {
                        track
                            .min_track_sizing_function
                            .definite_value(Some(0.0), |val, basis| tree.calc(val, basis))
                    })
                    .flatten()
                })
                .unwrap_or(0.0)
        };
        // A cyclic percentage min track sizing function is treated as auto while the grid's
        // intrinsic size is calculated. Once it resolves, keep the intrinsic item contribution
        // already distributed to the track; reinitializing it to a smaller percentage minimum
        // would lose that contribution. A percentage max function does not get this treatment.
        track.base_size = if preserve_existing_base_sizes
            && track.min_track_sizing_function.uses_percentage()
            && track.max_track_sizing_function.is_intrinsic()
        {
            f32_max(previous_base_size, resolved_minimum)
        } else {
            resolved_minimum
        };

        // For each track, if the track’s max track sizing function is:
        // - A fixed sizing function
        //     Resolve to an absolute length and use that size as the track’s initial growth limit.
        // - An intrinsic sizing function
        //     Use an initial growth limit of infinity.
        // - A flexible sizing function
        //     Use an initial growth limit of infinity.
        track.growth_limit = track
            .max_track_sizing_function
            .definite_value(track_percentage_basis, |val, basis| tree.calc(val, basis))
            .unwrap_or(f32::INFINITY);

        // In all cases, if the growth limit is less than the base size, increase the growth limit to match the base size.
        if track.growth_limit < track.base_size {
            track.growth_limit = track.base_size;
        }
        track.growth_limit_was_affected = false;
    }
}

/// 11.5.1 Shim baseline-aligned items so their intrinsic size contributions reflect their baseline alignment.
fn resolve_item_baselines(
    tree: &mut impl LayoutPartialTree,
    axis: AbstractAxis,
    items: &mut [GridItem],
    inner_node_size: Size<Option<f32>>,
) {
    // 여러 행에 걸친 항목은 첫 기준선은 시작 행에서, 마지막 기준선은
    // 끝 행에서 공유합니다. 배치할 때와 같은 행에 여유 높이를 반영합니다.
    let other_axis = axis.other();
    let row_edge = |item: &GridItem| {
        let placement = item.placement(other_axis);
        if item.align_self.keyword == AlignItemsKeyword::LastBaseline {
            placement.end
        } else {
            placement.start
        }
    };
    let mut items: Vec<&mut GridItem> = items.iter_mut().collect();
    items.sort_by_key(|item| row_edge(item));

    let mut remaining_items = &mut items[0..];
    while !remaining_items.is_empty() {
        let current_edge = row_edge(remaining_items[0]);
        let next_row_first_item = remaining_items
            .iter()
            .position(|item| row_edge(item) != current_edge);

        // Use this index to split the `remaining_items` slice in two slices:
        //    - A `row_items` slice containing the items (that start) in the current row
        //    - A new `remaining_items` consisting of the remainder of the `remaining_items` slice
        //      that hasn't been split off into `row_items
        let row_items = if let Some(index) = next_row_first_item {
            let (row_items, tail) = remaining_items.split_at_mut(index);
            remaining_items = tail;
            row_items
        } else {
            let row_items = remaining_items;
            remaining_items = &mut [];
            row_items
        };

        for item in row_items.iter_mut() {
            item.baseline_shim = 0.0;
        }

        // First- and last-baseline items have different baseline-sharing groups and shim edges.
        for baseline_kind in [AlignItemsKeyword::Baseline, AlignItemsKeyword::LastBaseline] {
            let participates_in_group = |item: &&&mut GridItem| {
                item.participates_in_baseline_alignment()
                    && item.align_self.keyword == baseline_kind
            };
            let row_baseline_item_count = row_items.iter().filter(participates_in_group).count();
            if row_baseline_item_count <= 1 {
                continue;
            }

            // Compute the selected baseline for every item in this group. First-baseline
            // groups measure from the start margin edge; last-baseline groups measure back
            // from the end margin edge.
            for item in row_items.iter_mut() {
                if !item.participates_in_baseline_alignment()
                    || item.align_self.keyword != baseline_kind
                {
                    continue;
                }

                let measured_size_and_baselines = tree.perform_child_layout(
                    item.node,
                    Size::NONE,
                    inner_node_size,
                    Size::MIN_CONTENT,
                    SizingMode::InherentSize,
                    Line::FALSE,
                );

                let height = measured_size_and_baselines.size.height;

                // Scroll containers' baselines are determined from their content as if scrolled
                // to the initial position, but are additionally clamped to their border box.
                // See https://github.com/w3c/csswg-drafts/issues/7660
                let clamp_scroll_baseline = |baseline: Option<f32>| {
                    if item.overflow.y.is_scroll_container() {
                        baseline.unwrap_or(height).min(height).max(0.0)
                    } else {
                        baseline.unwrap_or(height)
                    }
                };
                let first_baseline =
                    clamp_scroll_baseline(measured_size_and_baselines.baselines.first);
                let selected_baseline = match baseline_kind {
                    AlignItemsKeyword::Baseline => first_baseline,
                    AlignItemsKeyword::LastBaseline => {
                        clamp_scroll_baseline(measured_size_and_baselines.baselines.last)
                    }
                    _ => unreachable!(),
                };

                let margin_top = item
                    .margin
                    .top
                    .resolve_or_zero(inner_node_size.width, |val, basis| tree.calc(val, basis));
                let margin_bottom = item
                    .margin
                    .bottom
                    .resolve_or_zero(inner_node_size.width, |val, basis| tree.calc(val, basis));
                item.baseline = Some(first_baseline);
                item.baseline_alignment =
                    Some(if baseline_kind == AlignItemsKeyword::LastBaseline {
                        height - selected_baseline + margin_bottom
                    } else {
                        selected_baseline + margin_top
                    });
            }

            let row_max_baseline = row_items
                .iter()
                .filter(participates_in_group)
                .map(|item| item.baseline_alignment.unwrap_or(0.0))
                .max_by(|a, b| a.total_cmp(b))
                .unwrap();

            // The selected side shim is represented by the item's baseline kind when Grid
            // contributions and final placement apply `baseline_shim`.
            for item in row_items.iter_mut() {
                if item.participates_in_baseline_alignment()
                    && item.align_self.keyword == baseline_kind
                {
                    item.baseline_shim = row_max_baseline - item.baseline_alignment.unwrap_or(0.0);
                    item.known_dimensions_cache = None;
                }
            }
        }
    }
}

/// 11.5 Resolve Intrinsic Track Sizes
#[allow(clippy::too_many_arguments)]
fn resolve_intrinsic_track_sizes<Tree: LayoutPartialTree>(
    tree: &mut Tree,
    axis: AbstractAxis,
    axis_tracks: &mut [GridTrack],
    other_axis_tracks: &[GridTrack],
    items: &mut [GridItem],
    axis_available_grid_space: AvailableSpace,
    inner_node_size: Size<Option<f32>>,
    get_track_size_estimate: impl Fn(&GridTrack, Option<f32>, &Tree) -> Option<f32>,
    mut trace: Option<&mut GridTrackSizingTrace>,
) {
    // Step 1. Shim baseline-aligned items so their intrinsic size contributions reflect their baseline alignment.

    // Already done at this point. See resolve_item_baselines function.

    // Step 2.

    // The track sizing algorithm requires us to iterate through the items in ascending order of the number of
    // tracks they span (first items that span 1 track, then items that span 2 tracks, etc).
    // To avoid having to do multiple iterations of the items, we pre-sort them into this order.
    //
    // Items that cross a flexible track are all processed together in a single batch (regardless of their span), so
    // they only need to be moved to the end of the list. And the order in which items within a batch are processed
    // does not affect the result, so the remaining items only need to be sorted if any of them span more than one track.
    let mut partitioned_items: FrontBackVecBuilder<&mut GridItem> =
        FrontBackVecBuilder::with_capacity(items.len());
    let mut needs_sort = false;
    for item in items.iter_mut() {
        if item.crosses_flexible_track(axis) {
            partitioned_items.push_back(item);
        } else {
            needs_sort |= item.span(axis) > 1;
            partitioned_items.push_front(item);
        }
    }
    let (mut items, non_flex_item_count) = partitioned_items.into_vec();
    if needs_sort {
        items[..non_flex_item_count].sort_by_key(|item| item.span(axis));
    }
    let items = items.as_mut_slice();

    // Step 2, Step 3 and Step 4
    // 2 & 3. Iterate over items that don't cross a flex track. Items should have already been sorted in ascending order
    // of the number of tracks they span. Step 2 is the 1 track case and has an optimised implementation
    // 4. Next, repeat the previous step instead considering (together, rather than grouped by span size) all items
    // that do span a track with a flexible sizing function while

    // Compute item's intrinsic (content-based) sizes
    // Note: For items with a specified minimum size of auto (the initial value), the minimum contribution is usually equivalent
    // to the min-content contribution—but can differ in some cases, see §6.6 Automatic Minimum Size of Grid Items.
    // Also, minimum contribution <= min-content contribution <= max-content contribution.

    let axis_inner_node_size = inner_node_size.get(axis);
    let mut item_sizer = IntrinsicSizeMeasurer {
        tree,
        other_axis_tracks,
        axis,
        inner_node_size,
        get_track_size_estimate,
        trace: trace.take(),
    };

    let mut batched_item_iterator = ItemBatcher::new(axis);
    while let Some((batch, is_flex)) = batched_item_iterator.next(items) {
        // 2. Size tracks to fit non-spanning items: For each track with an intrinsic track sizing function and not a flexible sizing function,
        // consider the items in it with a span of 1:
        let batch_span = batch[0].placement(axis).span();
        if !is_flex && batch_span == 1 {
            for item in batch.iter_mut() {
                let track_index = item.placement_indexes(axis).start + 1;
                let track = &axis_tracks[track_index as usize];

                // Handle base sizes
                let new_base_size = match track.min_track_sizing_function.0.tag() {
                    CompactLength::MIN_CONTENT_TAG => f32_max(
                        track.base_size,
                        item_sizer.min_content_contribution(item, axis_tracks),
                    ),
                    CompactLength::MAX_CONTENT_TAG => f32_max(
                        track.base_size,
                        item_sizer.max_content_contribution(item, axis_tracks),
                    ),
                    // If the container size is indefinite and has not yet been resolved then percentage sized
                    // tracks are treated as auto
                    _ if track
                        .min_track_sizing_function
                        .behaves_as_auto(axis_inner_node_size) =>
                    {
                        let space = match axis_available_grid_space {
                            // QUIRK: The spec says that:
                            //
                            //   If the grid container is being sized under a min- or max-content constraint, use the items’ limited
                            //   min-content contributions in place of their minimum contributions here.
                            //
                            // However, in practice browsers only seem to apply this rule if the item is not a scroll container
                            // (note that overflow:hidden counts as a scroll container), giving the automatic minimum size of scroll
                            // containers (zero) precedence over the min-content contributions.
                            AvailableSpace::MinContent | AvailableSpace::MaxContent
                                if !item.overflow.get(axis).is_scroll_container() =>
                            {
                                let axis_minimum_size =
                                    item_sizer.minimum_contribution(item, axis_tracks);
                                let axis_min_content_size =
                                    item_sizer.min_content_contribution(item, axis_tracks);
                                let limit = track
                                    .max_track_sizing_function
                                    .definite_limit(axis_inner_node_size, |val, basis| {
                                        item_sizer.calc(val, basis)
                                    });
                                axis_min_content_size
                                    .maybe_min(limit)
                                    .max(axis_minimum_size)
                            }
                            _ => item_sizer.minimum_contribution(item, axis_tracks),
                        };
                        f32_max(track.base_size, space)
                    }
                    // Do nothing as it's not an intrinsic track sizing function
                    _ => track.base_size,
                };
                axis_tracks[track_index as usize].base_size = new_base_size;

                // Handle growth limits
                //
                // Computing an item's contributions calls into the child, so they are only computed if they are used.
                // The min-content contribution is computed for every item in an intrinsic track (even where only the
                // max-content contribution determines the growth limit), as the check for whether track sizing needs
                // to be re-run compares each such item's min-content contribution against the one cached here.
                let track = &axis_tracks[track_index as usize];
                let max_track_sizing_function = track.max_track_sizing_function;
                let fit_content_limit = track.fit_content_limit();
                let min_content_contribution = if track.has_intrinsic_sizing_function() {
                    Some(item_sizer.min_content_contribution(item, axis_tracks))
                } else {
                    None
                };
                let planned_increase = if max_track_sizing_function.is_fit_content() {
                    // Always increase the growth limit to at least the size of the *fit-content limited*
                    // max-content contribution
                    let max_content_contribution = f32_min(
                        item_sizer.max_content_contribution(item, axis_tracks),
                        fit_content_limit,
                    );

                    // 행의 최소 높이를 직접 지정하면 자동 최소 높이가 대체됩니다.
                    // 이때 내용 높이를 다시 하한으로 쓰면 자동 높이에서 상한이 사라집니다.
                    match min_content_contribution {
                        Some(min_content_contribution)
                            if !item.overflow.get(axis).is_scroll_container()
                                && (axis != AbstractAxis::Block
                                    || item.min_size.height.is_auto()) =>
                        {
                            Some(f32_max(min_content_contribution, max_content_contribution))
                        }
                        _ => Some(max_content_contribution),
                    }
                } else if max_track_sizing_function.is_max_content_alike()
                    || max_track_sizing_function.uses_percentage() && axis_inner_node_size.is_none()
                {
                    // If the container size is indefinite and has not yet been resolved then percentage sized
                    // tracks should be treated as auto (this matches Chrome's behaviour and seems sensible)
                    Some(item_sizer.max_content_contribution(item, axis_tracks))
                } else if max_track_sizing_function.is_intrinsic() {
                    min_content_contribution
                } else {
                    None
                };
                if let Some(planned_increase) = planned_increase {
                    let track = &mut axis_tracks[track_index as usize];
                    track.growth_limit_planned_increase =
                        f32_max(track.growth_limit_planned_increase, planned_increase);
                }
            }

            for track in axis_tracks.iter_mut() {
                if track.growth_limit_planned_increase > 0.0 {
                    track.growth_limit = if track.growth_limit == f32::INFINITY {
                        track.growth_limit_planned_increase
                    } else {
                        f32_max(track.growth_limit, track.growth_limit_planned_increase)
                    };
                }
                track.infinitely_growable = false;
                track.growth_limit_planned_increase = 0.0;
                if track.growth_limit < track.base_size {
                    track.growth_limit = track.base_size;
                }
            }

            if let Some(trace) = item_sizer.trace.as_deref_mut() {
                trace.record_stage(
                    GridTrackSizingStageKind::IntrinsicItemBatch {
                        span: batch_span,
                        crosses_flexible_track: is_flex,
                    },
                    axis_tracks,
                );
            }

            continue;
        }

        // 1. For intrinsic minimums:
        // First increase the base size of tracks with an intrinsic min track sizing function
        for item in batch.iter_mut() {
            // 기준 크기를 모르는 동안 minmax(%, fr)의 하한도 auto처럼 내용 최소 크기를 받습니다.
            if !item.crosses_intrinsic_track(axis)
                && !(is_flex
                    && axis_inner_node_size.is_none()
                    && item.spans_track_matching(axis, axis_tracks, |track| {
                        track.min_track_sizing_function.uses_percentage()
                    }))
            {
                continue;
            }
            // ...by distributing extra space as needed to accommodate these items’ minimum contributions.
            //
            // QUIRK: The spec says that:
            //
            //   If the grid container is being sized under a min- or max-content constraint, use the items’ limited min-content contributions
            //   in place of their minimum contributions here.
            //
            // However, in practice browsers only seem to apply this rule if the item is not a scroll container (note that overflow:hidden counts as
            // a scroll container), giving the automatic minimum size of scroll containers (zero) precedence over the min-content contributions.
            let mut limited_fit_rows = false;
            let space = match axis_available_grid_space {
                AvailableSpace::MinContent | AvailableSpace::MaxContent
                    if !item.overflow.get(axis).is_scroll_container() =>
                {
                    let axis_minimum_size = item_sizer.minimum_contribution(item, axis_tracks);
                    let axis_min_content_size =
                        item_sizer.min_content_contribution(item, axis_tracks);
                    let limit = item.spanned_track_limit(
                        axis,
                        axis_tracks,
                        axis_inner_node_size,
                        &|val, basis| item_sizer.calc(val, basis),
                    );
                    // 명시한 최소 높이보다 큰 내용 기여를 분배할 때는 합산 상한과
                    // 각 행의 상한을 함께 지킵니다. 자동 최소 크기는 상한보다 클 수 있습니다.
                    limited_fit_rows = axis == AbstractAxis::Block
                        && !item.min_size.height.is_auto()
                        && limit.is_some()
                        && axis_minimum_size < axis_min_content_size
                        && item.spans_track_matching(axis, axis_tracks, |track| {
                            track.max_track_sizing_function.is_fit_content()
                        });
                    let limited_min_content = axis_min_content_size
                        .maybe_min(limit)
                        .max(axis_minimum_size);

                    // For items crossing flexible tracks, browsers hand the content-derived contribution to
                    // the flexible tracks only in proportion to the crossed flex factor sum, clamped at one
                    // (CSS Grid 2, 12.5: "if the sum is less than one, distribute that proportion of
                    // space"). The proportion applies to the space left after covering the spanned
                    // inflexible tracks, and the item's minimum contribution acts as a floor on the result:
                    // a definite size still spreads over `0fr` tracks in full. This is what lets a `0fr`
                    // track holding a `min-height: 0` item collapse to zero, which the
                    // `grid-template-rows: 0fr` to `1fr` collapse animation pattern relies on.
                    if is_flex
                        && axis == AbstractAxis::Block
                        && item.span(axis) > 1
                        && axis_tracks[item.track_range_excluding_lines(axis)]
                            .iter()
                            .filter(|track| track.is_flexible())
                            .nth(1)
                            .is_some()
                    {
                        // 행에 걸친 문단의 높이는 유연한 행의 비율을 정할 때 한 번 반영합니다.
                        axis_minimum_size
                    } else if is_flex {
                        let spanned_tracks = &axis_tracks[item.track_range_excluding_lines(axis)];
                        let inflexible_sizes: f32 = spanned_tracks
                            .iter()
                            .filter(|track| !track.is_flexible())
                            .map(|track| track.base_size)
                            .sum();
                        let scale = f32_min(crossed_flex_factor_sum(spanned_tracks), 1.0);
                        let excess = f32_max(limited_min_content - inflexible_sizes, 0.0);
                        f32_max(axis_minimum_size, inflexible_sizes + excess * scale)
                    } else {
                        limited_min_content
                    }
                }
                _ => item_sizer.minimum_contribution(item, axis_tracks),
            };
            let tracks = &mut axis_tracks[item.track_range_excluding_lines(axis)];
            if space > 0.0 {
                let has_intrinsic_min_track_sizing_function = |track: &GridTrack| {
                    track
                        .min_track_sizing_function
                        .definite_value(axis_inner_node_size, |val, basis| {
                            item_sizer.calc(val, basis)
                        })
                        .is_none()
                };
                if limited_fit_rows || item.overflow.get(axis).is_scroll_container() {
                    distribute_item_space_to_base_size(
                        is_flex,
                        space,
                        tracks,
                        has_intrinsic_min_track_sizing_function,
                        GridTrack::fit_content_limited_growth_limit,
                        if limited_fit_rows {
                            IntrinsicContributionType::Maximum
                        } else {
                            IntrinsicContributionType::Minimum
                        },
                    );
                } else {
                    distribute_item_space_to_base_size(
                        is_flex,
                        space,
                        tracks,
                        has_intrinsic_min_track_sizing_function,
                        |track| track.growth_limit,
                        IntrinsicContributionType::Minimum,
                    );
                }
            }
        }
        flush_planned_base_size_increases(axis_tracks);

        // 2. For content-based minimums:
        // Next continue to increase the base size of tracks with a min track sizing function of min-content or max-content
        // by distributing extra space as needed to account for these items' min-content contributions.
        let has_min_or_max_content_min_track_sizing_function =
            move |track: &GridTrack| track.min_track_sizing_function.is_min_or_max_content();
        for item in batch.iter_mut() {
            if !item.spans_track_matching(
                axis,
                axis_tracks,
                has_min_or_max_content_min_track_sizing_function,
            ) {
                continue;
            }
            let space = item_sizer.min_content_contribution(item, axis_tracks);
            let tracks = &mut axis_tracks[item.track_range_excluding_lines(axis)];
            if space > 0.0 {
                if item.overflow.get(axis).is_scroll_container() {
                    let fit_content_limit =
                        move |track: &GridTrack| track.fit_content_limited_growth_limit();
                    distribute_item_space_to_base_size(
                        is_flex,
                        space,
                        tracks,
                        has_min_or_max_content_min_track_sizing_function,
                        fit_content_limit,
                        IntrinsicContributionType::Minimum,
                    );
                } else {
                    distribute_item_space_to_base_size(
                        is_flex,
                        space,
                        tracks,
                        has_min_or_max_content_min_track_sizing_function,
                        |track| track.growth_limit,
                        IntrinsicContributionType::Minimum,
                    );
                }
            }
        }
        flush_planned_base_size_increases(axis_tracks);

        // 3. For max-content minimums:

        // If the grid container is being sized under a max-content constraint, continue to increase the base size of tracks with
        // a min track sizing function of auto or max-content by distributing extra space as needed to account for these items'
        // limited max-content contributions.

        // Define fit_content_limited_growth_limit function. This is passed to the distribute_space_up_to_limits
        // helper function, and is used to compute the limit to distribute up to for each track.
        // Wrapping the method on GridTrack is necessary in order to resolve percentage fit-content arguments.
        if axis_available_grid_space == AvailableSpace::MaxContent {
            /// Whether a track:
            ///   - has an Auto MIN track sizing function
            ///   - Does not have a MinContent MAX track sizing function
            ///
            /// The latter condition was added in order to match Chrome. But I believe it is due to the provision
            /// under minmax here https://www.w3.org/TR/css-grid-1/#track-sizes which states that:
            ///
            ///    "If the max is less than the min, then the max will be floored by the min (essentially yielding minmax(min, min))"
            #[inline(always)]
            fn has_auto_min_track_sizing_function(track: &GridTrack) -> bool {
                track.min_track_sizing_function.is_auto()
                    && !track.max_track_sizing_function.is_min_content()
            }

            /// Whether a track has a MaxContent min track sizing function
            #[inline(always)]
            fn has_max_content_min_track_sizing_function(track: &GridTrack) -> bool {
                track.min_track_sizing_function.is_max_content()
            }

            for item in batch.iter_mut() {
                if !item.spans_track_matching(axis, axis_tracks, |track| {
                    has_auto_min_track_sizing_function(track)
                        || has_max_content_min_track_sizing_function(track)
                }) {
                    continue;
                }
                // 여러 fr 트랙에 걸친 문단의 최대 크기는 expand_flexible_tracks에서
                // 한 번만 분배합니다. 최소 크기에도 더하면 트랙 사이의 차이까지 확대됩니다.
                if is_flex && item.span(axis) > 1 {
                    let tracks = &axis_tracks[item.track_range_excluding_lines(axis)];
                    let mut flexible = tracks
                        .iter()
                        .filter(|track| track.is_flexible() && track.flex_factor() > 0.0);
                    if flexible.nth(1).is_some()
                        && !tracks.iter().any(has_max_content_min_track_sizing_function)
                    {
                        continue;
                    }
                }
                let axis_max_content_size = item_sizer.max_content_contribution(item, axis_tracks);
                let limit = item.spanned_track_limit(
                    axis,
                    axis_tracks,
                    axis_inner_node_size,
                    &|val, basis| item_sizer.calc(val, basis),
                );
                let mut space = axis_max_content_size.maybe_min(limit);

                // As for the intrinsic minimums above: scale the space beyond the spanned inflexible
                // tracks by the crossed flex factor sum, clamped at one. Anchoring at the inflexible
                // track sizes rather than the current base sizes keeps this pass from compounding with
                // the scaling already applied to the min-content contribution.
                if is_flex {
                    let spanned_tracks = &axis_tracks[item.track_range_excluding_lines(axis)];
                    let inflexible_sizes: f32 = spanned_tracks
                        .iter()
                        .filter(|track| !track.is_flexible())
                        .map(|track| track.base_size)
                        .sum();
                    let scale = f32_min(crossed_flex_factor_sum(spanned_tracks), 1.0);
                    space = inflexible_sizes + f32_max(space - inflexible_sizes, 0.0) * scale;
                }
                let tracks = &mut axis_tracks[item.track_range_excluding_lines(axis)];
                if space > 0.0 {
                    // If any of the tracks spanned by the item have a MaxContent min track sizing function then
                    // distribute space only to those tracks. Otherwise distribute space to tracks with an Auto min
                    // track sizing function.
                    //
                    // Note: this prioritisation of MaxContent over Auto is not mentioned in the spec (which suggests that
                    // we ought to distribute space evenly between MaxContent and Auto tracks). But it is implemented like
                    // this in both Chrome and Firefox (and it does have a certain logic to it), so we implement it too for
                    // compatibility.
                    //
                    // See: https://www.w3.org/TR/css-grid-1/#track-size-max-content-min
                    if tracks.iter().any(has_max_content_min_track_sizing_function) {
                        distribute_item_space_to_base_size(
                            is_flex,
                            space,
                            tracks,
                            has_max_content_min_track_sizing_function,
                            |_| f32::INFINITY,
                            IntrinsicContributionType::Maximum,
                        );
                    } else {
                        let fit_content_limited_growth_limit =
                            move |track: &GridTrack| track.fit_content_limited_growth_limit();
                        distribute_item_space_to_base_size(
                            is_flex,
                            space,
                            tracks,
                            has_auto_min_track_sizing_function,
                            fit_content_limited_growth_limit,
                            IntrinsicContributionType::Maximum,
                        );
                    }
                }
            }
            flush_planned_base_size_increases(axis_tracks);
        }

        // In all cases, continue to increase the base size of tracks with a min track sizing function of max-content by distributing
        // extra space as needed to account for these items' max-content contributions.
        let has_max_content_min_track_sizing_function =
            move |track: &GridTrack| track.min_track_sizing_function.is_max_content();
        for item in batch.iter_mut() {
            if !item.spans_track_matching(
                axis,
                axis_tracks,
                has_max_content_min_track_sizing_function,
            ) {
                continue;
            }
            let axis_max_content_size = item_sizer.max_content_contribution(item, axis_tracks);
            let space = axis_max_content_size;
            let tracks = &mut axis_tracks[item.track_range_excluding_lines(axis)];
            if space > 0.0 {
                distribute_item_space_to_base_size(
                    is_flex,
                    space,
                    tracks,
                    has_max_content_min_track_sizing_function,
                    |track| track.growth_limit,
                    IntrinsicContributionType::Maximum,
                );
            }
        }
        flush_planned_base_size_increases(axis_tracks);

        // 4. If at this point any track’s growth limit is now less than its base size, increase its growth limit to match its base size.
        for track in axis_tracks.iter_mut() {
            if track.growth_limit < track.base_size {
                track.growth_limit = track.base_size;
            }
        }

        // If a track is a flexible track, then it has flexible max track sizing function
        // It cannot also have an intrinsic max track sizing function, so these steps do not apply.
        if !is_flex {
            // 5. For intrinsic maximums: Next increase the growth limit of tracks with an intrinsic max track sizing function by
            // distributing extra space as needed to account for these items' min-content contributions.
            let has_intrinsic_max_track_sizing_function = move |track: &GridTrack| {
                !track
                    .max_track_sizing_function
                    .has_definite_value(axis_inner_node_size)
            };
            for item in batch.iter_mut() {
                if !item.spans_track_matching(
                    axis,
                    axis_tracks,
                    has_intrinsic_max_track_sizing_function,
                ) {
                    continue;
                }
                let axis_min_content_size = item_sizer.min_content_contribution(item, axis_tracks);
                let space = axis_min_content_size;
                let tracks = &mut axis_tracks[item.track_range_excluding_lines(axis)];
                distribute_item_space_to_growth_limit(
                    space,
                    tracks,
                    has_intrinsic_max_track_sizing_function,
                );
            }
            // Mark any tracks whose growth limit changed from infinite to finite in this step as infinitely growable for the next step.
            flush_planned_growth_limit_increases(axis_tracks, true);

            // 6. For max-content maximums: Lastly continue to increase the growth limit of tracks with a max track sizing function of max-content
            // by distributing extra space as needed to account for these items' max-content contributions. However, limit the growth of any
            // fit-content() tracks by their fit-content() argument.
            let has_max_content_max_track_sizing_function = |track: &GridTrack| {
                track.max_track_sizing_function.is_max_content_alike()
                    || (track.max_track_sizing_function.uses_percentage()
                        && axis_inner_node_size.is_none())
            };
            for item in batch.iter_mut() {
                if !item.spans_track_matching(
                    axis,
                    axis_tracks,
                    has_max_content_max_track_sizing_function,
                ) {
                    continue;
                }
                let axis_max_content_size = item_sizer.max_content_contribution(item, axis_tracks);
                let space = axis_max_content_size;
                let tracks = &mut axis_tracks[item.track_range_excluding_lines(axis)];
                distribute_item_space_to_growth_limit(
                    space,
                    tracks,
                    has_max_content_max_track_sizing_function,
                );
            }
            // Mark any tracks whose growth limit changed from infinite to finite in this step as infinitely growable for the next step.
            flush_planned_growth_limit_increases(axis_tracks, false);
        }

        if let Some(trace) = item_sizer.trace.as_deref_mut() {
            trace.record_stage(
                GridTrackSizingStageKind::IntrinsicItemBatch {
                    span: batch_span,
                    crosses_flexible_track: is_flex,
                },
                axis_tracks,
            );
        }
    }

    // Step 5. If any track still has an infinite growth limit (because, for example, it had no items placed
    // in it or it is a flexible track), set its growth limit to its base size.
    // NOTE: this step is super-important to ensure that the "Maximise Tracks" step doesn't affect flexible tracks
    axis_tracks
        .iter_mut()
        .filter(|track| track.growth_limit == f32::INFINITY)
        .for_each(|track| track.growth_limit = track.base_size);
}

/// The sum of the flex factors of the flexible tracks in an item's spanned track range
#[inline(always)]
fn crossed_flex_factor_sum(tracks: &[GridTrack]) -> f32 {
    tracks
        .iter()
        .filter(|track| track.is_flexible())
        .map(|track| track.flex_factor())
        .sum()
}

/// 11.5.1. Distributing Extra Space Across Spanned Tracks
/// https://www.w3.org/TR/css-grid-1/#extra-space
#[inline(always)]
fn distribute_item_space_to_base_size(
    is_flex: bool,
    space: f32,
    tracks: &mut [GridTrack],
    track_is_affected: impl Fn(&GridTrack) -> bool,
    track_limit: impl Fn(&GridTrack) -> f32,
    intrinsic_contribution_type: IntrinsicContributionType,
) {
    if is_flex {
        let filter = |track: &GridTrack| track.is_flexible() && track_is_affected(track);

        // If the sum of the flex factors of the affected tracks is greater than zero, distribute
        // space according to the ratios of the tracks' flex factors. Otherwise distribute space equally.
        //
        // Note: the spec says to compute the sum over all flexible tracks spanned by the item, and to
        // blend flex-factor-proportional and equal distribution when the sum is below one. But Chrome
        // computes the sum over only the affected tracks and uses pure flex-factor ratios whenever
        // that sum is non-zero, so we do the same for compatibility.
        let flex_factor_sum: f32 = tracks
            .iter()
            .filter(|track| filter(track))
            .map(|track| track.flex_factor())
            .sum();
        if flex_factor_sum > 0.0 {
            distribute_item_space_to_base_size_inner(
                space,
                tracks,
                filter,
                |track| track.flex_factor(),
                track_limit,
                intrinsic_contribution_type,
            )
        } else {
            distribute_item_space_to_base_size_inner(
                space,
                tracks,
                filter,
                |_| 1.0,
                track_limit,
                intrinsic_contribution_type,
            )
        }
    } else {
        distribute_item_space_to_base_size_inner(
            space,
            tracks,
            track_is_affected,
            |_| 1.0,
            track_limit,
            intrinsic_contribution_type,
        )
    }

    /// Inner function that doesn't account for differences due to distributing to flex items
    /// This difference is handled by the closure passed in above
    fn distribute_item_space_to_base_size_inner(
        space: f32,
        tracks: &mut [GridTrack],
        track_is_affected: impl Fn(&GridTrack) -> bool,
        track_distribution_proportion: impl Fn(&GridTrack) -> f32,
        track_limit: impl Fn(&GridTrack) -> f32,
        intrinsic_contribution_type: IntrinsicContributionType,
    ) {
        // Skip this distribution if there is either
        //   - no space to distribute
        //   - no affected tracks to distribute space to
        if space == 0.0 || !tracks.iter().any(&track_is_affected) {
            return;
        }

        // Define get_base_size function. This is passed to the distribute_space_up_to_limits helper function
        // to indicate that it is the base size that is being distributed to.
        let get_base_size = |track: &GridTrack| track.base_size;

        // 1. Find the space to distribute
        let track_sizes: f32 = GridTrack::total_base_size(tracks);
        let extra_space: f32 = f32_max(0.0, space - track_sizes);

        // 2. Distribute space up to limits:
        // Note: there are two exit conditions to this loop:
        //   - We run out of space to distribute (extra_space falls below THRESHOLD)
        //   - We run out of growable tracks to distribute to

        /// Define a small constant to avoid infinite loops due to rounding errors. Rather than stopping distributing
        /// extra space when it gets to exactly zero, we will stop when it falls below this amount
        const THRESHOLD: f32 = 0.000001;

        let extra_space = distribute_space_up_to_limits(
            extra_space,
            tracks,
            &track_is_affected,
            &track_distribution_proportion,
            get_base_size,
            &track_limit,
        );

        // 3. Distribute remaining span beyond limits (if any)
        if extra_space > THRESHOLD {
            // When accommodating minimum contributions or accommodating min-content contributions:
            //   - any affected track that happens to also have an intrinsic max track sizing function;
            // When accommodating max-content contributions:
            //   - any affected track that happens to also have a max-content max track sizing function
            let mut filter = match intrinsic_contribution_type {
                IntrinsicContributionType::Minimum => {
                    (|track: &GridTrack| track.max_track_sizing_function.is_intrinsic())
                        as fn(&GridTrack) -> bool
                }
                IntrinsicContributionType::Maximum => {
                    (|track: &GridTrack| track.max_track_sizing_function.is_max_or_fit_content())
                        as fn(&GridTrack) -> bool
                }
            };

            // If there are no such tracks (matching filter above), then use all affected tracks.
            let number_of_tracks = tracks
                .iter()
                .filter(|track| track_is_affected(track))
                .filter(|track| filter(track))
                .count();
            if number_of_tracks == 0 {
                filter = (|_| true) as fn(&GridTrack) -> bool;
            }

            // fit-content()는 max-content 증가를 제한하지만, 최소 기여가 요구하는
            // 기본 크기 증가는 제한하지 않는다. 트랙의 고유 최소 크기가 이미
            // fit-content 한도를 넘을 수 있고, 겹치는 span은 그 크기를 더 키울 수 있다.
            let beyond_limit = move |track: &GridTrack| match intrinsic_contribution_type {
                IntrinsicContributionType::Minimum => f32::INFINITY,
                IntrinsicContributionType::Maximum => track.fit_content_limit(),
            };
            distribute_space_up_to_limits(
                extra_space,
                tracks,
                |track| track_is_affected(track) && filter(track),
                &track_distribution_proportion,
                get_base_size,
                beyond_limit,
            );
        }

        // 4. For each affected track, if the track’s item-incurred increase is larger than the track’s planned increase
        // set the track’s planned increase to that value.
        for track in tracks.iter_mut() {
            if track.item_incurred_increase > track.base_size_planned_increase {
                track.base_size_planned_increase = track.item_incurred_increase;
            }

            // Reset the item_incurresed increase ready for the next space distribution
            track.item_incurred_increase = 0.0;
        }
    }
}

/// 11.5.1. Distributing Extra Space Across Spanned Tracks
/// This is simplified (and faster) version of the algorithm for growth limits
/// https://www.w3.org/TR/css-grid-1/#extra-space
fn distribute_item_space_to_growth_limit(
    space: f32,
    tracks: &mut [GridTrack],
    track_is_affected: impl Fn(&GridTrack) -> bool,
) {
    // Skip only when there are no affected tracks. Even with zero extra space, recording the affected tracks
    // commits this span group's zero growth-limit increase before the next group is processed.
    if !tracks.iter().any(&track_is_affected) {
        return;
    }

    // 1. Find the space to distribute
    let track_sizes: f32 = tracks
        .iter()
        .map(|track| {
            if track.growth_limit == f32::INFINITY {
                track.base_size
            } else {
                track.growth_limit
            }
        })
        .sum();
    let extra_space: f32 = f32_max(0.0, space - track_sizes);

    // 2. Distribute space up to limits:
    // For growth limits the limit is the growth limit itself unless the track is marked infinitely growable (or its
    // growth limit is still infinite), in which case it is the track's fit-content() argument if it has one, or
    // infinity if it does not. As the affected size of a track that isn't growable is its growth limit, those
    // tracks won't receive any space in this step.
    let growth_limit_or_base_size = |track: &GridTrack| {
        if track.growth_limit == f32::INFINITY {
            track.base_size
        } else {
            track.growth_limit
        }
    };
    let extra_space = distribute_space_up_to_limits(
        extra_space,
        tracks,
        |track| {
            track_is_affected(track)
                && (track.infinitely_growable || track.growth_limit == f32::INFINITY)
        },
        |_| 1.0,
        growth_limit_or_base_size,
        move |track| track.fit_content_limit(),
    );

    // 3. Distribute space beyond limits
    // If space remains after all tracks are frozen, unfreeze and continue to distribute space to the item-incurred increase
    // ...when handling any intrinsic growth limit: all affected tracks.
    if extra_space > 0.0 {
        distribute_space_up_to_limits(
            extra_space,
            tracks,
            &track_is_affected,
            |_| 1.0,
            growth_limit_or_base_size,
            move |track| track.fit_content_limit(),
        );
    }

    // 4. For each affected track, if the track’s item-incurred increase is larger than the track’s planned increase
    // set the track’s planned increase to that value.
    for track in tracks.iter_mut() {
        if track_is_affected(track) {
            track.growth_limit_was_affected = true;
            if track.item_incurred_increase > track.growth_limit_planned_increase {
                track.growth_limit_planned_increase = track.item_incurred_increase;
            }
        }

        // Reset the item_incurresed increase ready for the next space distribution
        track.item_incurred_increase = 0.0;
    }
}

/// 11.6 Maximise Tracks
/// Distributes free space (if any) to tracks with FINITE growth limits, up to their limits.
#[inline(always)]
fn maximise_tracks(axis_tracks: &mut [GridTrack], axis_available_grid_space: AvailableSpace) {
    let used_space: f32 = GridTrack::total_base_size(axis_tracks);
    let free_space = axis_available_grid_space.compute_free_space(used_space);
    if free_space == f32::INFINITY {
        axis_tracks
            .iter_mut()
            .for_each(|track| track.base_size = track.growth_limit);
    } else if free_space > 0.0 {
        distribute_space_up_to_limits(
            free_space,
            axis_tracks,
            |_| true,
            |_| 1.0,
            |track| track.base_size,
            move |track: &GridTrack| track.fit_content_limited_growth_limit(),
        );
        for track in axis_tracks.iter_mut() {
            track.base_size += track.item_incurred_increase;
            track.item_incurred_increase = 0.0;
        }
    }
}

/// 11.7. Expand Flexible Tracks
/// This step sizes flexible tracks using the largest value it can assign to an fr without exceeding the available space.
#[allow(clippy::too_many_arguments)]
#[inline(always)]
fn expand_flexible_tracks<Tree: LayoutPartialTree>(
    tree: &mut Tree,
    axis: AbstractAxis,
    axis_tracks: &mut [GridTrack],
    other_axis_tracks: &[GridTrack],
    items: &mut [GridItem],
    axis_min_size: Option<f32>,
    axis_max_size: Option<f32>,
    axis_available_space_for_expansion: AvailableSpace,
    inner_node_size: Size<Option<f32>>,
    get_track_size_estimate: impl Fn(&GridTrack, Option<f32>, &Tree) -> Option<f32>,
    trace: Option<&mut GridTrackSizingTrace>,
) {
    let mut item_sizer = IntrinsicSizeMeasurer {
        tree,
        other_axis_tracks,
        axis,
        inner_node_size,
        get_track_size_estimate,
        trace,
    };

    // First, find the grid’s used flex fraction:
    let flex_fraction = match axis_available_space_for_expansion {
        // If the free space is zero:
        //    The used flex fraction is zero.
        // Otherwise, if the free space is a definite length:
        //   The used flex fraction is the result of finding the size of an fr using all of the grid tracks and
        //   a space to fill of the available grid space.
        AvailableSpace::Definite(available_space) => {
            let used_space: f32 = GridTrack::total_base_size(axis_tracks);
            let free_space = available_space - used_space;
            if free_space <= 0.0 {
                0.0
            } else {
                find_size_of_fr(axis_tracks, available_space)
            }
        }
        // If ... sizing the grid container under a min-content constraint the used flex fraction is zero.
        AvailableSpace::MinContent => 0.0,
        // Otherwise, if the free space is an indefinite length:
        AvailableSpace::MaxContent => {
            // The used flex fraction is the maximum of:
            let flex_fraction = f32_max(
                // For each flexible track, if the flexible track’s flex factor is greater than one,
                // the result of dividing the track’s base size by its flex factor; otherwise, the track’s base size.
                axis_tracks
                    .iter()
                    .filter(|track| track.max_track_sizing_function.is_fr())
                    .map(|track| {
                        let flex_factor = track.flex_factor();
                        if flex_factor > 1.0 {
                            track.base_size / flex_factor
                        } else {
                            track.base_size
                        }
                    })
                    .max_by(|a, b| a.total_cmp(b))
                    .unwrap_or(0.0),
                // For each grid item that crosses a flexible track, the result of finding the size of an fr using all the grid tracks
                // that the item crosses and a space to fill of the item’s max-content contribution.
                items
                    .iter_mut()
                    // 0fr의 기본 크기는 위에서 반영합니다. 여기에 항목의 최대 내용 크기까지 더하지 않습니다.
                    .filter(|item| {
                        item.crosses_flexible_track(axis)
                            && item.spans_track_matching(axis, axis_tracks, |track| {
                                track.flex_factor() > 0.0
                            })
                    })
                    .map(|item| {
                        let max_content_contribution =
                            item_sizer.max_content_contribution(item, axis_tracks);
                        let tracks = &axis_tracks[item.track_range_excluding_lines(axis)];
                        find_size_of_fr(tracks, max_content_contribution)
                    })
                    .max_by(|a, b| a.total_cmp(b))
                    .unwrap_or(0.0),
            );

            // If using this flex fraction would cause the grid to be smaller than the grid container’s min-width/height (or larger than the
            // grid container’s max-width/height), then redo this step, treating the free space as definite and the available grid space as equal
            // to the grid container’s inner size when it’s sized to its min-width/height (max-width/height).
            // (Note: min_size takes precedence over max_size)
            let hypothetical_grid_size: f32 = axis_tracks
                .iter()
                .map(|track| {
                    if track.max_track_sizing_function.is_fr() {
                        let track_flex_factor = track.max_track_sizing_function.0.value();
                        f32_max(track.base_size, track_flex_factor * flex_fraction)
                    } else {
                        track.base_size
                    }
                })
                .sum();
            let axis_min_size = axis_min_size.unwrap_or(0.0);
            let axis_max_size = axis_max_size.unwrap_or(f32::INFINITY);
            if hypothetical_grid_size < axis_min_size {
                find_size_of_fr(axis_tracks, axis_min_size)
            } else if hypothetical_grid_size > axis_max_size {
                find_size_of_fr(axis_tracks, axis_max_size)
            } else {
                flex_fraction
            }
        }
    };

    // For each flexible track, if the product of the used flex fraction and the track’s flex factor is greater
    // than the track’s base size, set its base size to that product.
    for track in axis_tracks
        .iter_mut()
        .filter(|track| track.max_track_sizing_function.is_fr())
    {
        let track_flex_factor = track.max_track_sizing_function.0.value();
        track.base_size = f32_max(track.base_size, track_flex_factor * flex_fraction);
    }
}

/// 11.7.1. Find the Size of an fr
/// This algorithm finds the largest size that an fr unit can be without exceeding the target size.
/// It must be called with a set of grid tracks and some quantity of space to fill.
#[inline(always)]
fn find_size_of_fr(tracks: &[GridTrack], space_to_fill: f32) -> f32 {
    // Handle the trivial case where there is no space to fill
    // Do not remove as otherwise the loop below will loop infinitely
    if space_to_fill == 0.0 {
        return 0.0;
    }

    // If the product of the hypothetical fr size (computed below) and any flexible track’s flex factor
    // is less than the track’s base size, then we must restart this algorithm treating all such tracks as inflexible.
    // We therefore wrap the entire algorithm in a loop, with an hypothetical_fr_size of INFINITY such that the above
    // condition can never be true for the first iteration.
    let mut hypothetical_fr_size = f32::INFINITY;
    let mut previous_iter_hypothetical_fr_size;
    // Every restart of the algorithm treats at least one more flexible track as inflexible, so a valid
    // hypothetical fr size is always found within `tracks.len() + 1` iterations. Non-finite values (which
    // can arise from non-finite style inputs) break that invariant as comparisons against `NaN` are always
    // false, so we bound the iteration count to guarantee termination.
    let max_iterations = tracks.len() + 1;
    for _ in 0..max_iterations {
        // Let leftover space be the space to fill minus the base sizes of the non-flexible grid tracks.
        // Let flex factor sum be the sum of the flex factors of the flexible tracks. If this value is less than 1, set it to 1 instead.
        // We compute both of these in a single loop to avoid iterating over the data twice
        let mut used_space = 0.0_f64;
        let mut naive_flex_factor_sum = 0.0_f64;
        for track in tracks.iter() {
            // Tracks for which flex_factor * hypothetical_fr_size < track.base_size are treated as inflexible
            if track.max_track_sizing_function.is_fr()
                && track.max_track_sizing_function.0.value() * hypothetical_fr_size
                    >= track.base_size
            {
                naive_flex_factor_sum += f64::from(track.max_track_sizing_function.0.value());
            } else {
                used_space += f64::from(track.base_size);
            };
        }
        let leftover_space = f64::from(space_to_fill) - used_space;
        let flex_factor = naive_flex_factor_sum.max(1.0);

        // Let the hypothetical fr size be the leftover space divided by the flex factor sum.
        previous_iter_hypothetical_fr_size = hypothetical_fr_size;
        hypothetical_fr_size = (leftover_space / flex_factor) as f32;

        // If the product of the hypothetical fr size and a flexible track’s flex factor is less than the track’s base size,
        // restart this algorithm treating all such tracks as inflexible.
        // We keep track of the hypothetical_fr_size
        let hypothetical_fr_size_is_valid = tracks.iter().all(|track| {
            if track.max_track_sizing_function.is_fr() {
                let flex_factor = track.max_track_sizing_function.0.value();
                flex_factor * hypothetical_fr_size >= track.base_size
                    || flex_factor * previous_iter_hypothetical_fr_size < track.base_size
            } else {
                true
            }
        });
        if hypothetical_fr_size_is_valid {
            break;
        }
    }

    // Return the hypothetical fr size.
    hypothetical_fr_size
}

/// 11.8. Stretch auto Tracks
/// This step expands tracks that have an auto max track sizing function by dividing any remaining positive, definite free space equally amongst them.
#[inline(always)]
fn stretch_auto_tracks(
    axis_tracks: &mut [GridTrack],
    axis_min_size: Option<f32>,
    axis_available_space_for_expansion: AvailableSpace,
) {
    let num_auto_tracks = axis_tracks
        .iter()
        .filter(|track| track.max_track_sizing_function.is_auto())
        .count();
    if num_auto_tracks > 0 {
        let used_space: f32 = GridTrack::total_base_size(axis_tracks);

        // If the free space is indefinite, but the grid container has a definite min-width/height
        // use that size to calculate the free space for this step instead.
        let free_space = if axis_available_space_for_expansion.is_definite() {
            axis_available_space_for_expansion.compute_free_space(used_space)
        } else {
            match axis_min_size {
                Some(size) => size - used_space,
                None => 0.0,
            }
        };
        if free_space > 0.0 {
            let extra_space_per_auto_track = free_space / num_auto_tracks as f32;
            axis_tracks
                .iter_mut()
                .filter(|track| track.max_track_sizing_function.is_auto())
                .for_each(|track| track.base_size += extra_space_per_auto_track);
        }
    }
}

/// Helper function for distributing space to tracks evenly
/// Used by both distribute_item_space_to_base_size and maximise_tracks steps
#[inline(always)]
fn distribute_space_up_to_limits(
    space_to_distribute: f32,
    tracks: &mut [GridTrack],
    track_is_affected: impl Fn(&GridTrack) -> bool,
    track_distribution_proportion: impl Fn(&GridTrack) -> f32,
    track_affected_property: impl Fn(&GridTrack) -> f32,
    track_limit: impl Fn(&GridTrack) -> f32,
) -> f32 {
    /// Define a small constant to avoid infinite loops due to rounding errors. Rather than stopping distributing
    /// extra space when it gets to exactly zero, we will stop when it falls below this amount
    const THRESHOLD: f32 = 0.01;

    // Each iteration freezes at least one track at its limit, so the loop always completes within
    // `tracks.len() + 1` iterations. Non-finite values (which can arise from non-finite style inputs) can
    // prevent any space from being distributed, so we bound the iteration count to guarantee termination.
    let max_iterations = tracks.len() + 1;

    let mut space_to_distribute = space_to_distribute;
    for _ in 0..max_iterations {
        if space_to_distribute <= THRESHOLD {
            break;
        }
        let track_distribution_proportion_sum: f32 = tracks
            .iter()
            .filter(|track| {
                track_affected_property(track) + track.item_incurred_increase < track_limit(track)
            })
            .filter(|track| track_is_affected(track))
            .map(&track_distribution_proportion)
            .sum();

        if track_distribution_proportion_sum == 0.0 {
            break;
        }

        // Compute item-incurred increase for this iteration
        let min_increase_limit = tracks
            .iter()
            .filter(|track| {
                track_affected_property(track) + track.item_incurred_increase < track_limit(track)
            })
            .filter(|track| track_is_affected(track))
            .map(|track| {
                (track_limit(track) - track_affected_property(track) - track.item_incurred_increase)
                    / track_distribution_proportion(track)
            })
            .min_by(|a, b| a.total_cmp(b))
            .unwrap(); // We will never pass an empty track list to this function
        let iteration_item_incurred_increase = f32_min(
            min_increase_limit,
            space_to_distribute / track_distribution_proportion_sum,
        );

        for track in tracks.iter_mut().filter(|track| track_is_affected(track)) {
            let increase = iteration_item_incurred_increase * track_distribution_proportion(track);
            if increase > 0.0
                && track_affected_property(track) + track.item_incurred_increase + increase
                    <= track_limit(track) + THRESHOLD
            {
                track.item_incurred_increase += increase;
                space_to_distribute -= increase;
            }
        }
    }

    space_to_distribute
}

#[cfg(test)]
mod tests {
    use super::{
        distribute_item_space_to_base_size, find_size_of_fr, flush_planned_base_size_increases,
        GridTrack, IntrinsicContributionType,
    };
    use crate::style::{MaxTrackSizingFunction, MinTrackSizingFunction};

    fn flexible_track(factor: f32) -> GridTrack {
        GridTrack::new(
            MinTrackSizingFunction::auto(),
            MaxTrackSizingFunction::fr(factor),
        )
    }

    fn assert_flexible_sizes(factors: &[f32], space: f32, expected: &[f32]) {
        let tracks = factors
            .iter()
            .copied()
            .map(flexible_track)
            .collect::<std::vec::Vec<_>>();
        let hypothetical_fr_size = find_size_of_fr(&tracks, space);
        assert!(hypothetical_fr_size.is_finite());
        for (index, (factor, expected)) in factors.iter().zip(expected).enumerate() {
            let actual = *factor * hypothetical_fr_size;
            assert!(
                actual.is_finite() && (actual - *expected).abs() <= 0.02,
                "track {index}: factor={factor}, fr={hypothetical_fr_size}, actual={actual}, expected={expected}"
            );
        }
    }

    fn fit_content_track(limit: f32) -> GridTrack {
        let mut track = GridTrack::new(
            MinTrackSizingFunction::auto(),
            MaxTrackSizingFunction::fit_content_px(limit),
        );
        track.growth_limit = f32::INFINITY;
        track.fit_content_limit = limit;
        track
    }

    #[test]
    fn minimum_contribution_can_exceed_fit_content_limit() {
        let mut tracks = [fit_content_track(5.0)];
        distribute_item_space_to_base_size(
            false,
            18.0,
            &mut tracks,
            |_| true,
            GridTrack::fit_content_limited_growth_limit,
            IntrinsicContributionType::Minimum,
        );
        flush_planned_base_size_increases(&mut tracks);
        assert_eq!(tracks[0].base_size, 18.0);
    }

    #[test]
    fn maximum_contribution_remains_bounded_by_fit_content_limit() {
        let mut tracks = [fit_content_track(5.0)];
        distribute_item_space_to_base_size(
            false,
            18.0,
            &mut tracks,
            |_| true,
            GridTrack::fit_content_limited_growth_limit,
            IntrinsicContributionType::Maximum,
        );
        flush_planned_base_size_increases(&mut tracks);
        assert_eq!(tracks[0].base_size, 5.0);
    }

    #[test]
    fn find_size_of_fr_preserves_finite_ratios_when_f32_factor_sum_overflows() {
        let large_factor = 1e38_f32;
        let sum_two = large_factor + large_factor;
        let sum_three = sum_two + large_factor;
        let sum_four = sum_three + large_factor;
        assert!(sum_two.is_finite());
        assert!(sum_three.is_finite());
        assert!(sum_four.is_infinite());

        assert_flexible_sizes(&[large_factor, large_factor], 120.0, &[60.0, 60.0]);
        assert_flexible_sizes(
            &[large_factor, large_factor, large_factor],
            120.0,
            &[40.0, 40.0, 40.0],
        );
        assert_flexible_sizes(
            &[large_factor, large_factor, large_factor, large_factor],
            120.0,
            &[30.0, 30.0, 30.0, 30.0],
        );
    }

    #[test]
    fn find_size_of_fr_keeps_ratio_zero_and_subunit_factor_rules() {
        assert_flexible_sizes(&[1.0, 2.0], 120.0, &[40.0, 80.0]);
        assert_flexible_sizes(&[0.25, 0.25], 120.0, &[30.0, 30.0]);
        assert_flexible_sizes(&[0.0, 1.0], 120.0, &[0.0, 120.0]);
    }
}
