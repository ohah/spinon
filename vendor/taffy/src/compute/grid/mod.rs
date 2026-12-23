//! This module is a partial implementation of the CSS Grid Level 1 specification
//! <https://www.w3.org/TR/css-grid-1>
use super::common::preferred_ratio::{RatioBox, RatioHeight};
use crate::geometry::{AbsoluteAxis, AbstractAxis, InBothAbsAxis};
use crate::geometry::{Line, Point, Rect, Size};
use crate::style::{
    AlignContent, AlignItems, AvailableSpace, Contain, ContainingBlockClaims,
    GenericGridTemplateComponent, GenericRepetition, Overflow, TrackSizingFunction,
};
use crate::tree::{
    AxisStaticPosition, Baselines, Layout, LayoutInput, LayoutOutput, LayoutPartialTreeExt, NodeId,
    OofCandidate, OofCandidates, OofPositioningArea, RunMode, SizingMode,
};
use crate::util::debug::debug_log;
use crate::util::sys::{f32_max, f32_min, Box, GridTrackVec, Vec};
use crate::util::MaybeMath;
use crate::util::{MaybeResolve, ResolveOrZero};
use crate::{
    style_helpers::*, BoxGenerationMode, BoxSizing, CoreStyle, Direction, GridContainerStyle,
    GridItemStyle, LayoutGridContainer, RequestedAxis,
};
use alignment::{align_and_position_item, align_tracks};
#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
use explicit_grid::compute_explicit_grid_size_in_axis;
use explicit_grid::{
    compute_explicit_grid_size_with_percentage_basis, initialize_grid_tracks, AutoRepeatStrategy,
};
use implicit_grid::compute_grid_size_estimate;
use placement::{place_grid_items, ItemPlacement};
use track_sizing::{
    adjust_gutters_for_alignment, determine_if_item_crosses_flexible_or_intrinsic_tracks,
    resolve_item_track_indexes, track_sizing_algorithm,
};
use types::{CellOccupancyMatrix, GridAreasMap, GridTrack, NamedLineResolver};

use crate::sys::{DefaultCheapStr, String};
use crate::{CheapCloneStr, GridAreaAxis, GridPlacement};
use core::ops::Range;
use types::{GridItem, GridTrackKind, TrackCounts};

pub(crate) use types::{
    GridCoordinate, GridLine, OriginZeroLine, MAX_GRID_TRACKS, MAX_OZ_LINE, MIN_OZ_LINE,
};

pub use types::{GridLineNames, GridLineNamesIter};

mod alignment;
mod explicit_grid;
mod implicit_grid;
mod placement;
mod track_sizing;
mod types;
mod util;
/// The grid container's resolved box, size constraints, alignment styles and available space,
/// computed once from the container's style and the layout inputs before the grid is laid out
#[derive(Clone, Copy)]
struct GridContainerConstants {
    /// The container's `direction` style
    direction: Direction,
    /// The container's `contain` style
    contain: Contain,
    /// Which positioning schemes the container is a containing block for
    containing_block_claims: ContainingBlockClaims,
    /// The container's resolved padding
    padding: Rect<f32>,
    /// The container's resolved border
    border: Rect<f32>,
    /// The sum of padding and border in each axis
    padding_border_size: Size<f32>,
    /// The container's border-box min size, if definite
    min_size: Size<Option<f32>>,
    /// The container's border-box max size, if definite
    max_size: Size<Option<f32>>,
    /// 자동 반복 횟수를 정할 때 쓰는 최소 크기와 최대 크기. 기본 크기를 잴 때도 빼지 않는다.
    repeat_limits: [Size<Option<f32>>; 2],
    /// The container's border-box preferred size, if definite
    preferred_size: Size<Option<f32>>,
    /// The space reserved for scrollbars in each axis
    scrollbar_gutter: Point<f32>,
    /// Whether the container's overflow makes it a scroll container
    #[cfg(feature = "content_size")]
    is_scroll_container: bool,
    /// Padding, border and scrollbar gutter combined
    content_box_inset: Rect<f32>,
    /// The container's `align-content` style
    align_content: AlignContent,
    /// The container's `justify-content` style
    justify_content: AlignContent,
    /// The container's `align-items` style
    align_items: AlignItems,
    /// The container's `justify-items` style
    justify_items: AlignItems,
    /// The space available to size the grid tracks in each axis
    available_grid_space: Size<AvailableSpace>,
    /// The container's border-box size, if definite
    outer_node_size: Size<Option<f32>>,
    /// The container's content-box min size, if definite
    inner_min_size: Size<Option<f32>>,
    /// The container's content-box size, if definite
    inner_node_size: Size<Option<f32>>,
    /// 자동 높이를 비율로 정했을 때의 높이
    ratio_height: Option<RatioHeight>,
}

/// Resolve the grid container's style against the layout inputs (step 1 of `compute_grid_layout`)
fn compute_container_constants<Tree: LayoutGridContainer>(
    tree: &Tree,
    style: &Tree::GridContainerStyle<'_>,
    inputs: LayoutInput,
) -> GridContainerConstants {
    let LayoutInput {
        known_dimensions,
        parent_size,
        available_space,
        ..
    } = inputs;

    let direction = style.direction();
    let contain = style.contain();
    let containing_block_claims = style.is_containing_block();

    // 1. Compute "available grid space"
    // https://www.w3.org/TR/css-grid-1/#available-grid-space
    let aspect_ratio = style.aspect_ratio();
    let padding = style
        .padding()
        .resolve_or_zero(parent_size.width, |val, basis| tree.calc(val, basis));
    let border = style
        .border()
        .resolve_or_zero(parent_size.width, |val, basis| tree.calc(val, basis));
    let padding_border = padding + border;
    let padding_border_size = padding_border.sum_axes();
    let box_sizing_adjustment = if style.box_sizing() == BoxSizing::ContentBox {
        padding_border_size
    } else {
        Size::ZERO
    };

    let min_size = style
        .min_size()
        .maybe_resolve(parent_size, |val, basis| tree.calc(val, basis))
        .maybe_apply_aspect_ratio(aspect_ratio)
        .maybe_add(box_sizing_adjustment);
    let max_size = style
        .max_size()
        .maybe_resolve(parent_size, |val, basis| tree.calc(val, basis))
        .maybe_apply_aspect_ratio(aspect_ratio)
        .maybe_add(box_sizing_adjustment);
    // Flex가 항목의 기본 크기를 잴 때는 그 축의 제한을 나중에 적용한다.
    let measured_axis = (inputs.sizing_mode != SizingMode::InherentSize).then_some(inputs.axis);
    let without_measured_axis = |size: Size<Option<f32>>| Size {
        width: size
            .width
            .filter(|_| measured_axis != Some(RequestedAxis::Horizontal)),
        height: size
            .height
            .filter(|_| measured_axis != Some(RequestedAxis::Vertical)),
    };
    // 반대쪽 제한에서 비율로 옮긴 너비 제한도 횟수를 정한다.
    let ratio_limits = RatioBox::new(style, padding_border_size)
        .filter(|_| {
            let size = style.size();
            size.width.is_auto() && size.height.is_auto()
        })
        .map(|ratio| ratio.width_limits(min_size, max_size));
    let repeat_limits = match ratio_limits {
        Some((min_width, max_width)) => [
            min_size.with(AbstractAxis::Inline, min_width),
            max_size.with(AbstractAxis::Inline, max_width),
        ],
        None => [min_size, max_size],
    };
    let min_size = without_measured_axis(min_size);
    let max_size = without_measured_axis(max_size);
    let preferred_size = if inputs.sizing_mode == SizingMode::InherentSize {
        style
            .size()
            .maybe_resolve(parent_size, |val, basis| tree.calc(val, basis))
            .maybe_apply_aspect_ratio(style.aspect_ratio())
            .maybe_add(box_sizing_adjustment)
    } else {
        Size::NONE
    };

    // Scrollbar gutters are reserved when the `overflow` property is set to `Overflow::Scroll`.
    // However, the axis are switched (transposed) because a node that scrolls vertically needs
    // *horizontal* space to be reserved for a scrollbar
    let scrollbar_gutter = style.overflow().transpose().map(|overflow| match overflow {
        Overflow::Scroll => style.scrollbar_width(),
        _ => 0.0,
    });
    #[cfg(feature = "content_size")]
    let is_scroll_container = {
        let overflow = style.overflow();
        overflow.x.is_scroll_container() || overflow.y.is_scroll_container()
    };
    let mut content_box_inset = padding_border;
    content_box_inset.bottom += scrollbar_gutter.y;

    match direction {
        Direction::Ltr => content_box_inset.right += scrollbar_gutter.x,
        Direction::Rtl => content_box_inset.left += scrollbar_gutter.x,
    };

    // `normal` behaves as `stretch` for grid containers
    let align_content = style.grid_align_content(AbstractAxis::Block);
    let justify_content = style.grid_align_content(AbstractAxis::Inline);
    let align_items = style.align_items();
    let justify_items = style.justify_items();
    let constrained_available_space = known_dimensions
        .or(preferred_size)
        .map(|size| size.map(AvailableSpace::Definite))
        .unwrap_or(available_space)
        .maybe_clamp(min_size, max_size)
        .maybe_max(padding_border_size);

    // 부모가 내용으로 정한 높이는 최종 크기에만 쓴다. 행과 자동 반복 횟수는 높이를 모르는 것으로
    // 보고 구한다. 높이가 정해지지 않은 열 방향 Flex의 항목이 그렇다.
    let outer_node_size = Size {
        width: known_dimensions.width,
        height: known_dimensions
            .height
            .filter(|_| inputs.known_dimensions_are_definite.height),
    }
    .or(preferred_size)
    .maybe_clamp(min_size, max_size)
    .maybe_max(padding_border_size);

    // 자동 높이인데 너비와 비율로 높이를 정할 수 있으면 그 높이를 확정된 값으로 보고 행을 구한다.
    let ratio_height = RatioHeight::new(
        style,
        padding_border_size,
        outer_node_size.width,
        min_size.height,
        max_size.height,
        inputs.sizing_mode,
    )
    .filter(|_| known_dimensions.height.or(preferred_size.height).is_none());
    let outer_node_size = Size {
        height: outer_node_size
            .height
            .or(ratio_height.map(|ratio| ratio.height)),
        ..outer_node_size
    };

    // 높이를 정하지 않은 Grid는 내용으로 행을 정한다. 부모에 남은 높이로 행을 줄이거나 늘리지 않는다.
    let available_grid_space = Size {
        width: constrained_available_space
            .width
            .map_definite_value(|space| space - content_box_inset.horizontal_axis_sum()),
        height: outer_node_size
            .height
            .map_or(AvailableSpace::MaxContent, |height| {
                AvailableSpace::Definite(height - content_box_inset.vertical_axis_sum())
            }),
    };

    // The track sizing algorithm operates on the grid container's content box, so the min/max sizes
    // (which are border-box sizes) need converting to content-box sizes before being passed to it
    let inner_min_size = min_size.maybe_sub(content_box_inset.sum_axes());
    let inner_node_size = Size {
        width: outer_node_size
            .width
            .map(|space| space - content_box_inset.horizontal_axis_sum()),
        height: outer_node_size
            .height
            .map(|space| space - content_box_inset.vertical_axis_sum()),
    };

    GridContainerConstants {
        direction,
        contain,
        containing_block_claims,
        padding,
        border,
        padding_border_size,
        min_size,
        max_size,
        repeat_limits,
        preferred_size,
        scrollbar_gutter,
        #[cfg(feature = "content_size")]
        is_scroll_container,
        content_box_inset,
        align_content,
        justify_content,
        align_items,
        justify_items,
        available_grid_space,
        outer_node_size,
        inner_min_size,
        inner_node_size,
        ratio_height,
    }
}

/// 열의 크기나 열 간격에 백분율이 있는지 돌려준다.
fn columns_use_percentage(style: &impl GridContainerStyle) -> bool {
    let uses_percentage =
        |track: TrackSizingFunction| track.min.uses_percentage() || track.max.uses_percentage();
    style.gap().width.0.uses_percentage()
        || style.grid_auto_columns().any(uses_percentage)
        || style.grid_template_columns().is_some_and(|mut template| {
            template.any(|component| match component {
                GenericGridTemplateComponent::Single(track) => uses_percentage(track),
                GenericGridTemplateComponent::Repeat(repeat) => {
                    repeat.tracks().any(uses_percentage)
                }
            })
        })
}

/// 최소와 최대가 같은 길이인 트랙의 크기를 돌려준다. 나머지는 항목을 재야 크기를 알 수 있다.
fn fixed_track_size(
    track: &GridTrack,
    parent_size: Option<f32>,
    calc: impl Fn(*const (), f32) -> f32,
) -> Option<f32> {
    let max = track
        .max_track_sizing_function
        .definite_value(parent_size, &calc)?;
    let min = track
        .min_track_sizing_function
        .definite_value(parent_size, &calc)?;
    (min == max).then_some(max)
}

/// 높이가 정해지면 너비가 달라질 수 있는 상자이거나 그런 자손이 있는지 돌려준다.
/// 여러 열로 나뉘는 세로 Flex와, 높이를 따라 너비가 정해지는 비율 있는 자손이 여기에 해당한다.
fn width_follows_height<Tree: LayoutGridContainer>(tree: &Tree, node: NodeId) -> bool {
    let parent = tree.get_grid_child_style(node);
    parent.wraps_columns()
        || tree.child_ids(node).any(|child| {
            let style = tree.get_grid_child_style(child);
            if style.box_generation_mode() == BoxGenerationMode::None
                || style.position().is_out_of_flow()
            {
                return false;
            }
            let height = style.size().height;
            let has_ratio = style.is_replaced()
                || style.aspect_ratio().is_some()
                || style.preferred_ratio().is_some();
            let follows_height = height.0.uses_percentage()
                || height.is_auto()
                    && parent.stretches_ratio_child(style.align_self(), style.is_replaced());
            // 높이가 길이로 정해진 자식의 자손은 이 상자의 높이를 따르지 않는다.
            has_ratio && follows_height
                || !has_fixed_height(height) && width_follows_height(tree, child)
        })
}

/// 부모와 내용에 상관없이 정해지는 높이인지 돌려준다.
fn has_fixed_height(height: crate::style::Dimension) -> bool {
    !height.is_auto() && !height.0.uses_percentage() && !height.is_sizing_keyword()
}

/// 너비를 모를 때 열을 배치하기 전에 컨테이너의 너비를 먼저 정한다.
///
/// 쓸 수 있는 너비가 있으면 CSS의 shrink-to-fit 너비를 쓴다. 이 너비를 정하기 전에 열을 배치하면
/// `fr` 열이 최대 내용 너비까지 늘어나 컨테이너가 넘친다. 내용에 맞춘 너비를 묻는 중이면 최소·최대
/// 너비나 백분율 열 때문에 항목의 줄바꿈이 달라질 수 있으므로 높이를 구할 때만 먼저 정한다.
/// https://www.w3.org/TR/css-sizing-3/#fit-content-size
fn used_content_width<Tree: LayoutGridContainer>(
    tree: &mut Tree,
    node: NodeId,
    inputs: LayoutInput,
) -> Option<f32> {
    let style = tree.get_grid_container_style(node);
    let constants = compute_container_constants(tree, &style, inputs);
    let available = constants.available_grid_space.width;
    let needs_height =
        inputs.run_mode == RunMode::PerformLayout || inputs.axis != RequestedAxis::Horizontal;
    let depends_on_width = constants.min_size.width.is_some()
        || constants.max_size.width.is_some()
        || columns_use_percentage(&style);
    drop(style);
    if constants.outer_node_size.width.is_some() {
        return None;
    }
    let mut measure = |width| {
        compute_grid_layout(
            tree,
            node,
            LayoutInput {
                run_mode: RunMode::ComputeSize,
                axis: RequestedAxis::Horizontal,
                available_space: Size {
                    width,
                    ..inputs.available_space
                },
                ..inputs
            },
        )
        .size
        .width
    };
    let AvailableSpace::Definite(available) = available else {
        return (needs_height && depends_on_width).then(|| measure(available));
    };
    let limit = available + constants.content_box_inset.horizontal_axis_sum();
    let max_content = measure(AvailableSpace::MaxContent);
    Some(if max_content <= limit {
        max_content
    } else {
        measure(AvailableSpace::MinContent).max(limit)
    })
}

/// 명시한 트랙과 자동으로 만든 트랙, 그 위에 놓은 항목. 재귀하는 함수의 스택을 줄이려고 힙에 둔다.
struct PlacedGrid<S: CheapCloneStr> {
    columns: GridTrackVec<GridTrack>,
    rows: GridTrackVec<GridTrack>,
    items: Vec<GridItem>,
    col_auto_repetition_count: u16,
    row_auto_repetition_count: u16,
    col_counts: TrackCounts,
    row_counts: TrackCounts,
    name_resolver: NamedLineResolver<S>,
    column_line_names: GridLineNames<S>,
    row_line_names: GridLineNames<S>,
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    occupancy: CellOccupancyMatrix,
}

/// Grid를 만들고 항목을 놓는다(`compute_grid_layout`의 2~5단계). 여기서는 자식을 배치하지 않으므로,
/// 재귀하는 함수의 스택을 늘리지 않도록 따로 둔다.
#[inline(never)]
fn place_items_and_create_tracks<Tree: LayoutGridContainer>(
    tree: &Tree,
    node: NodeId,
    constants: &GridContainerConstants,
) -> Box<PlacedGrid<Tree::CustomIdent>> {
    let GridContainerConstants {
        padding_border_size,
        repeat_limits,
        content_box_inset,
        align_items,
        justify_items,
        outer_node_size,
        inner_node_size,
        ..
    } = *constants;
    let style = tree.get_grid_container_style(node);

    // Note: we avoid accessing the grid rows/columns methods more than once as this can
    // cause an expensive-ish computation
    let grid_template_columns = style.grid_template_columns();
    let grid_template_rows = style.grid_template_rows();
    let grid_auto_columns = style.grid_auto_columns();
    let grid_auto_rows = style.grid_auto_rows();

    // 2. Resolve the explicit grid

    // This is very similar to the inner_node_size except if the inner_node_size is not definite but the node
    // has a min- or max- size style then that will be used in it's place.
    let [repeat_min_size, repeat_max_size] = repeat_limits;
    let auto_fit_container_size = outer_node_size
        .or(repeat_max_size)
        .or(repeat_min_size)
        .maybe_clamp(repeat_min_size, repeat_max_size)
        .maybe_max(padding_border_size)
        .maybe_sub(content_box_inset.sum_axes());
    let repeat_inner_min_size = repeat_min_size.maybe_sub(content_box_inset.sum_axes());

    // If the grid container has a definite size or max size in the relevant axis:
    //   - then the number of repetitions is the largest possible positive integer that does not cause the grid to overflow the content
    //     box of its grid container.
    // Otherwise, if the grid container has a definite min size in the relevant axis:
    //   - then the number of repetitions is the smallest possible positive integer that fulfills that minimum requirement
    // Otherwise, the specified track list repeats only once.
    let auto_repeat_fit_strategy = outer_node_size.or(repeat_max_size).map(|val| match val {
        Some(_) => AutoRepeatStrategy::MaxRepetitionsThatDoNotOverflow,
        None => AutoRepeatStrategy::MinRepetitionsThatDoOverflow,
    });

    // Compute the number of rows and columns in the explicit grid *template*
    // (explicit tracks from grid_areas are computed separately below)
    let (col_auto_repetition_count, grid_template_col_count) =
        compute_explicit_grid_size_with_percentage_basis(
            &style,
            auto_fit_container_size.width,
            [
                inner_node_size.width.or(repeat_inner_min_size.width),
                inner_node_size.width,
            ],
            auto_repeat_fit_strategy.width,
            |val, basis| tree.calc(val, basis),
            AbsoluteAxis::Horizontal,
        );
    let (row_auto_repetition_count, grid_template_row_count) =
        compute_explicit_grid_size_with_percentage_basis(
            &style,
            auto_fit_container_size.height,
            [
                inner_node_size.height.or(repeat_inner_min_size.height),
                inner_node_size.height,
            ],
            auto_repeat_fit_strategy.height,
            |val, basis| tree.calc(val, basis),
            AbsoluteAxis::Vertical,
        );

    // type CustomIdent<'a> = <<Tree as LayoutPartialTree>::CoreContainerStyle<'_> as CoreStyle>::CustomIdent;
    let mut name_resolver =
        NamedLineResolver::new(&style, col_auto_repetition_count, row_auto_repetition_count);

    // Clamp the explicit grid to MAX_GRID_TRACKS tracks in each axis
    // https://www.w3.org/TR/css-grid-1/#overlarge-grids
    let explicit_col_count = grid_template_col_count
        .max(name_resolver.area_column_count())
        .min(MAX_GRID_TRACKS);
    let explicit_row_count = grid_template_row_count
        .max(name_resolver.area_row_count())
        .min(MAX_GRID_TRACKS);

    name_resolver.set_explicit_column_count(explicit_col_count);
    name_resolver.set_explicit_row_count(explicit_row_count);

    // Build the per-line names of the explicit grid from the name resolver's collected pairs
    let column_line_names = name_resolver.detailed_line_names(AbsoluteAxis::Horizontal);
    let row_line_names = name_resolver.detailed_line_names(AbsoluteAxis::Vertical);

    // 3. Create the grid items (in document order) and resolve the named lines in their `grid-row`/`grid-column` styles
    // Absolutely positioned children do not take part in grid placement and do not create implicit tracks,
    // so they are excluded here. Each child's style is read and its named lines resolved exactly once; the
    // results drive both the grid size estimate and item placement below.
    let child_count = tree.child_count(node);
    let mut items: Vec<GridItem> = Vec::with_capacity(child_count);
    let mut placements: Vec<ItemPlacement> = Vec::with_capacity(child_count);
    for (index, child_node) in tree.child_ids(node).enumerate() {
        let child_style = tree.get_grid_child_style(child_node);
        if child_style.box_generation_mode() == BoxGenerationMode::None
            || child_style.position().is_out_of_flow()
        {
            continue;
        }
        placements.push(InBothAbsAxis {
            horizontal: name_resolver
                .resolve_column_names(&child_style.grid_column())
                .into_origin_zero(explicit_col_count),
            vertical: name_resolver
                .resolve_row_names(&child_style.grid_row())
                .into_origin_zero(explicit_row_count),
        });
        items.push(GridItem::new_with_style_and_order(
            child_node,
            child_style,
            align_items,
            justify_items,
            index as u16,
        ));
    }

    // 4. Implicit Grid: Estimate Track Counts
    // Estimate the number of rows and columns in the implicit grid (= the entire grid)
    // This is necessary as part of placement. Doing it early here is a perf optimisation to reduce allocations.
    let (est_col_counts, est_row_counts) =
        compute_grid_size_estimate(explicit_col_count, explicit_row_count, &placements);

    // 5. Grid Item Placement
    // Match items (children) to a definite grid position (row start/end and column start/end position)
    let mut cell_occupancy_matrix =
        CellOccupancyMatrix::with_track_counts(est_col_counts, est_row_counts);
    // `items` is in document order from here on (placement only fills in each item's grid area). The track
    // sizing and baseline passes sort references to the items rather than the items themselves.
    place_grid_items(
        &mut cell_occupancy_matrix,
        &mut items,
        &placements,
        style.grid_auto_flow(),
    );

    // Extract track counts from previous step (auto-placement can expand the number of tracks)
    let final_col_counts = *cell_occupancy_matrix.track_counts(AbsoluteAxis::Horizontal);
    let final_row_counts = *cell_occupancy_matrix.track_counts(AbsoluteAxis::Vertical);

    // 5. Initialize Tracks
    // Initialize (explicit and implicit) grid tracks (and gutters)
    // This resolves the min and max track sizing functions for all tracks and gutters
    let mut columns = GridTrackVec::new();
    let mut rows = GridTrackVec::new();
    initialize_grid_tracks(
        &mut columns,
        final_col_counts,
        &style,
        AbsoluteAxis::Horizontal,
        col_auto_repetition_count,
        |column_index| cell_occupancy_matrix.column_is_occupied(column_index),
    );
    initialize_grid_tracks(
        &mut rows,
        final_row_counts,
        &style,
        AbsoluteAxis::Vertical,
        row_auto_repetition_count,
        |row_index| cell_occupancy_matrix.row_is_occupied(row_index),
    );

    drop(grid_template_rows);
    drop(grid_template_columns);
    drop(grid_auto_rows);
    drop(grid_auto_columns);
    drop(style);

    Box::new(PlacedGrid {
        columns,
        rows,
        items,
        col_auto_repetition_count,
        row_auto_repetition_count,
        col_counts: final_col_counts,
        row_counts: final_row_counts,
        name_resolver,
        column_line_names,
        row_line_names,
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        occupancy: cell_occupancy_matrix,
    })
}

/// Grid layout algorithm
/// This consists of a few phases:
///   - Resolving the explicit grid
///   - Placing items (which also resolves the implicit grid)
///   - Track (row/column) sizing
///   - Alignment & Final item placement
pub fn compute_grid_layout<Tree: LayoutGridContainer>(
    tree: &mut Tree,
    node: NodeId,
    inputs: LayoutInput,
) -> LayoutOutput {
    let inputs = match used_content_width(tree, node, inputs) {
        Some(width) => LayoutInput {
            known_dimensions: Size {
                width: Some(width),
                ..inputs.known_dimensions
            },
            ..inputs
        },
        None => inputs,
    };
    let LayoutInput {
        known_dimensions,
        run_mode,
        ..
    } = inputs;

    let style = tree.get_grid_container_style(node);
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    let cyclic_percentage_auto_repeat_fixture =
        style.cyclic_percentage_auto_repeat_fixture_enabled();
    #[cfg(not(feature = "c11-4-grid-track-sizing-fixture-test"))]
    let cyclic_percentage_auto_repeat_fixture = false;
    let mut track_sizing_trace = style
        .track_sizing_trace_enabled()
        .then(GridTrackSizingTrace::default);
    let constants = compute_container_constants(tree, &style, inputs);
    let GridContainerConstants {
        direction,
        padding,
        border,
        padding_border_size,
        min_size,
        max_size,
        preferred_size,
        scrollbar_gutter,
        #[cfg(feature = "content_size")]
        is_scroll_container,
        content_box_inset,
        align_content,
        justify_content,
        align_items,
        justify_items,
        available_grid_space,
        outer_node_size,
        inner_min_size,
        mut inner_node_size,
        ratio_height,
        ..
    } = constants;

    debug_log!("parent_size", dbg:inputs.parent_size);
    debug_log!("outer_node_size", dbg:outer_node_size);
    debug_log!("inner_node_size", dbg:inner_node_size);

    // Short-circuit layout if the container's size is fully determined by the container's size and the run mode
    // is ComputeSize (and thus the container's size is all that we're interested in)
    // 비율로 정한 높이는 내용만큼 늘어날 수 있으므로 행을 구한 다음에 답한다.
    let grows = ratio_height.is_some_and(|ratio| ratio.grows);
    if run_mode == RunMode::ComputeSize {
        if let (
            Size {
                width: Some(width),
                height: Some(height),
            },
            false,
        ) = (outer_node_size.or(known_dimensions), grows)
        {
            return LayoutOutput::from_outer_size(Size { width, height });
        }

        // We can also short-circuit if the width is known and only the width has been requested.
        if inputs.axis == RequestedAxis::Horizontal {
            if let Some(width) = outer_node_size.width {
                return LayoutOutput::from_outer_size(Size { width, height: 0.0 });
            }
        }
    }

    drop(style);

    let mut placed = place_items_and_create_tracks(tree, node, &constants);
    let PlacedGrid {
        columns,
        rows,
        items,
        col_auto_repetition_count,
        row_auto_repetition_count,
        col_counts: final_col_counts,
        row_counts: final_row_counts,
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        name_resolver,
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        column_line_names,
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        occupancy,
        ..
    } = &mut *placed;

    // 6. Track Sizing

    // Convert grid placements in origin-zero coordinates to indexes into the GridTrack (rows and columns) vectors
    // This computation is relatively trivial, but it requires the final number of negative (implicit) tracks in
    // each axis, and doing it up-front here means we don't have to keep repeating that calculation
    resolve_item_track_indexes(items, *final_col_counts, *final_row_counts);
    // For each item, and in each axis, determine whether the item crosses any flexible (fr) tracks
    // Record this as a boolean (per-axis) on each item for later use in the track-sizing algorithm
    determine_if_item_crosses_flexible_or_intrinsic_tracks(items, columns, rows);

    // Determine if the grid has any baseline aligned items
    let has_baseline_aligned_item = items
        .iter()
        .any(|item| item.participates_in_baseline_alignment());

    // 최소와 최대가 같은 길이인 행만 열을 계산하기 전에 높이를 알 수 있다.
    for item in items.iter_mut() {
        item.crosses_indefinite_row =
            item.track_range_excluding_lines(AbstractAxis::Block)
                .any(|index| {
                    fixed_track_size(&rows[index], inner_node_size.height, |val, basis| {
                        tree.calc(val, basis)
                    })
                    .is_none()
                });
        item.first_area_height = if item.crosses_indefinite_row {
            item.grid_area_size(
                AbstractAxis::Inline,
                columns,
                rows,
                inner_node_size,
                |track, basis| {
                    track
                        .max_track_sizing_function
                        .definite_value(basis, |val, basis| tree.calc(val, basis))
                },
                &|val, basis| tree.calc(val, basis),
            )
            .height
        } else {
            None
        };
    }

    // Run track sizing algorithm for Inline axis
    let trace_cyclic_percentage_auto_repeat_columns =
        cyclic_percentage_auto_repeat_fixture && columns.iter().any(GridTrack::uses_percentage);
    track_sizing_algorithm(
        tree,
        AbstractAxis::Inline,
        inner_min_size.get(AbstractAxis::Inline),
        justify_content,
        align_content,
        available_grid_space,
        inner_node_size,
        columns,
        rows,
        items,
        |track: &GridTrack, parent_size: Option<f32>, tree: &Tree| {
            track
                .max_track_sizing_function
                .definite_value(parent_size, |val, basis| tree.calc(val, basis))
        },
        has_baseline_aligned_item,
        false,
        track_sizing_pass_context(
            trace_cyclic_percentage_auto_repeat_columns,
            outer_node_size.width.is_some(),
            *col_auto_repetition_count,
        ),
        track_sizing_trace.as_mut(),
    );
    let initial_column_sum = GridTrack::total_base_size(columns);
    // 비율이 있는 이미지는 행의 높이가 정해진 뒤 열의 내재 너비를 바꿀 수 있다.
    // 이때만 크기 측정 중에도 열과 행을 한 번 더 계산한다.
    let measures_width = run_mode == RunMode::ComputeSize
        && inputs.axis == RequestedAxis::Horizontal
        && outer_node_size.width.is_none();
    for item in items.iter_mut() {
        // 내용에 맞춘 너비를 재는 동안 백분율 열과 `fr` 열은 `auto`처럼 항목의 크기를 따른다.
        item.crosses_intrinsic_column |= measures_width
            && item
                .track_range_excluding_lines(AbstractAxis::Inline)
                .any(|index| columns[index].uses_percentage() || columns[index].is_flexible());
        item.width_depends_on_row = item.crosses_intrinsic_column
            && item.crosses_indefinite_row
            && (item.is_replaced && item.size.height.0.uses_percentage()
                || item.ratio_width_follows_area_height()
                || !has_fixed_height(item.size.height) && width_follows_height(tree, item.node));
    }
    let needs_row_height = items.iter().any(|item| item.width_depends_on_row);
    inner_node_size.width = inner_node_size.width.or_else(|| initial_column_sum.into());

    // 행에 의존하지 않고 너비만 필요한 경우에는 행 측정을 건너뛴다.
    // Note: the short-circuit above has already handled the case where the container's width is known.
    if run_mode == RunMode::ComputeSize
        && inputs.axis == RequestedAxis::Horizontal
        && !needs_row_height
    {
        let width = (initial_column_sum + content_box_inset.horizontal_axis_sum())
            .maybe_clamp(min_size.width, max_size.width)
            .max(padding_border_size.width);
        return LayoutOutput::from_outer_size(Size { width, height: 0.0 });
    }

    // Run track sizing algorithm for Block axis
    let trace_cyclic_percentage_auto_repeat_rows =
        cyclic_percentage_auto_repeat_fixture && rows.iter().any(GridTrack::uses_percentage);
    track_sizing_algorithm(
        tree,
        AbstractAxis::Block,
        inner_min_size.get(AbstractAxis::Block),
        align_content,
        justify_content,
        available_grid_space,
        inner_node_size,
        rows,
        columns,
        items,
        |track: &GridTrack, _, _| Some(track.base_size),
        has_baseline_aligned_item,
        false,
        track_sizing_pass_context(
            trace_cyclic_percentage_auto_repeat_rows,
            outer_node_size.height.is_some(),
            *row_auto_repetition_count,
        ),
        track_sizing_trace.as_mut(),
    );
    let initial_row_sum = GridTrack::total_base_size(rows);

    debug_log!("initial_column_sum", dbg:initial_column_sum);
    debug_log!(dbg: columns.iter().map(|track| track.base_size).collect::<Vec<_>>());
    debug_log!("initial_row_sum", dbg:initial_row_sum);
    debug_log!(dbg: rows.iter().map(|track| track.base_size).collect::<Vec<_>>());

    // 6. Compute container size
    let resolved_style_size = known_dimensions.or(preferred_size);
    let mut container_border_box = Size {
        width: resolved_style_size
            .get(AbstractAxis::Inline)
            .unwrap_or_else(|| initial_column_sum + content_box_inset.horizontal_axis_sum())
            .maybe_clamp(min_size.width, max_size.width)
            .max(padding_border_size.width),
        height: resolved_style_size
            .get(AbstractAxis::Block)
            .unwrap_or_else(|| {
                let content = initial_row_sum + content_box_inset.vertical_axis_sum();
                ratio_height.map_or(content, |ratio| ratio.with_content(content))
            })
            .maybe_clamp(min_size.height, max_size.height)
            .max(padding_border_size.height),
    };
    let mut container_content_box = Size {
        width: f32_max(
            0.0,
            container_border_box.width - content_box_inset.horizontal_axis_sum(),
        ),
        height: f32_max(
            0.0,
            container_border_box.height - content_box_inset.vertical_axis_sum(),
        ),
    };

    // If only the container's size has been requested
    if run_mode == RunMode::ComputeSize && !needs_row_height {
        return LayoutOutput::from_outer_size(container_border_box);
    }

    // The container's size is now determined, so percentages resolve against its content box when re-running track sizing.
    // This may be a no-op if the container's size was known upfront (in which case it already equals `inner_node_size`).
    inner_node_size = container_content_box.map(Some);
    let resolved_available_grid_space = container_content_box.map(AvailableSpace::Definite);

    // Column sizing must be re-run (once) if:
    //   - The grid container's width was initially indefinite and there are any columns with percentage track sizing functions
    //   - The width of any grid item crossing an intrinsically sized track follows its height
    // TODO: Only rerun sizing for tracks that actually require it rather than for all tracks if any need it.
    let mut rerun_column_sizing;
    let mut intrinsic_column_contribution_changed = false;

    // 내용에 맞춘 너비를 재는 동안에는 백분율의 기준이 정해지지 않았다.
    let has_percentage_column =
        !measures_width && columns.iter().any(|track| track.uses_percentage());
    // 행이 하나여서 간격이 없어도 Chrome은 행 간격이 백분율이면 정해진 높이로 다시 계산한다.
    let has_percentage_row = rows.iter().any(|track| track.uses_percentage())
        || tree
            .get_grid_container_style(node)
            .gap()
            .height
            .0
            .uses_percentage();
    let parent_width_indefinite = outer_node_size.width.is_none();
    let rerun_percentage_column_sizing = parent_width_indefinite && has_percentage_column;
    rerun_column_sizing = rerun_percentage_column_sizing;
    // 항목의 높이를 따라 열을 다시 계산할 때도 내용으로 정한 너비를 백분율의 기준으로 쓰지 않는다.
    let column_basis_size = if needs_row_height && parent_width_indefinite && !has_percentage_column
    {
        inner_node_size.with(AbstractAxis::Inline, None)
    } else {
        inner_node_size
    };
    // 자동 높이의 남은 공간은 행을 벌리는 데만 쓴다. 열을 다시 계산할 때는 넣지 않는다.
    let column_basis_size = Size {
        height: column_basis_size
            .height
            .filter(|_| outer_node_size.height.is_some()),
        ..column_basis_size
    };

    if !rerun_column_sizing {
        // 행의 크기를 구했으므로 정렬로 벌어지는 간격도 다시 구한다.
        adjust_gutters_for_alignment(
            align_content,
            column_basis_size.height,
            |track, _| Some(track.base_size),
            rows,
        );
        // 높이를 따라 너비가 달라지는 항목만 다시 잰다. 나머지는 처음 구한 너비를 그대로 쓴다.
        for item in items.iter_mut() {
            if !item.width_depends_on_row {
                continue;
            }
            item.min_content_contribution_cache.width = None;
            item.max_content_contribution_cache.width = None;
            item.minimum_contribution_cache.width = None;
        }
        intrinsic_column_contribution_changed = needs_row_height;
        rerun_column_sizing = intrinsic_column_contribution_changed;
    } else {
        // Clear intrinsic width caches
        items.iter_mut().for_each(|item| {
            item.min_content_contribution_cache.width = None;
            item.max_content_contribution_cache.width = None;
            item.minimum_contribution_cache.width = None;
        });
    }

    // Row sizing must be re-run (once) if:
    //   - The grid container's height was initially indefinite and there are any rows with percentage track sizing functions
    //   - Column sizing was re-run and any grid item crossing an intrinsically sized track's min content contribution height has changed
    // TODO: Only rerun sizing for tracks that actually require it rather than for all tracks if any need it.
    let parent_height_indefinite = outer_node_size.height.is_none();
    // 비율의 합이 1보다 작은 `fr` 행은 정해진 높이에서 다시 계산한다. 높이를 모를 때 구한 행의
    // 합을 컨테이너 높이로 정한 다음, 그 높이에 남은 공간을 비율만큼만 나눈다.
    // 합이 1 이상이어도 내용에 맞춰 먼저 고정되는 행을 빼면 1보다 작아질 수 있다. 최소·최대
    // 높이에 걸렸을 때도 정해진 높이에서 처음부터 다시 계산한다.
    let is_clamped =
        known_dimensions.height.is_some() || min_size.height.is_some() || max_size.height.is_some();
    let has_unsettled_flexible_rows = rows
        .iter()
        .any(|track| track.is_flexible() && (is_clamped || track.flex_factor() < 1.0));
    // 부모가 항목을 늘이거나 줄여 내용으로 구한 높이와 달라졌으면 그 높이로 행을 다시 계산한다.
    let content_height = (initial_row_sum + content_box_inset.vertical_axis_sum())
        .maybe_clamp(min_size.height, max_size.height)
        .max(padding_border_size.height);
    let has_imposed_height = known_dimensions
        .height
        .is_some_and(|height| (height - content_height).abs() > 1.0 / 64.0);
    // 비율로 정한 높이가 내용 때문에 늘어났으면 늘어난 높이로 행을 다시 계산한다.
    let has_grown =
        ratio_height.is_some_and(|ratio| container_border_box.height > ratio.height + 1.0 / 64.0);
    // 열이 행의 높이를 따르면 먼저 구한 컨테이너 높이를 정해진 높이로 보고 행을 다시 계산한다.
    let rerun_percentage_row_sizing = has_grown
        || parent_height_indefinite
            && (has_percentage_row
                || has_unsettled_flexible_rows
                || has_imposed_height
                || needs_row_height);
    let mut rerun_row_sizing = rerun_percentage_row_sizing;
    let mut intrinsic_row_contribution_changed = false;

    if rerun_row_sizing {
        // Clear intrinsic height caches
        items.iter_mut().for_each(|item| {
            item.min_content_contribution_cache.height = None;
            item.max_content_contribution_cache.height = None;
            item.minimum_contribution_cache.height = None;
        });
    }

    if rerun_column_sizing {
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        if cyclic_percentage_auto_repeat_fixture && rerun_percentage_column_sizing {
            let (resolved_repetition_count, resolved_template_track_count) = {
                let style = tree.get_grid_container_style(node);
                compute_explicit_grid_size_in_axis(
                    &style,
                    Some(container_content_box.width),
                    AutoRepeatStrategy::MaxRepetitionsThatDoNotOverflow,
                    |val, basis| tree.calc(val, basis),
                    AbsoluteAxis::Horizontal,
                )
            };
            if resolved_repetition_count != *col_auto_repetition_count {
                *col_auto_repetition_count = resolved_repetition_count;
                let explicit_col_count = resolved_template_track_count
                    .max(name_resolver.area_column_count())
                    .min(MAX_GRID_TRACKS);
                name_resolver.set_explicit_column_count(explicit_col_count);
                *column_line_names = name_resolver.detailed_line_names(AbsoluteAxis::Horizontal);

                // This exact fixture has one auto-placed item in the first explicit track and no
                // named lines or implicit tracks. The expanded column after that occupied track
                // is therefore empty and can be added without rerunning placement.
                final_col_counts.explicit = explicit_col_count;
                let mut reexpanded_columns = GridTrackVec::new();
                let style = tree.get_grid_container_style(node);
                initialize_grid_tracks(
                    &mut reexpanded_columns,
                    *final_col_counts,
                    &style,
                    AbsoluteAxis::Horizontal,
                    *col_auto_repetition_count,
                    |column_index| occupancy.column_is_occupied(column_index),
                );
                *columns = reexpanded_columns;
            }
        }
        let column_sizing_available_space = if rerun_percentage_column_sizing {
            resolved_available_grid_space
        } else {
            available_grid_space
        };
        // Re-run track sizing algorithm for Inline axis
        track_sizing_algorithm(
            tree,
            AbstractAxis::Inline,
            inner_min_size.get(AbstractAxis::Inline),
            justify_content,
            align_content,
            column_sizing_available_space,
            column_basis_size,
            columns,
            rows,
            items,
            |track: &GridTrack, _, _| Some(track.base_size),
            has_baseline_aligned_item,
            false,
            track_sizing_pass_context(
                cyclic_percentage_auto_repeat_fixture && rerun_percentage_column_sizing,
                true,
                *col_auto_repetition_count,
            ),
            track_sizing_trace.as_mut(),
        );

        // The column widths may have changed, so the items' intrinsic height contributions need to be recomputed
        // (unless row sizing is being re-run anyway, in which case the caches have already been cleared).
        if !rerun_row_sizing {
            // 열의 크기가 바뀌었으므로 정렬로 벌어지는 간격도 다시 구한다.
            adjust_gutters_for_alignment(
                justify_content,
                inner_node_size.width,
                |track, _| Some(track.base_size),
                columns,
            );
            // Note: every item must be visited (no short-circuiting) as the closure updates each item's caches
            intrinsic_row_contribution_changed = items
                .iter_mut()
                .filter(|item| item.crosses_intrinsic_row)
                .fold(false, |any_changed, item| {
                    let grid_area_size = item.grid_area_size(
                        AbstractAxis::Block,
                        rows,
                        columns,
                        inner_node_size,
                        |track: &GridTrack, _| Some(track.base_size),
                        &|val, basis| tree.calc(val, basis),
                    );
                    let available_space = grid_area_size.with(AbstractAxis::Block, None);
                    let new_min_content_contribution = item.min_content_contribution(
                        AbstractAxis::Block,
                        tree,
                        grid_area_size,
                        available_space,
                    );

                    let has_changed = Some(new_min_content_contribution)
                        != item.min_content_contribution_cache.height
                        || item.width_depends_on_row;

                    item.min_content_contribution_cache.height = Some(new_min_content_contribution);
                    item.max_content_contribution_cache.height = None;
                    item.minimum_contribution_cache.height = None;

                    any_changed | has_changed
                });
            rerun_row_sizing = intrinsic_row_contribution_changed;
        }
    }

    if rerun_row_sizing {
        // `max-height`에 걸린 Grid에서 높이를 따라 너비가 달라지는 항목이 늘어나지 않으면, Chrome은
        // 행을 다시 계산할 때 내용에 맞춘 크기를 줄이지 않는다.
        let keeps_content_rows = needs_row_height
            && !items.iter().any(|item| {
                // 백분율 높이도 자손의 너비를 바꾸면 늘어난 높이와 같다.
                let is_definite = item.stretches_height()
                    || item.size.height.0.uses_percentage()
                        && !item.is_replaced
                        && item.preferred_ratio.is_none();
                item.width_depends_on_row && item.crosses_intrinsic_row && is_definite
            })
            && resolved_style_size.height.is_none()
            && max_size
                .height
                .is_some_and(|max| container_border_box.height >= max)
            && !has_percentage_row
            && !rows.iter().any(|track| track.is_flexible());
        let row_sizing_available_space = if keeps_content_rows {
            available_grid_space.with(AbstractAxis::Block, AvailableSpace::MaxContent)
        } else if rerun_percentage_row_sizing {
            resolved_available_grid_space
        } else {
            available_grid_space
        };
        // Re-run track sizing algorithm for Block axis
        track_sizing_algorithm(
            tree,
            AbstractAxis::Block,
            inner_min_size.get(AbstractAxis::Block),
            align_content,
            justify_content,
            row_sizing_available_space,
            Size {
                height: inner_node_size.height.filter(|_| !keeps_content_rows),
                ..inner_node_size
            },
            rows,
            columns,
            items,
            |track: &GridTrack, _, _| Some(track.base_size),
            has_baseline_aligned_item,
            false,
            track_sizing_pass_context(
                cyclic_percentage_auto_repeat_fixture && rerun_percentage_row_sizing,
                true,
                *row_auto_repetition_count,
            ),
            track_sizing_trace.as_mut(),
        );
    }

    if (intrinsic_column_contribution_changed && !has_percentage_column)
        || (intrinsic_row_contribution_changed && !has_percentage_row)
    {
        let final_column_sum = GridTrack::total_base_size(columns);
        let final_row_sum = GridTrack::total_base_size(rows);

        if intrinsic_column_contribution_changed && !has_percentage_column {
            container_border_box.width = resolved_style_size
                .get(AbstractAxis::Inline)
                .unwrap_or_else(|| final_column_sum + content_box_inset.horizontal_axis_sum())
                .maybe_clamp(min_size.width, max_size.width)
                .max(padding_border_size.width);
            container_content_box.width = f32_max(
                0.0,
                container_border_box.width - content_box_inset.horizontal_axis_sum(),
            );
        }

        // 백분율의 기준이 된 컨테이너 높이를 두 번째 측정값으로 덮어쓰지 않는다.
        if intrinsic_row_contribution_changed && !has_percentage_row && !needs_row_height {
            container_border_box.height = resolved_style_size
                .get(AbstractAxis::Block)
                .unwrap_or_else(|| final_row_sum + content_box_inset.vertical_axis_sum())
                .maybe_clamp(min_size.height, max_size.height)
                .max(padding_border_size.height);
            container_content_box.height = f32_max(
                0.0,
                container_border_box.height - content_box_inset.vertical_axis_sum(),
            );
        }
    }

    // If only the container's size has been requested
    if run_mode == RunMode::ComputeSize {
        // 행의 높이에서 옮긴 너비는 최소 내용 너비를 잴 때 더 클 수 있다. 최대 내용 너비는 그보다 작지 않다.
        if measures_width
            && needs_row_height
            && inputs.available_space.width == AvailableSpace::MaxContent
        {
            let min_content = LayoutInput {
                available_space: Size {
                    width: AvailableSpace::MinContent,
                    ..inputs.available_space
                },
                ..inputs
            };
            let width = compute_grid_layout(tree, node, min_content).size.width;
            container_border_box.width = container_border_box.width.max(width);
        }
        return LayoutOutput::from_outer_size(container_border_box);
    }

    // 8. Track Alignment

    // Align columns
    let inline_size_without_scrollbar =
        f32_max(container_border_box.width - padding_border_size.width, 0.0);
    let inline_scrollbar_gutter_for_alignment =
        f32_min(scrollbar_gutter.x, inline_size_without_scrollbar);
    align_tracks(
        container_content_box.get(AbstractAxis::Inline),
        Line {
            start: padding.left
                + if direction.is_rtl() {
                    inline_scrollbar_gutter_for_alignment
                } else {
                    0.0
                },
            end: padding.right
                + if direction.is_rtl() {
                    0.0
                } else {
                    inline_scrollbar_gutter_for_alignment
                },
        },
        Line {
            start: border.left,
            end: border.right,
        },
        columns,
        justify_content,
        direction.is_rtl(),
    );
    // Align rows
    align_tracks(
        container_content_box.get(AbstractAxis::Block),
        Line {
            start: padding.top,
            end: padding.bottom,
        },
        Line {
            start: border.top,
            end: border.bottom,
        },
        rows,
        align_content,
        false,
    );

    // 9. Size, Align, and Position Grid Items

    #[cfg_attr(not(feature = "content_size"), allow(unused_mut))]
    let mut item_overflow_rect = Rect::ZERO;

    let container_alignment_styles = InBothAbsAxis {
        horizontal: justify_items,
        vertical: align_items,
    };

    // Position in-flow children (stored in items vector)
    for (index, item) in items.iter_mut().enumerate() {
        // Tracks are stored in logical order. In RTL the physical offsets are assigned
        // right-to-left, so an item's physical left edge is derived from its logical end
        // line and its physical right edge from its logical start line.
        let grid_area = Rect {
            top: rows[item.row_indexes.start as usize + 1].offset,
            bottom: rows[item.row_indexes.end as usize].offset,
            left: if direction.is_rtl() {
                columns[item.column_indexes.end as usize - 1].offset
            } else {
                columns[item.column_indexes.start as usize + 1].offset
            },
            right: if direction.is_rtl() {
                columns[item.column_indexes.start as usize].offset
            } else {
                columns[item.column_indexes.end as usize].offset
            },
        };
        // 행의 높이를 모르고 처음 잰 너비는 높이를 따르는 내용이 있을 때만 다시 잰다.
        // 길이가 정해진 열과 행에만 놓인 항목은 먼저 재지 않으므로 실제 높이로 잰다.
        let was_measured = item.crosses_intrinsic_row
            || item.crosses_flexible_row
            || item
                .track_range_excluding_lines(AbstractAxis::Inline)
                .any(|index| {
                    fixed_track_size(&columns[index], inner_node_size.width, |val, basis| {
                        tree.calc(val, basis)
                    })
                    .is_none()
                });
        let keyword_width_row_height = if (item.size.width.is_sizing_keyword()
            || item.shrinks_to_fit_width())
            && (!item.crosses_indefinite_row
                || !was_measured
                || item.is_replaced
                || width_follows_height(tree, item.node))
        {
            Some(grid_area.bottom - grid_area.top)
        } else {
            item.first_area_height
        };
        #[cfg_attr(not(feature = "content_size"), allow(unused_variables))]
        let (overflow_contribution, y_position, height) = align_and_position_item(
            tree,
            item.node,
            index as u32,
            grid_area,
            Size {
                width: grid_area.right - grid_area.left,
                height: grid_area.bottom - grid_area.top,
            },
            container_alignment_styles,
            item.baseline_shim,
            direction,
            keyword_width_row_height,
            item.shrinks_to_fit_width(),
            container_border_box.width,
            border,
            #[cfg(feature = "content_size")]
            is_scroll_container,
            &mut item.oof_candidates,
        );
        item.y_position = y_position;
        item.height = height;

        #[cfg(feature = "content_size")]
        {
            item_overflow_rect = item_overflow_rect.union(overflow_contribution);
        }
    }

    finish_grid_layout(
        tree,
        node,
        &constants,
        placed,
        container_border_box,
        item_overflow_rect,
        track_sizing_trace,
    )
}

/// 항목을 배치한 뒤 문서 흐름에서 빠진 자식의 자리와 Grid 정보, 기준선을 정한다. 일반 자식을 더
/// 배치하지 않으므로, 재귀하는 함수의 스택을 늘리지 않도록 따로 둔다.
#[inline(never)]
fn finish_grid_layout<Tree: LayoutGridContainer>(
    tree: &mut Tree,
    node: NodeId,
    constants: &GridContainerConstants,
    grid: Box<PlacedGrid<Tree::CustomIdent>>,
    container_border_box: Size<f32>,
    item_overflow_rect: Rect<f32>,
    track_sizing_trace: Option<GridTrackSizingTrace>,
) -> LayoutOutput {
    let GridContainerConstants {
        direction,
        contain,
        containing_block_claims,
        padding,
        border,
        scrollbar_gutter,
        #[cfg(feature = "content_size")]
        is_scroll_container,
        align_items,
        justify_items,
        ..
    } = *constants;
    let PlacedGrid {
        columns,
        rows,
        mut items,
        col_counts: final_col_counts,
        row_counts: final_row_counts,
        name_resolver,
        mut column_line_names,
        mut row_line_names,
        ..
    } = *grid;

    // Out-of-flow candidates in document order: direct out-of-flow children of the grid
    // interleaved with candidates bubbled from in-flow children's subtrees. These are laid out
    // by the out-of-flow positioning pass (`compute_oof_layout`), which runs after this algorithm.
    let mut oof_candidates = OofCandidates::new();

    // Position hidden and absolutely positioned children, merging in the candidates bubbled out
    // of in-flow children's subtrees (`items` is sorted by `source_order`, i.e. child index)
    let mut order = items.len() as u32;
    let mut in_flow_items = items.iter_mut().peekable();
    (0..tree.child_count(node)).for_each(|index| {
        if let Some(item) = in_flow_items.next_if(|item| item.source_order as usize == index) {
            oof_candidates.append(&mut item.oof_candidates);
            return;
        }

        let child = tree.get_child_id(node, index);
        let child_style = tree.get_grid_child_style(child);

        // Position hidden child
        if child_style.box_generation_mode() == BoxGenerationMode::None {
            drop(child_style);
            tree.set_unrounded_layout(child, &Layout::with_order(order));
            tree.perform_child_layout(
                child,
                Size::NONE,
                Size::NONE,
                Size::MAX_CONTENT,
                SizingMode::InherentSize,
                Line::FALSE,
            );
            order += 1;
            return;
        }

        // Emit out-of-flow children as candidates for the out-of-flow positioning pass
        // (`compute_oof_layout`), which lays out those for which this grid is the containing
        // block after this algorithm has run (resolving their grid areas from the detailed grid
        // info recorded below).
        if child_style.position().is_out_of_flow() {
            let position = child_style.position();
            let item_direction = child_style.direction();
            let justify_self = child_style
                .justify_self()
                .unwrap_or(justify_items)
                .resolve_self_relative(item_direction, direction, true);
            let align_self = child_style
                .align_self()
                .unwrap_or(align_items)
                .resolve_self_relative(item_direction, direction, false);

            // The static-position rectangle: the grid area determined by the grid-placement
            // properties when this grid is the child's containing block, and otherwise the
            // grid's content box, as if the child were the sole grid item in a grid area
            // coinciding with the grid's content edges (grid placement does not apply when the
            // grid is not the containing block).
            // https://www.w3.org/TR/css-grid-1/#static-position
            let area = if containing_block_claims.for_position(position) {
                resolve_static_position_grid_area(
                    &child_style,
                    &name_resolver,
                    final_row_counts,
                    final_col_counts,
                    &rows,
                    &columns,
                    direction,
                    border,
                    scrollbar_gutter,
                    container_border_box,
                )
            } else {
                Rect {
                    left: border.left
                        + padding.left
                        + if direction.is_rtl() {
                            scrollbar_gutter.x
                        } else {
                            0.0
                        },
                    right: container_border_box.width
                        - border.right
                        - padding.right
                        - if direction.is_rtl() {
                            0.0
                        } else {
                            scrollbar_gutter.x
                        },
                    top: border.top + padding.top,
                    bottom: container_border_box.height
                        - border.bottom
                        - padding.bottom
                        - scrollbar_gutter.y,
                }
            };
            drop(child_style);

            oof_candidates.push(OofCandidate {
                node: child,
                order,
                position,
                static_position: Point {
                    x: AxisStaticPosition::from_alignment(
                        justify_self,
                        Line {
                            start: area.left,
                            end: area.right,
                        },
                        direction.is_rtl(),
                    ),
                    y: AxisStaticPosition::from_alignment(
                        align_self,
                        Line {
                            start: area.top,
                            end: area.bottom,
                        },
                        false,
                    ),
                },
            });

            order += 1;
        }
    });

    let absolute_position_inset = border
        + Rect {
            left: if direction.is_rtl() {
                scrollbar_gutter.x
            } else {
                0.0
            },
            right: if direction.is_rtl() {
                0.0
            } else {
                scrollbar_gutter.x
            },
            top: 0.0,
            bottom: scrollbar_gutter.y,
        };
    let absolute_position_area = container_border_box - absolute_position_inset.sum_axes();
    let absolute_position_offset = Point {
        x: absolute_position_inset.left,
        y: absolute_position_inset.top,
    };
    // Store the detailed grid info before the out-of-flow positioning pass so that the pass can
    // resolve the grid areas of out-of-flow boxes whose containing block is this grid
    let areas =
        name_resolver.populate_detailed_line_resolvers(&mut row_line_names, &mut column_line_names);
    tree.set_detailed_grid_info(
        node,
        DetailedGridInfo {
            rows: DetailedGridTracksInfo::from_grid_tracks_and_track_count(
                final_row_counts,
                rows,
                row_line_names,
            ),
            columns: DetailedGridTracksInfo::from_grid_tracks_and_track_count(
                final_col_counts,
                columns,
                column_line_names,
            ),
            items: items
                .iter()
                .map(DetailedGridItemsInfo::from_grid_item)
                .collect(),
            areas,
            track_sizing_trace,
        },
    );

    let oof_positioning_area = Some(OofPositioningArea {
        size: absolute_position_area,
        offset: absolute_position_offset,
    });

    // If there are no in-flow items then return the container size and the overflow (no baseline)
    if items.is_empty() {
        #[cfg(feature = "content_size")]
        let mut output = {
            let mut overflow_rect = item_overflow_rect;
            if is_scroll_container {
                overflow_rect.right += if direction.is_rtl() {
                    padding.left
                } else {
                    padding.right
                };
                overflow_rect.bottom += padding.bottom;
            }
            LayoutOutput::from_sizes(container_border_box, overflow_rect)
        };
        #[cfg(not(feature = "content_size"))]
        let mut output = LayoutOutput::from_outer_size(container_border_box);
        output.oof_candidates = oof_candidates;
        output.oof_positioning_area = oof_positioning_area;
        return output;
    }

    // Determine the grid container baseline(s) (currently we only compute the first baseline)
    // Layout containment suppresses the box's baseline for baseline-alignment purposes
    let grid_container_baseline: Option<f32> = if contain.suppresses_baseline() {
        None
    } else {
        // Get the row index of the first row containing items
        let first_row = items
            .iter()
            .map(|item| item.row_indexes.start)
            .min()
            .unwrap();

        // Check if any items in *this row* participate in baseline alignment
        // (items with an auto block-axis margin do not participate: https://www.w3.org/TR/css-align-3/#baseline-align-self)
        let mut first_row_items = items
            .iter()
            .filter(|item| item.row_indexes.start == first_row);
        let first_item = first_row_items.next().unwrap();
        let item = if first_item.participates_in_baseline_alignment() {
            first_item
        } else {
            first_row_items
                .find(|item| item.participates_in_baseline_alignment())
                .unwrap_or(first_item)
        };

        Some(item.y_position + item.baseline.unwrap_or(item.height))
    };

    // A scroll container's own padding at the end of the content is part of its scrollable
    // overflow region, so it is included in the in-flow overflow rect. Boxes that are not
    // scroll containers do not extend their overflow region by their own padding.
    #[cfg(feature = "content_size")]
    let scrollable_overflow_rect = {
        let mut overflow_rect = item_overflow_rect;
        if is_scroll_container {
            overflow_rect.right += if direction.is_rtl() {
                padding.left
            } else {
                padding.right
            };
            overflow_rect.bottom += padding.bottom;
        }
        overflow_rect
    };
    #[cfg(not(feature = "content_size"))]
    let scrollable_overflow_rect = item_overflow_rect;

    let mut output = LayoutOutput::from_sizes_and_baselines(
        container_border_box,
        scrollable_overflow_rect,
        Baselines::from_first(grid_container_baseline),
    );
    output.oof_candidates = oof_candidates;
    output.oof_positioning_area = oof_positioning_area;
    output
}

/// Resolve the static-position rectangle (the grid area determined by the grid-placement
/// properties) for an out-of-flow child of a positioned grid container.
///
/// Content alignment (align-content/justify-content) may distribute free space before, between,
/// or after tracks. Grid lines used by absolutely positioned items resolve to the edges of the
/// tracks adjacent to the line rather than to the raw gutter offset:
///   - As a start edge, a line resolves to the start of the track that follows it
///   - As an end edge, a line resolves to the end of the track that precedes it
#[allow(clippy::too_many_arguments)]
fn resolve_static_position_grid_area<S: CheapCloneStr>(
    child_style: &impl GridItemStyle<CustomIdent = S>,
    name_resolver: &NamedLineResolver<S>,
    final_row_counts: TrackCounts,
    final_col_counts: TrackCounts,
    rows: &[GridTrack],
    columns: &[GridTrack],
    direction: Direction,
    border: Rect<f32>,
    scrollbar_gutter: Point<f32>,
    container_border_box: Size<f32>,
) -> Rect<f32> {
    // Convert grid-col-{start/end} into Option's of indexes into the columns vector
    // The Option is None if the style property is Auto and an unresolvable Span
    let maybe_col_indexes = name_resolver
        .resolve_column_names(&child_style.grid_column())
        .into_origin_zero(final_col_counts.explicit)
        .resolve_absolutely_positioned_grid_tracks()
        .map(|maybe_grid_line| {
            maybe_grid_line
                .and_then(|line: OriginZeroLine| line.try_into_track_vec_index(final_col_counts))
        });
    // Convert grid-row-{start/end} into Option's of indexes into the row vector
    // The Option is None if the style property is Auto and an unresolvable Span
    let maybe_row_indexes = name_resolver
        .resolve_row_names(&child_style.grid_row())
        .into_origin_zero(final_row_counts.explicit)
        .resolve_absolutely_positioned_grid_tracks()
        .map(|maybe_grid_line| {
            maybe_grid_line
                .and_then(|line: OriginZeroLine| line.try_into_track_vec_index(final_row_counts))
        });

    /// Resolve a grid line (by track vector index) used as a start edge to a position
    fn line_as_start_edge(tracks: &[GridTrack], index: usize) -> f32 {
        tracks.get(index + 1).unwrap_or(&tracks[index]).offset
    }
    /// Resolve a grid line (by track vector index) used as an end edge to a position
    fn line_as_end_edge(tracks: &[GridTrack], index: usize) -> f32 {
        if index == 0 {
            tracks.get(1).unwrap_or(&tracks[0]).offset
        } else {
            tracks[index].offset
        }
    }
    // In RTL, tracks remain in logical order but physical offsets are assigned
    // right-to-left: a line used as an inline-start edge resolves to the physical
    // *right* edge of the track that follows it (its gutter's offset), and a line
    // used as an inline-end edge resolves to the physical *left* edge (offset) of
    // the track that precedes it.
    /// Resolve a grid line used as an inline-start edge to a physical right x-position (RTL)
    fn rtl_line_as_start_edge(tracks: &[GridTrack], index: usize) -> f32 {
        if tracks.len() > index + 1 {
            // The gutter's offset is the physical right edge of the track that follows the line
            tracks[index].offset
        } else if index == 0 {
            tracks[0].offset
        } else {
            // No track follows the line: resolve to the line itself, which is the physical
            // left edge of the track that precedes it (the trailing gutter is assigned its
            // offset before any alignment offset is applied, so it cannot be used here)
            tracks[index - 1].offset
        }
    }
    /// Resolve a grid line used as an inline-end edge to a physical left x-position (RTL)
    fn rtl_line_as_end_edge(tracks: &[GridTrack], index: usize) -> f32 {
        if index == 0 {
            tracks[0].offset
        } else {
            tracks[index - 1].offset
        }
    }

    // In RTL the item's physical left edge derives from its logical end line and its
    // physical right edge from its logical start line.
    let (grid_area_left, grid_area_right) = if direction.is_rtl() {
        (
            maybe_col_indexes
                .end
                .map(|index| rtl_line_as_end_edge(columns, index))
                .unwrap_or(border.left + scrollbar_gutter.x),
            maybe_col_indexes
                .start
                .map(|index| rtl_line_as_start_edge(columns, index))
                .unwrap_or(container_border_box.width - border.right),
        )
    } else {
        (
            maybe_col_indexes
                .start
                .map(|index| line_as_start_edge(columns, index))
                .unwrap_or(border.left),
            maybe_col_indexes
                .end
                .map(|index| line_as_end_edge(columns, index))
                .unwrap_or(container_border_box.width - border.right - scrollbar_gutter.x),
        )
    };

    Rect {
        top: maybe_row_indexes
            .start
            .map(|index| line_as_start_edge(rows, index))
            .unwrap_or(border.top),
        bottom: maybe_row_indexes
            .end
            .map(|index| line_as_end_edge(rows, index))
            .unwrap_or(container_border_box.height - border.bottom - scrollbar_gutter.y),
        left: grid_area_left,
        right: grid_area_right,
    }
}

/// opt-in Grid track-sizing trace에 사용하는 자료형입니다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GridTrackSizingStageKind {
    /// Track base size와 growth limit을 초기화했습니다(CSS Grid 11.4).
    Initialize,
    /// 비-spanning, spanning 또는 flexible item contribution 묶음을 분배했습니다(11.5).
    IntrinsicItemBatch {
        /// 이 묶음에서 각 item이 span하는 track 수입니다.
        span: u16,
        /// 이 묶음의 item이 flexible track을 가로지르는지 나타냅니다.
        crosses_flexible_track: bool,
    },
    /// Intrinsic track sizing을 마쳤습니다(11.5).
    IntrinsicSizingComplete,
    /// 유한 growth limit을 최대로 늘렸습니다(11.6).
    MaximizeTracks,
    /// Flexible track을 확장했습니다(11.7).
    ExpandFlexibleTracks,
    /// auto maximum track을 늘렸습니다(11.8).
    StretchAutoTracks {
        /// Container 정렬이 stretch 단계를 켰는지 나타냅니다.
        applied: bool,
    },
    /// fixed minimum track의 base size가 이미 최종값이라 뒤 단계를 건너뛰었습니다.
    FixedTrackEarlyReturn,
}

/// item contribution 값을 만든 intrinsic-size 질의 종류입니다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GridTrackSizingContributionKind {
    /// 선택된 automatic minimum 규칙을 반영한 CSS minimum contribution입니다.
    Minimum,
    /// item의 min-content contribution입니다.
    MinContent,
    /// item의 max-content contribution입니다.
    MaxContent,
}

/// item의 minimum contribution을 계산할 때 선택한 분기입니다.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GridTrackSizingMinimumContributionSource {
    /// 해석된 preferred size가 contribution 값으로 사용됐습니다.
    PreferredSize {
        /// 명시된 최소 또는 최대 크기가 preferred size를 제한했는지 나타냅니다.
        clamped_by_min_or_max: bool,
        /// fixed max track sizing functions의 span 합입니다.
        fixed_track_sum: Option<f64>,
        /// span 안쪽의 fixed gutter 합입니다.
        fixed_gutter_sum: Option<f64>,
        /// `fixed_track_sum + fixed_gutter_sum`입니다.
        fixed_track_limit: Option<f64>,
    },
    /// sizing keyword에 따라 min-content contribution을 사용했습니다.
    SizingKeywordUsesMinContent,
    /// item의 지정 minimum size가 contribution 값으로 사용됐습니다.
    SpecifiedMinimum,
    /// overflow에서 계산한 item의 automatic minimum이 contribution 값으로 사용됐습니다.
    OverflowAutomaticMinimum,
    /// CSS Grid automatic minimum 분기를 계산했습니다.
    AutomaticMinimum {
        /// item이 minimum sizing function이 `auto`처럼 동작하는 track을 span하는지 나타냅니다.
        spans_auto_min_track: bool,
        /// item이 track을 둘 이상 span하는지 나타냅니다.
        spans_multiple_tracks: bool,
        /// span한 track 중 flexible maximum sizing function이 있는지 나타냅니다.
        spans_flexible_max_track: bool,
        /// content 기반 분기를 선택했는지 나타내며, 아니면 결과는 0입니다.
        content_based: bool,
        /// replaced element의 size suggestion을 고려했는지 나타냅니다.
        is_compressible_replaced: bool,
        /// fixed max track sizing functions의 span 합입니다.
        fixed_track_sum: Option<f64>,
        /// span 안쪽의 fixed gutter 합입니다.
        fixed_gutter_sum: Option<f64>,
        /// `fixed_track_sum + fixed_gutter_sum`입니다.
        fixed_track_limit: Option<f64>,
    },
}

/// Grid 축을 계산하면서 질의한 intrinsic-size contribution 하나입니다.
#[derive(Debug, Clone, PartialEq)]
pub struct GridTrackSizingContributionTrace {
    /// 이 contribution의 sizing input을 제공한 Taffy node입니다.
    pub item_node: NodeId,
    /// intrinsic-size 질의 종류입니다.
    pub kind: GridTrackSizingContributionKind,
    /// 이 pass에서 item이 span한 track 수입니다.
    pub span: u16,
    /// 이 pass에서 item의 span이 flexible track을 가로지르는지 나타냅니다.
    pub crosses_flexible_track: bool,
    /// 외곽 contribution 값(CSS px)입니다.
    pub value: f32,
    /// minimum contribution일 때 있으며 선택된 sizing 분기를 설명합니다.
    pub minimum_source: Option<GridTrackSizingMinimumContributionSource>,
}

/// item minimum contribution 계산 결과의 cache입니다.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct GridTrackSizingMinimumContribution {
    /// 외곽 minimum contribution 값(CSS px)입니다.
    pub value: f32,
    /// minimum contribution을 계산할 때 선택한 규칙입니다.
    pub source: GridTrackSizingMinimumContributionSource,
}

/// 알고리즘의 기록 지점에서 track 하나의 sizing 상태입니다.
#[derive(Debug, Clone, PartialEq)]
pub struct GridTrackSizingTrackTrace {
    /// Taffy 내부 축 vector의 index입니다. gutter 항목은 별도 표시합니다.
    pub internal_index: u16,
    /// 이 항목이 CSS track이 아닌 gutter인지 나타냅니다.
    pub is_gutter: bool,
    /// `auto-fit`에 의해 이 track이 collapse됐는지 나타냅니다.
    pub is_collapsed: bool,
    /// 현재 base size(CSS px)입니다.
    pub base_size: f32,
    /// `None`은 growth limit이 무한대임을 뜻합니다.
    pub growth_limit: Option<f32>,
    /// 이 단계에서 track을 infinitely growable로 표시했는지 나타냅니다.
    pub infinitely_growable: bool,
}

/// Grid track sizing 중 track 상태를 기록한 snapshot 하나입니다.
#[derive(Debug, Clone, PartialEq)]
pub struct GridTrackSizingStageTrace {
    /// 이 snapshot이 나타내는 알고리즘 단계입니다.
    pub stage: GridTrackSizingStageKind,
    /// gutter 항목을 포함한 내부 축 vector의 track 상태입니다.
    pub tracks: Vec<GridTrackSizingTrackTrace>,
}

/// Grid 한 축의 track-sizing 실행 기록입니다. percentage sizing 또는 다른 축의 intrinsic
/// contribution 때문에 재실행하면 추가 pass가 기록될 수 있습니다.
#[derive(Debug, Clone, PartialEq)]
pub struct GridTrackSizingPassTrace {
    /// 이 Grid container에서 실행 순서를 나타내는 0부터 시작하는 번호입니다.
    pub sequence: u16,
    /// 계산 중인 CSS Grid 축입니다.
    pub axis: AbstractAxis,
    /// 이 pass에서 순서대로 기록한 단계 snapshot입니다.
    pub stages: Vec<GridTrackSizingStageTrace>,
    /// 이 pass에서 질의한 item intrinsic-size contribution입니다.
    pub contributions: Vec<GridTrackSizingContributionTrace>,
    /// Fixed-slice provenance captured only by the opt-in C11.4 fixture-test feature.
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    pub fixture_phase: Option<GridTrackSizingFixturePhase>,
    /// The auto-repeat expansion used by the tagged fixture pass.
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    pub fixture_auto_repeat_count: Option<u16>,
    /// The auto-repeat expansion used by this axis, when it contains auto-repeat.
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    pub auto_repeat_count: Option<u16>,
    /// The resolved content-box basis used by percentage track sizing in the tagged pass.
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    pub fixture_percentage_basis: Option<f32>,
}

#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// 고정 cyclic-percentage auto-repeat fixture의 의미 단계입니다.
pub enum GridTrackSizingFixturePhase {
    /// 현재 track-sizing 축이 indefinite인 최초 intrinsic-size pass입니다.
    IntrinsicMaxContent,
    /// 현재 track-sizing 축의 content-box 크기가 definite가 된 뒤의 최종 pass입니다.
    FinalDefinite,
}

#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
#[derive(Debug, Clone, Copy)]
struct GridTrackSizingFixturePassContext {
    phase: Option<GridTrackSizingFixturePhase>,
    fixture_auto_repeat_count: Option<u16>,
    auto_repeat_count: Option<u16>,
}

#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
type GridTrackSizingPassContextOption = Option<GridTrackSizingFixturePassContext>;

#[cfg(not(feature = "c11-4-grid-track-sizing-fixture-test"))]
type GridTrackSizingPassContextOption = ();

fn track_sizing_pass_context(
    enabled: bool,
    final_definite: bool,
    auto_repeat_count: u16,
) -> GridTrackSizingPassContextOption {
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    {
        if !enabled && auto_repeat_count == 0 {
            return None;
        }
        Some(GridTrackSizingFixturePassContext {
            phase: enabled.then_some(if final_definite {
                GridTrackSizingFixturePhase::FinalDefinite
            } else {
                GridTrackSizingFixturePhase::IntrinsicMaxContent
            }),
            fixture_auto_repeat_count: enabled.then_some(auto_repeat_count),
            auto_repeat_count: (auto_repeat_count > 0).then_some(auto_repeat_count),
        })
    }
    #[cfg(not(feature = "c11-4-grid-track-sizing-fixture-test"))]
    {
        let _ = (enabled, final_definite, auto_repeat_count);
    }
}

/// 저수준 Grid layout 알고리즘이 opt-in으로 내보내는 trace입니다.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GridTrackSizingTrace {
    /// Grid 알고리즘이 실행한 순서대로 저장한 pass입니다.
    pub passes: Vec<GridTrackSizingPassTrace>,
    /// trace buffer 예약 실패 또는 제한된 trace 예산 초과 시 설정합니다.
    pub failure: Option<GridTrackSizingTraceFailure>,
    /// 현재 기록을 받는 pass의 index입니다.
    current_pass: Option<usize>,
    /// 전체 pass에 이미 저장된 track 상태 수입니다.
    total_track_states: usize,
    /// 전체 pass에 이미 저장된 item contribution 수입니다.
    total_contributions: usize,
}

/// opt-in track-sizing trace를 완성하지 못한 이유입니다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GridTrackSizingTraceFailure {
    /// 실패 가능성을 처리한 trace buffer 예약이 실패했습니다.
    Allocation,
    /// 제한된 trace 예산을 초과했습니다.
    TraceLimitExceeded,
}

impl GridTrackSizingTrace {
    /// Grid container 하나에서 기록할 track 상태의 최대 수입니다.
    const MAX_TRACK_STATES: usize = 100_000;
    /// Grid container 하나에서 기록할 item contribution의 최대 수입니다.
    const MAX_CONTRIBUTIONS: usize = 100_000;

    /// 새 축 sizing 실행을 시작합니다.
    fn begin_pass(
        &mut self,
        axis: AbstractAxis,
        fixture_context: GridTrackSizingPassContextOption,
        percentage_basis: Option<f32>,
    ) {
        if self.failure.is_some() || self.passes.try_reserve(1).is_err() {
            self.failure = Some(GridTrackSizingTraceFailure::Allocation);
            self.current_pass = None;
            return;
        }
        let Ok(sequence) = u16::try_from(self.passes.len()) else {
            self.failure = Some(GridTrackSizingTraceFailure::TraceLimitExceeded);
            self.current_pass = None;
            return;
        };
        self.passes.push(GridTrackSizingPassTrace {
            sequence,
            axis,
            stages: Vec::new(),
            contributions: Vec::new(),
            #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
            fixture_phase: fixture_context.and_then(|context| context.phase),
            #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
            fixture_auto_repeat_count: fixture_context
                .and_then(|context| context.fixture_auto_repeat_count),
            #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
            auto_repeat_count: fixture_context.and_then(|context| context.auto_repeat_count),
            #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
            fixture_percentage_basis: fixture_context.and(percentage_basis),
        });
        self.current_pass = Some(self.passes.len() - 1);
    }

    /// 현재 pass의 track 상태 snapshot을 저장합니다.
    fn record_stage(&mut self, stage: GridTrackSizingStageKind, tracks: &[GridTrack]) {
        if self.failure.is_some() {
            return;
        }
        let Some(pass_index) = self.current_pass else {
            self.failure = Some(GridTrackSizingTraceFailure::TraceLimitExceeded);
            return;
        };

        let Some(total_track_states) = self.total_track_states.checked_add(tracks.len()) else {
            self.failure = Some(GridTrackSizingTraceFailure::TraceLimitExceeded);
            return;
        };
        if total_track_states > Self::MAX_TRACK_STATES {
            self.failure = Some(GridTrackSizingTraceFailure::TraceLimitExceeded);
            return;
        }

        let mut track_states = Vec::new();
        if track_states.try_reserve_exact(tracks.len()).is_err() {
            self.failure = Some(GridTrackSizingTraceFailure::Allocation);
            return;
        }
        for (index, track) in tracks.iter().enumerate() {
            let Ok(internal_index) = u16::try_from(index) else {
                self.failure = Some(GridTrackSizingTraceFailure::TraceLimitExceeded);
                return;
            };
            track_states.push(GridTrackSizingTrackTrace {
                internal_index,
                is_gutter: track.kind == GridTrackKind::Gutter,
                is_collapsed: track.is_collapsed,
                base_size: track.base_size,
                growth_limit: track.growth_limit.is_finite().then_some(track.growth_limit),
                infinitely_growable: track.infinitely_growable,
            });
        }

        let pass = &mut self.passes[pass_index];
        if pass.stages.try_reserve(1).is_err() {
            self.failure = Some(GridTrackSizingTraceFailure::Allocation);
            return;
        }
        pass.stages.push(GridTrackSizingStageTrace {
            stage,
            tracks: track_states,
        });
        self.total_track_states = total_track_states;
    }

    /// 현재 pass의 intrinsic-size 질의를 저장합니다.
    fn record_contribution(
        &mut self,
        item_node: NodeId,
        kind: GridTrackSizingContributionKind,
        span: u16,
        crosses_flexible_track: bool,
        value: f32,
        minimum_source: Option<GridTrackSizingMinimumContributionSource>,
    ) {
        if self.failure.is_some() {
            return;
        }
        let Some(pass_index) = self.current_pass else {
            self.failure = Some(GridTrackSizingTraceFailure::TraceLimitExceeded);
            return;
        };
        let Some(total_contributions) = self.total_contributions.checked_add(1) else {
            self.failure = Some(GridTrackSizingTraceFailure::TraceLimitExceeded);
            return;
        };
        if total_contributions > Self::MAX_CONTRIBUTIONS {
            self.failure = Some(GridTrackSizingTraceFailure::TraceLimitExceeded);
            return;
        }

        let pass = &mut self.passes[pass_index];
        if pass.contributions.try_reserve(1).is_err() {
            self.failure = Some(GridTrackSizingTraceFailure::Allocation);
            return;
        }
        pass.contributions.push(GridTrackSizingContributionTrace {
            item_node,
            kind,
            span,
            crosses_flexible_track,
            value,
            minimum_source,
        });
        self.total_contributions = total_contributions;
    }
}

/// Information from the computation of grid
#[derive(Debug, Clone, PartialEq)]
pub struct DetailedGridInfo<S: CheapCloneStr = DefaultCheapStr> {
    /// <https://drafts.csswg.org/css-grid-1/#grid-row>
    pub rows: DetailedGridTracksInfo<S>,
    /// <https://drafts.csswg.org/css-grid-1/#grid-column>
    pub columns: DetailedGridTracksInfo<S>,
    /// <https://drafts.csswg.org/css-grid-1/#grid-items>
    pub items: Vec<DetailedGridItemsInfo>,
    /// Grid container style에서 track-sizing 진단을 opt-in한 경우에만 존재합니다.
    pub track_sizing_trace: Option<GridTrackSizingTrace>,
    /// Grid area edge lookup used to resolve the grid placements of absolutely positioned children
    areas: GridAreasMap<S>,
}

impl<S: CheapCloneStr> DetailedGridTracksInfo<S> {
    /// Resolve an absolute placement in this axis to physical start and end coordinates
    fn resolve_absolute_grid_axis(
        &self,
        placement: Line<GridPlacement<S>>,
        areas: &GridAreasMap<S>,
        axis: GridAreaAxis,
        padding_start: f32,
        padding_end: f32,
        is_reversed: bool,
    ) -> Line<f32> {
        let track_counts = TrackCounts {
            negative_implicit: self.negative_implicit_tracks,
            explicit: self.explicit_tracks,
            positive_implicit: self.positive_implicit_tracks,
        };
        let min_line = -(track_counts.negative_implicit as i16);
        let max_line = (track_counts.explicit + track_counts.positive_implicit) as i16;
        // Resolve the placement to a pair of (sorted) lines first, and only then treat lines
        // that fall outside the grid as `auto`. A placement whose lines end up swapped (e.g.
        // `grid-column: 3 / 1`, or a non-existent named line which resolves past the end of the
        // explicit grid) is normalized before the out-of-grid check, so e.g. `foo / 3` on a
        // 2-column grid resolves to the area between line 3 and the end padding edge.
        let placement = self
            .line_names
            .resolve_line_names(&placement, areas, axis, self.explicit_tracks)
            .into_origin_zero(self.explicit_tracks)
            .resolve_absolutely_positioned_grid_tracks()
            .map(|line| line.filter(|line| line.0 >= min_line && line.0 <= max_line))
            .map(|line| {
                line.and_then(|line| {
                    line.try_into_track_vec_index(track_counts)
                        .map(|index| index / 2)
                })
            });
        let start_position = placement
            .start
            .and_then(|line| {
                (line < self.positions.len())
                    .then(|| self.absolute_track_edge(line, true, is_reversed))
                    .or_else(|| {
                        self.positions
                            .last()
                            .map(|track| if is_reversed { track.start } else { track.end })
                    })
                    .or(self.empty_axis_line)
            })
            .unwrap_or(if is_reversed {
                padding_end
            } else {
                padding_start
            });
        let end_position = placement
            .end
            .and_then(|line| {
                line.checked_sub(1)
                    .filter(|&line| line < self.positions.len())
                    .map(|line| self.absolute_track_edge(line, false, is_reversed))
                    .or_else(|| {
                        self.positions.first().map(|track| {
                            if is_reversed {
                                track.end
                            } else {
                                track.start
                            }
                        })
                    })
                    .or(self.empty_axis_line)
            })
            .unwrap_or(if is_reversed {
                padding_start
            } else {
                padding_end
            });

        // An area whose lines all fall within a collapsed run is zero-sized and anchored at its
        // logical start edge (as in Chrome; Gecko anchors it before the shared gutter instead).
        if is_reversed {
            Line {
                start: f32_min(start_position, end_position),
                end: start_position,
            }
        } else {
            Line {
                start: start_position,
                end: f32_max(start_position, end_position),
            }
        }
    }

    /// Resolve a track edge, excluding gutters that overlap across a collapsed track run.
    fn absolute_track_edge(&self, index: usize, is_start: bool, is_reversed: bool) -> f32 {
        let range_index = self
            .collapsed_tracks
            .partition_point(|range| range.end <= index);
        let range = self
            .collapsed_tracks
            .get(range_index)
            .filter(|range| range.contains(&index));
        let track = range
            .and_then(|range| {
                let adjacent = if is_start {
                    Some(range.end)
                } else {
                    range.start.checked_sub(1)
                };
                adjacent.and_then(|index| self.positions.get(index))
            })
            .unwrap_or(&self.positions[index]);
        // Collapsed gutters overlap: a start edge follows the shared gutter, while an end
        // edge precedes it.
        if is_start != is_reversed {
            track.start
        } else {
            track.end
        }
    }
}

impl<S: CheapCloneStr> DetailedGridInfo<S> {
    /// Write the used row track sizes and line names to the passed writer in the resolved value
    /// format of the `grid-template-rows` property
    /// (see <https://www.w3.org/TR/css-grid-1/#resolved-track-list>)
    /// Track sizes are divided by `zoom` (the container's effective CSS `zoom`, or `1.0`) to give unzoomed px.
    pub fn write_grid_template_rows(
        &self,
        out: &mut impl core::fmt::Write,
        zoom: f32,
    ) -> core::fmt::Result {
        self.rows.write_track_list(out, zoom)
    }

    /// Write the used column track sizes and line names to the passed writer in the resolved value
    /// format of the `grid-template-columns` property
    /// (see <https://www.w3.org/TR/css-grid-1/#resolved-track-list>)
    /// Track sizes are divided by `zoom` (the container's effective CSS `zoom`, or `1.0`) to give unzoomed px.
    pub fn write_grid_template_columns(
        &self,
        out: &mut impl core::fmt::Write,
        zoom: f32,
    ) -> core::fmt::Result {
        self.columns.write_track_list(out, zoom)
    }

    /// Serialize the used row track sizes and line names in the resolved value format of the
    /// `grid-template-rows` property (see <https://www.w3.org/TR/css-grid-1/#resolved-track-list>)
    /// Track sizes are divided by `zoom` (the container's effective CSS `zoom`, or `1.0`) to give unzoomed px.
    pub fn grid_template_rows(&self, zoom: f32) -> String {
        self.rows.to_track_list_string(zoom)
    }

    /// Serialize the used column track sizes and line names in the resolved value format of the
    /// `grid-template-columns` property (see <https://www.w3.org/TR/css-grid-1/#resolved-track-list>)
    /// Track sizes are divided by `zoom` (the container's effective CSS `zoom`, or `1.0`) to give unzoomed px.
    pub fn grid_template_columns(&self, zoom: f32) -> String {
        self.columns.to_track_list_string(zoom)
    }

    /// Resolve the physical grid area for an absolutely positioned box from its grid placement.
    /// The padding box and returned area use coordinates relative to the grid container's border box.
    pub fn resolve_absolute_grid_area(
        &self,
        grid_row: Line<GridPlacement<S>>,
        grid_column: Line<GridPlacement<S>>,
        direction: Direction,
        padding_box: Rect<f32>,
    ) -> Rect<f32> {
        let columns = self.columns.resolve_absolute_grid_axis(
            grid_column,
            &self.areas,
            GridAreaAxis::Column,
            padding_box.left,
            padding_box.right,
            direction.is_rtl(),
        );
        let rows = self.rows.resolve_absolute_grid_axis(
            grid_row,
            &self.areas,
            GridAreaAxis::Row,
            padding_box.top,
            padding_box.bottom,
            false,
        );
        Rect {
            left: columns.start,
            right: columns.end,
            top: rows.start,
            bottom: rows.end,
        }
    }

    /// Compute the location and size of the grid area occupied by the item at `item_index` (an
    /// index into [`DetailedGridInfo::items`]), relative to the grid container's border box.
    ///
    /// The edges resolve to the edges of the tracks bounding the item's grid area (a start line
    /// resolves to the start of the track that follows it and an end line to the end of the track
    /// that precedes it), so the area excludes any gutter or content-alignment spacing around it.
    ///
    /// Returns `None` if `item_index` is out of bounds.
    pub fn item_grid_area(&self, item_index: usize) -> Option<(Point<f32>, Size<f32>)> {
        let item = self.items.get(item_index)?;
        let start_col = self.columns.positions[item.column_start as usize - 1];
        let end_col = self.columns.positions[item.column_end as usize - 2];
        let left = f32_min(start_col.start, end_col.start);
        let right = f32_max(start_col.end, end_col.end);
        let top = self.rows.positions[item.row_start as usize - 1].start;
        let bottom = self.rows.positions[item.row_end as usize - 2].end;
        Some((
            Point { x: left, y: top },
            Size {
                width: right - left,
                height: bottom - top,
            },
        ))
    }
}

/// Information from the computation of grids tracks
#[derive(Debug, Clone, PartialEq)]
pub struct DetailedGridTracksInfo<S: CheapCloneStr = DefaultCheapStr> {
    /// Number of leading implicit grid tracks
    pub negative_implicit_tracks: u16,
    /// Number of explicit grid tracks
    pub explicit_tracks: u16,
    /// Number of trailing implicit grid tracks
    pub positive_implicit_tracks: u16,

    /// The start and end position of each track relative to the grid container's border box.
    /// These positions account for the container's border and padding, the `gap` property,
    /// content alignment (`align-content`/`justify-content`), and collapsed tracks.
    pub positions: Vec<Line<f32>>,

    /// Sorted, disjoint ranges of collapsed `auto-fit` tracks (indices into `positions`), whose
    /// adjacent gutters overlap when resolving absolute grid-area edges. Empty (and never
    /// allocated) unless a track collapsed.
    pub collapsed_tracks: Vec<Range<usize>>,

    /// The position of the axis' single grid line relative to the grid container's border box
    /// when the axis has no tracks (an empty grid still contains one grid line in each axis,
    /// positioned by content alignment). `None` when the axis has tracks.
    pub empty_axis_line: Option<f32>,

    /// The names of each *explicit* grid line. Stored line `i` (0-indexed) bounds the start of
    /// explicit track `i`; use [`DetailedGridTracksInfo::names_for_line`] or
    /// [`DetailedGridTracksInfo::iter_line_names`] for indices relative to the full grid
    /// (including implicit tracks). Empty if the grid has no named lines.
    pub line_names: GridLineNames<S>,
}

impl<S: CheapCloneStr> DetailedGridTracksInfo<S> {
    /// Get the start and end position of each track relative to the grid container's border box,
    /// along with the index ranges of any runs of collapsed `auto-fit` tracks
    fn positions_from_grid_track_layout(
        grid_tracks: &[GridTrack],
    ) -> (Vec<Line<f32>>, Vec<Range<usize>>) {
        let mut positions = Vec::with_capacity(grid_tracks.len() / 2);
        let mut collapsed_tracks: Vec<Range<usize>> = Vec::new();
        for track in grid_tracks
            .iter()
            .filter(|track| track.kind == GridTrackKind::Track)
        {
            if track.is_collapsed {
                let index = positions.len();
                match collapsed_tracks.last_mut() {
                    Some(range) if range.end == index => range.end += 1,
                    _ => collapsed_tracks.push(index..index + 1),
                }
            }
            positions.push(Line {
                start: track.offset,
                end: track.offset + track.base_size,
            });
        }
        (positions, collapsed_tracks)
    }

    /// Construct DetailedGridTracksInfo from TrackCounts and GridTracks
    fn from_grid_tracks_and_track_count(
        track_count: TrackCounts,
        grid_tracks: Vec<GridTrack>,
        line_names: GridLineNames<S>,
    ) -> Self {
        let (positions, collapsed_tracks) =
            DetailedGridTracksInfo::<S>::positions_from_grid_track_layout(&grid_tracks);
        // An axis with no tracks consists of a single gutter whose offset is where the axis'
        // single grid line was positioned by content alignment
        let empty_axis_line = if positions.is_empty() {
            grid_tracks.first().map(|track| track.offset)
        } else {
            None
        };
        DetailedGridTracksInfo {
            negative_implicit_tracks: track_count.negative_implicit,
            explicit_tracks: track_count.explicit,
            positive_implicit_tracks: track_count.positive_implicit,
            positions,
            collapsed_tracks,
            empty_axis_line,
            line_names,
        }
    }

    /// The names of the grid line with the passed 0-indexed line index, where line `i` bounds
    /// the start of track `i` of the full grid (including implicit tracks).
    /// Returns an empty slice if the line has no names or the index is out of range.
    pub fn names_for_line(&self, line_index: usize) -> &[S] {
        match line_index.checked_sub(self.negative_implicit_tracks as usize) {
            Some(stored_index) => self.line_names.line(stored_index),
            None => &[],
        }
    }

    /// Iterate over the name group (`&[S]`) of each grid line of the full grid (including
    /// implicit tracks) in line order, yielding empty groups for unnamed (implicit) lines.
    /// Yields nothing if the grid has no named lines.
    pub fn iter_line_names(&self) -> GridLineNamesIter<'_, S> {
        if self.line_names.is_empty() {
            return self.line_names.iter();
        }
        let total_line_count = self.positions.len() + 1;
        let leading_empty = self.negative_implicit_tracks as usize;
        let trailing_empty =
            total_line_count.saturating_sub(leading_empty + self.line_names.line_count());
        self.line_names.iter_padded(leading_empty, trailing_empty)
    }

    /// Write the used track sizes and line names of this axis to the passed writer in the
    /// resolved value format of the `grid-template-rows`/`grid-template-columns` properties
    /// (see <https://www.w3.org/TR/css-grid-1/#resolved-track-list>)
    /// Track sizes are divided by `zoom` (the container's effective CSS `zoom`, or `1.0`) to give unzoomed px.
    pub fn write_track_list(
        &self,
        out: &mut impl core::fmt::Write,
        zoom: f32,
    ) -> core::fmt::Result {
        /// Write a bracketed line name group (e.g. `[foo bar]`)
        fn write_line_names<S: CheapCloneStr>(
            out: &mut impl core::fmt::Write,
            names: &[S],
        ) -> core::fmt::Result {
            out.write_char('[')?;
            for (i, name) in names.iter().enumerate() {
                if i != 0 {
                    out.write_char(' ')?;
                }
                out.write_str(name.as_ref())?;
            }
            out.write_char(']')
        }

        if self.positions.is_empty() {
            return out.write_str("none");
        }

        let mut needs_space = false;
        for (track_index, position) in self.positions.iter().enumerate() {
            let names = self.names_for_line(track_index);
            if !names.is_empty() {
                if needs_space {
                    out.write_char(' ')?;
                }
                write_line_names(out, names)?;
                needs_space = true;
            }
            if needs_space {
                out.write_char(' ')?;
            }
            write!(out, "{}px", (position.end - position.start) / zoom)?;
            needs_space = true;
        }
        let trailing_names = self.names_for_line(self.positions.len());
        if !trailing_names.is_empty() {
            out.write_char(' ')?;
            write_line_names(out, trailing_names)?;
        }
        Ok(())
    }

    /// Serialize the used track sizes and line names of this axis in the resolved value format of
    /// the `grid-template-rows`/`grid-template-columns` properties
    /// (see <https://www.w3.org/TR/css-grid-1/#resolved-track-list>)
    /// Track sizes are divided by `zoom` (the container's effective CSS `zoom`, or `1.0`) to give unzoomed px.
    pub fn to_track_list_string(&self, zoom: f32) -> String {
        let mut out = String::new();
        self.write_track_list(&mut out, zoom)
            .expect("writing to a String cannot fail");
        out
    }
}

/// Grid area information from the placement algorithm
///
/// The values is 1-indexed grid line numbers bounding the area.
/// This matches the Chrome and Firefox's format as of 2nd Jan 2024.
#[derive(Debug, Clone, PartialEq)]
pub struct DetailedGridItemsInfo {
    /// row-start with 1-indexed grid line numbers
    pub row_start: u16,
    /// row-end with 1-indexed grid line numbers
    pub row_end: u16,
    /// column-start with 1-indexed grid line numbers
    pub column_start: u16,
    /// column-end with 1-indexed grid line numbers
    pub column_end: u16,
    /// 기준선 정렬 대신 시작이나 끝에 둔 항목이다.
    pub uses_baseline_fallback: bool,
}

/// Grid area information from the placement algorithm
impl DetailedGridItemsInfo {
    /// Construct from GridItems
    #[inline(always)]
    fn from_grid_item(grid_item: &GridItem) -> Self {
        /// Conversion from the indexes of Vec<GridTrack> into 1-indexed grid line numbers. See [`GridItem::row_indexes`] or [`GridItem::column_indexes`]
        #[inline(always)]
        fn to_one_indexed_grid_line(grid_track_index: u16) -> u16 {
            grid_track_index / 2 + 1
        }

        DetailedGridItemsInfo {
            row_start: to_one_indexed_grid_line(grid_item.row_indexes.start),
            row_end: to_one_indexed_grid_line(grid_item.row_indexes.end),
            column_start: to_one_indexed_grid_line(grid_item.column_indexes.start),
            column_end: to_one_indexed_grid_line(grid_item.column_indexes.end),
            uses_baseline_fallback: grid_item.uses_baseline_fallback,
        }
    }
}
