//! Contains GridItem used to represent a single grid item during layout
use super::{
    image_stretch_axes, keep_stretched_axes, maybe_apply_aspect_ratio_to_min_max_constraints,
    maybe_apply_aspect_ratio_with_box_sizing, GridTrack,
};
use crate::compute::common::preferred_ratio::{RatioBox, RatioGridItem, StretchKind};
use crate::compute::common::sizing_keyword::{resolve_sizing_keyword, SizingKeywordResolution};
use crate::compute::grid::OriginZeroLine;
use crate::compute::grid::{
    GridTrackKind, GridTrackSizingMinimumContribution, GridTrackSizingMinimumContributionSource,
};
use crate::geometry::AbstractAxis;
use crate::geometry::{Line, Point, Rect, Size};
use crate::style::{
    AlignItems, AlignSelf, AvailableSpace, Dimension, LengthPercentageAuto, Overflow,
    PreferredRatio,
};
use crate::tree::{LayoutPartialTree, LayoutPartialTreeExt, NodeId, OofCandidates, SizingMode};
use crate::util::sys::f32_max;
use crate::util::{MaybeMath, MaybeResolve, ResolveOrZero};
use crate::{AlignItemsKeyword, BoxSizing, GridItemStyle, LengthPercentage};
use core::ops::Range;

#[derive(Debug, Clone, Copy)]
pub(super) struct FixedAreaLimit {
    track_sum: f64,
    gutter_sum: f64,
}

impl FixedAreaLimit {
    fn total(self) -> f64 {
        self.track_sum + self.gutter_sum
    }

    fn as_f32_limit(self) -> Option<f32> {
        let total = self.total();
        (total <= f32::MAX as f64).then_some(total as f32)
    }
}

/// The known_dimensions computed for a grid item for a given grid area size
#[derive(Debug, Clone, Copy)]
pub(in super::super) struct KnownDimensionsCacheEntry {
    /// The grid area size that `known_dimensions` was computed for
    grid_area_size: Size<Option<f32>>,
    /// The cached known_dimensions
    known_dimensions: Size<Option<f32>>,
}

/// Represents a single grid item
#[derive(Debug)]
pub(in super::super) struct GridItem {
    /// The id of the node that this item represents
    pub node: NodeId,

    /// The index of the item in the children array
    pub source_order: u16,

    /// The item's definite row-start and row-end, as resolved by the placement algorithm
    /// (in origin-zero coordinates). Set by the placement algorithm.
    pub row: Line<OriginZeroLine>,
    /// The items definite column-start and column-end, as resolved by the placement algorithm
    /// (in origin-zero coordinates). Set by the placement algorithm.
    pub column: Line<OriginZeroLine>,

    /// Is it a compressible replaced element?
    /// https://drafts.csswg.org/css-sizing-3/#min-content-zero
    pub is_compressible_replaced: bool,
    /// Whether the item is a replaced element. Such items are not stretched by `normal` alignment.
    pub is_replaced: bool,
    /// The item's overflow style
    pub overflow: Point<Overflow>,
    /// The item's box_sizing style
    pub box_sizing: BoxSizing,
    /// The item's size style
    pub size: Size<Dimension>,
    /// The item's min_size style
    pub min_size: Size<LengthPercentageAuto>,
    /// The item's max_size style
    pub max_size: Size<LengthPercentageAuto>,
    /// The item's aspect_ratio style
    pub aspect_ratio: Option<f32>,
    /// 교체 요소가 아닌 항목의 선호 비율
    pub preferred_ratio: Option<PreferredRatio>,
    /// The item's padding style
    pub padding: Rect<LengthPercentage>,
    /// The item's border style
    pub border: Rect<LengthPercentage>,
    /// The item's margin style
    pub margin: Rect<LengthPercentageAuto>,
    /// The item's align_self property, or the parent's align_items property if it is `None`
    pub align_self: AlignSelf,
    /// The item's justify_self property, or the parent's justify_items property if it is `None`
    pub justify_self: AlignSelf,
    /// The first horizontal baseline distance reported by this item to its parent Grid.
    pub baseline: Option<f32>,
    /// The selected horizontal baseline distance used for this item's Grid baseline-sharing group.
    pub baseline_alignment: Option<f32>,
    /// Shim for baseline alignment, applied to the start margin for first-baseline groups and the
    /// end margin for last-baseline groups.
    pub baseline_shim: f32,
    /// 행 크기에 따라 높이가 달라지고 기준선도 없어 기준선 정렬 대신 시작이나 끝에 둔 항목이다.
    pub uses_baseline_fallback: bool,

    /// The item's definite row-start and row-end (same as `row` field, except in a different coordinate system)
    /// (as indexes into the Vec<GridTrack> stored in a grid's AbstractAxisTracks)
    pub row_indexes: Line<u16>,
    /// The items definite column-start and column-end (same as `column` field, except in a different coordinate system)
    /// (as indexes into the Vec<GridTrack> stored in a grid's AbstractAxisTracks)
    pub column_indexes: Line<u16>,

    /// Whether the item crosses a flexible row
    pub crosses_flexible_row: bool,
    /// Whether the item crosses a flexible column
    pub crosses_flexible_column: bool,
    /// Whether the item crosses a intrinsic row
    pub crosses_intrinsic_row: bool,
    /// Whether the item crosses a intrinsic column
    pub crosses_intrinsic_column: bool,
    /// 열을 처음 계산할 때 높이를 모르는 행에 놓이는지 나타낸다.
    pub crosses_indefinite_row: bool,
    /// 열을 처음 계산할 때 쓴 영역의 높이. 행의 최대 크기를 모르면 비어 있다.
    pub first_area_height: Option<f32>,
    /// 행의 높이가 정해진 뒤 비율 때문에 너비가 달라질 수 있는 항목이다.
    pub width_depends_on_row: bool,

    // Caches for intrinsic size computation. These caches are only valid for a single run of the track-sizing algorithm.
    /// Cache for the known_dimensions input to intrinsic sizing computation
    pub grid_area_size_cache: Option<Size<Option<f32>>>,
    /// Cache for the known_dimensions passed to the child when computing its intrinsic contributions, stored along with
    /// the grid area size it was computed for. Must be cleared whenever `baseline_shim` changes.
    pub known_dimensions_cache: Option<KnownDimensionsCacheEntry>,
    /// Cache for the min-content size
    pub min_content_contribution_cache: Size<Option<f32>>,
    /// Cache for the minimum contribution
    pub minimum_contribution_cache: Size<Option<GridTrackSizingMinimumContribution>>,
    /// Cache for the max-content size
    pub max_content_contribution_cache: Size<Option<f32>>,

    /// Final y position. Used to compute baseline alignment for the container.
    pub y_position: f32,
    /// Final height. Used to compute baseline alignment for the container.
    pub height: f32,

    /// Out-of-flow candidates bubbled out of this item's subtree (anchors relative to the
    /// container's border box)
    pub oof_candidates: OofCandidates,
}

impl GridItem {
    /// Create a new item from its style. Its placement (`row`/`column`) is filled in by the placement algorithm.
    pub fn new_with_style_and_order<S: GridItemStyle>(
        node: NodeId,
        style: S,
        parent_align_items: AlignItems,
        parent_justify_items: AlignItems,
        source_order: u16,
    ) -> Self {
        const UNPLACED: Line<OriginZeroLine> = Line {
            start: OriginZeroLine(0),
            end: OriginZeroLine(0),
        };
        GridItem {
            node,
            source_order,
            row: UNPLACED,
            column: UNPLACED,
            is_compressible_replaced: style.is_compressible_replaced(),
            is_replaced: style.is_replaced(),
            overflow: style.overflow(),
            box_sizing: style.box_sizing(),
            size: style.size(),
            min_size: style.min_size(),
            max_size: style.max_size(),
            aspect_ratio: style.aspect_ratio(),
            preferred_ratio: style.preferred_ratio(),
            padding: style.padding(),
            border: style.border(),
            margin: style.margin(),
            align_self: style.align_self().unwrap_or(parent_align_items),
            justify_self: style.justify_self().unwrap_or(parent_justify_items),
            baseline: None,
            baseline_alignment: None,
            baseline_shim: 0.0,
            uses_baseline_fallback: false,
            row_indexes: Line { start: 0, end: 0 }, // Properly initialised later
            column_indexes: Line { start: 0, end: 0 }, // Properly initialised later
            crosses_flexible_row: false,            // Properly initialised later
            crosses_flexible_column: false,         // Properly initialised later
            crosses_intrinsic_row: false,           // Properly initialised later
            crosses_intrinsic_column: false,        // Properly initialised later
            crosses_indefinite_row: false,          // Properly initialised later
            first_area_height: None,                // Properly initialised later
            width_depends_on_row: false,            // Properly initialised later
            grid_area_size_cache: None,
            min_content_contribution_cache: Size::NONE,
            max_content_contribution_cache: Size::NONE,
            known_dimensions_cache: None,
            minimum_contribution_cache: Size {
                width: None,
                height: None,
            },
            y_position: 0.0,
            height: 0.0,
            oof_candidates: OofCandidates::NONE,
        }
    }

    /// Whether the item has an auto margin in the block axis
    #[inline(always)]
    pub fn has_auto_block_margin(&self) -> bool {
        self.margin.top.is_auto() || self.margin.bottom.is_auto()
    }

    /// 항목의 높이가 내용으로 정하는 행의 크기에 달려 있는지 돌려준다. 기준선 정렬은 행의 크기를
    /// 바꾸므로 서로를 기다리게 된다. 이런 항목에 자체 기준선이 없으면 대체 정렬을 쓴다.
    /// <https://drafts.csswg.org/css-grid-2/#row-align>
    ///
    /// 명세는 기준선이 있는 항목도 빼지만 Chrome은 글자나 안쪽 기준선이 있으면 그대로 맞춘다.
    #[inline(always)]
    pub fn has_cyclic_block_size_dependency(&self) -> bool {
        (self.size.height.0.uses_percentage()
            || self.min_size.height.0.uses_percentage()
            || self.max_size.height.0.uses_percentage())
            && (self.crosses_intrinsic_row || self.crosses_flexible_row)
    }

    /// Returns true if the item participates in baseline alignment: it has `align-self: baseline`
    /// and neither of its block-axis margins are `auto`.
    /// See <https://www.w3.org/TR/css-align-3/#baseline-align-self>
    #[inline(always)]
    pub fn participates_in_baseline_alignment(&self) -> bool {
        matches!(
            self.align_self.keyword,
            AlignItemsKeyword::Baseline | AlignItemsKeyword::LastBaseline
        ) && !self.has_auto_block_margin()
            && !self.uses_baseline_fallback
    }

    /// This item's placement in the specified axis in OriginZero coordinates
    pub fn placement(&self, axis: AbstractAxis) -> Line<OriginZeroLine> {
        match axis {
            AbstractAxis::Block => self.row,
            AbstractAxis::Inline => self.column,
        }
    }

    /// This item's placement in the specified axis as GridTrackVec indices
    pub fn placement_indexes(&self, axis: AbstractAxis) -> Line<u16> {
        match axis {
            AbstractAxis::Block => self.row_indexes,
            AbstractAxis::Inline => self.column_indexes,
        }
    }

    /// Returns a range which can be used as an index into the GridTrackVec in the specified axis
    /// which will produce a sub-slice of covering all the tracks and lines that this item spans
    /// excluding the lines that bound it.
    pub fn track_range_excluding_lines(&self, axis: AbstractAxis) -> Range<usize> {
        let indexes = self.placement_indexes(axis);
        (indexes.start as usize + 1)..(indexes.end as usize)
    }

    /// Whether any track spanned by this item in the specified axis satisfies `predicate`
    pub fn spans_track_matching(
        &self,
        axis: AbstractAxis,
        axis_tracks: &[GridTrack],
        predicate: impl Fn(&GridTrack) -> bool,
    ) -> bool {
        axis_tracks[self.track_range_excluding_lines(axis)]
            .iter()
            .any(predicate)
    }

    /// Returns the number of tracks that this item spans in the specified axis
    pub fn span(&self, axis: AbstractAxis) -> u16 {
        match axis {
            AbstractAxis::Block => self.row.span(),
            AbstractAxis::Inline => self.column.span(),
        }
    }

    /// Returns the pre-computed value indicating whether the grid item crosses a flexible track in
    /// the specified axis
    pub fn crosses_flexible_track(&self, axis: AbstractAxis) -> bool {
        match axis {
            AbstractAxis::Inline => self.crosses_flexible_column,
            AbstractAxis::Block => self.crosses_flexible_row,
        }
    }

    /// Returns the pre-computed value indicating whether the grid item crosses an intrinsic track in
    /// the specified axis
    pub fn crosses_intrinsic_track(&self, axis: AbstractAxis) -> bool {
        match axis {
            AbstractAxis::Inline => self.crosses_intrinsic_column,
            AbstractAxis::Block => self.crosses_intrinsic_row,
        }
    }

    /// Returns the definite maximum sizing-function sum and internal gutter sum for this span.
    /// The span range already includes internal gutter entries, so callers must not add them again.
    /// Used for the preferred-size suggestion, automatic minimum, and transferred-size input clamps.
    pub(super) fn spanned_fixed_track_limit(
        &self,
        axis: AbstractAxis,
        axis_tracks: &[GridTrack],
        axis_parent_size: Option<f32>,
        resolve_calc_value: &dyn Fn(*const (), f32) -> f32,
    ) -> Option<FixedAreaLimit> {
        let spanned_tracks = &axis_tracks[self.track_range_excluding_lines(axis)];
        let mut limit = FixedAreaLimit {
            track_sum: 0.0,
            gutter_sum: 0.0,
        };
        for track in spanned_tracks {
            let value = track
                .max_track_sizing_function
                .definite_value(axis_parent_size, resolve_calc_value);
            // 기준을 모르는 백분율 간격은 0이다. 간격 때문에 고정 상한이 사라지지 않는다.
            let value = match track.kind {
                GridTrackKind::Track => value?,
                GridTrackKind::Gutter => value.unwrap_or(0.0),
            };
            if !value.is_finite() {
                return None;
            }
            match track.kind {
                GridTrackKind::Track => limit.track_sum += value as f64,
                GridTrackKind::Gutter => limit.gutter_sum += value as f64,
            }
        }
        Some(limit)
    }

    /// Retrieve the known_dimensions for the given grid area size from the cache or compute them.
    /// The min-content and max-content contributions of an item are both computed from the same known_dimensions.
    #[inline(always)]
    fn known_dimensions_cached(
        &mut self,
        tree: &mut impl LayoutPartialTree,
        grid_area_size: Size<Option<f32>>,
    ) -> Size<Option<f32>> {
        if let Some(entry) = self.known_dimensions_cache {
            if entry.grid_area_size == grid_area_size {
                return entry.known_dimensions;
            }
        }
        let known_dimensions = self.known_dimensions(tree, grid_area_size);
        self.known_dimensions_cache = Some(KnownDimensionsCacheEntry {
            grid_area_size,
            known_dimensions,
        });
        known_dimensions
    }

    /// 높이를 잴 때 쓸 크기를 돌려준다. 너비가 `max-content` 같은 크기 키워드이면 그 너비를 먼저
    /// 정한다. 자동 반복 열과 백분율은 정해진 너비를 기준으로 삼으므로 높이가 달라질 수 있다.
    pub(in super::super) fn known_dimensions_for_axis(
        &mut self,
        axis: AbstractAxis,
        tree: &mut impl LayoutPartialTree,
        grid_area_size: Size<Option<f32>>,
        available_space: Size<Option<f32>>,
    ) -> Size<Option<f32>> {
        let mut known = self.known_dimensions_cached(tree, grid_area_size);
        if axis == AbstractAxis::Block
            && known.width.is_none()
            && !self.is_replaced
            && self.size.width.is_sizing_keyword()
        {
            let available = self
                .available_space_minus_margins(grid_area_size, available_space, tree)
                .map(|size| size.map_or(AvailableSpace::MaxContent, AvailableSpace::Definite));
            let available = self.keyword_adjusted_available_space(grid_area_size, available, tree);
            let first_size = Size {
                height: self.first_area_height,
                ..grid_area_size
            };
            let height = known
                .height
                .or_else(|| self.known_dimensions(tree, first_size).height);
            known.width = Some(tree.measure_child_size(
                self.node,
                Size { height, ..known },
                grid_area_size,
                available,
                SizingMode::InherentSize,
                AbstractAxis::Inline.as_abs_naive(),
                Line::FALSE,
            ));
        }
        known
    }

    /// 비율이 있는 항목의 너비가 영역의 높이에 따라 달라지는지 돌려준다.
    pub(in super::super) fn ratio_width_follows_area_height(&self) -> bool {
        let height = self.size.height;
        let is_stretched = self.stretches_height();
        let width = self.size.width;
        (self.preferred_ratio.is_some() || self.is_replaced)
            && (width.is_auto()
                || width.0.uses_percentage()
                || width.is_sizing_keyword() && !width.is_stretch())
            && (is_stretched || height.0.uses_percentage())
    }

    /// 높이가 `auto`이고 정렬에 따라 영역의 높이까지 늘어나는지 돌려준다.
    pub(in super::super) fn stretches_height(&self) -> bool {
        self.size.height.is_auto()
            && !self.margin.top.is_auto()
            && !self.margin.bottom.is_auto()
            && self.is_stretch_aligned(self.align_self)
    }

    /// Whether the given self-alignment stretches the item: `stretch`, or `normal` unless the item is replaced
    #[inline(always)]
    fn is_stretch_aligned(&self, alignment: AlignSelf) -> bool {
        match alignment.keyword {
            AlignItemsKeyword::Stretch => true,
            AlignItemsKeyword::Normal => !self.is_replaced,
            _ => false,
        }
    }

    /// 너비가 `auto`이면서 영역에 맞춰 늘어나지 않아 내용에 맞춰지는 항목인지 돌려준다.
    pub(in super::super) fn shrinks_to_fit_width(&self) -> bool {
        let has_auto_margin = self.margin.left.is_auto() || self.margin.right.is_auto();
        self.size.width.is_auto()
            && (has_auto_margin || !self.is_stretch_aligned(self.justify_self))
            && !self.is_replaced
            && self.aspect_ratio.is_none()
            && self.preferred_ratio.is_none()
    }

    /// Compute the known_dimensions to be passed to the child sizing functions
    /// The key thing that is being done here is applying stretch alignment, which is necessary to
    /// allow percentage sizes further down the tree to resolve properly in some cases
    pub(in super::super) fn known_dimensions(
        &self,
        tree: &mut impl LayoutPartialTree,
        grid_area_size: Size<Option<f32>>,
    ) -> Size<Option<f32>> {
        let margins = self.margins_axis_sums_with_baseline_shims(grid_area_size.width, tree);

        let aspect_ratio = self.aspect_ratio;
        // CSS resolves percentage padding and border against the inline size of the containing
        // block. For a grid item under intrinsic measurement, that inline-size basis is the grid
        // area's width when it is definite.
        // Spec:
        // https://www.w3.org/TR/css-grid-1/#item-margins
        // https://www.w3.org/TR/CSS22/box.html#padding-properties
        let padding = self
            .padding
            .resolve_or_zero(grid_area_size.width, |val, basis| tree.calc(val, basis));
        let border = self
            .border
            .resolve_or_zero(grid_area_size.width, |val, basis| tree.calc(val, basis));
        let padding_border_size = (padding + border).sum_axes();
        let box_sizing_adjustment = if self.box_sizing == BoxSizing::ContentBox {
            padding_border_size
        } else {
            Size::ZERO
        };
        let preferred_size = self
            .size
            .maybe_resolve(grid_area_size, |val, basis| tree.calc(val, basis));
        let preferred_size = super::super::alignment::replaced_percentages(
            self.size,
            preferred_size,
            self.is_replaced,
        );
        let stretched = image_stretch_axes(
            self.is_replaced,
            self.size,
            Size {
                width: self.margin.left.is_auto() || self.margin.right.is_auto(),
                height: self.margin.top.is_auto() || self.margin.bottom.is_auto(),
            },
            Size {
                width: self.justify_self,
                height: self.align_self,
            },
        );
        let inherent_size = keep_stretched_axes(
            preferred_size.maybe_apply_aspect_ratio(aspect_ratio),
            preferred_size,
            stretched,
        )
        .maybe_add(box_sizing_adjustment);
        let minimum_size = self
            .min_size
            .maybe_resolve(grid_area_size, |val, basis| tree.calc(val, basis));
        let maximum_size = self
            .max_size
            .maybe_resolve(grid_area_size, |val, basis| tree.calc(val, basis));
        let (min_size, max_size) = maybe_apply_aspect_ratio_to_min_max_constraints(
            minimum_size,
            maximum_size,
            preferred_size,
            aspect_ratio,
        );
        let min_size = min_size
            .maybe_add(box_sizing_adjustment)
            // The size of the item is floored by its padding and border
            .or(padding_border_size.map(Some))
            .maybe_max(padding_border_size);
        let max_size = max_size.maybe_add(box_sizing_adjustment);

        let grid_area_minus_item_margins_size =
            grid_area_size.maybe_sub(margins).maybe_max(Size::ZERO);

        if let Some(ratio) = self.preferred_ratio {
            return RatioGridItem {
                ratio: RatioBox::from_ratio(ratio, self.box_sizing, padding_border_size),
                size: inherent_size,
                min: minimum_size.maybe_add(box_sizing_adjustment),
                max: maximum_size.maybe_add(box_sizing_adjustment),
                area: grid_area_minus_item_margins_size,
                stretch: Size {
                    width: StretchKind::new(
                        self.justify_self.keyword,
                        self.size.width,
                        self.margin.left.is_auto() || self.margin.right.is_auto(),
                    ),
                    height: StretchKind::new(
                        self.align_self.keyword,
                        self.size.height,
                        self.margin.top.is_auto() || self.margin.bottom.is_auto(),
                    ),
                },
            }
            .known_dimensions(true);
        }

        // If node is absolutely positioned and width is not set explicitly, then deduce it
        // from left, right and container_content_box if both are set.
        let width = inherent_size.width.or_else(|| {
            // A width that is a sizing keyword is not auto, so it does not stretch. The stretch
            // keyword resolves to an exact width; the others resolve during content measurement.
            if self.size.width.is_sizing_keyword() {
                return match resolve_sizing_keyword(
                    self.size.width,
                    grid_area_minus_item_margins_size.width,
                    grid_area_size.width,
                    |val, basis| tree.calc(val, basis),
                ) {
                    Some(SizingKeywordResolution::Exact(width)) => Some(width),
                    _ => None,
                };
            }

            // Apply width based on stretch alignment if:
            //  - Alignment style is "stretch" or "normal". Note that "normal" is treated as "stretch"
            //    here regardless of whether the item has a preferred size or aspect ratio in this axis,
            //    which differs from the rule used when the item is finally aligned (see `align_and_position_item`).
            //    Replaced elements are not stretched by "normal".
            //  - The node is not absolutely positioned
            //  - The node does not have auto margins in this axis.
            if !self.margin.left.is_auto()
                && !self.margin.right.is_auto()
                && self.is_stretch_aligned(self.justify_self)
            {
                return grid_area_minus_item_margins_size.width;
            }

            None
        });
        // Reapply aspect ratio after stretch and absolute position width adjustments
        let size = Size {
            width,
            height: inherent_size.height,
        };
        let Size { width, height } = keep_stretched_axes(
            maybe_apply_aspect_ratio_with_box_sizing(
                size,
                aspect_ratio,
                self.box_sizing,
                padding_border_size,
            ),
            size,
            stretched,
        );

        let height = height.or_else(|| {
            // A height that is a sizing keyword is not auto, so it does not stretch. The stretch
            // keyword resolves to an exact height; the others resolve during content measurement.
            if self.size.height.is_sizing_keyword() {
                return match resolve_sizing_keyword(
                    self.size.height,
                    grid_area_minus_item_margins_size.height,
                    grid_area_size.height,
                    |val, basis| tree.calc(val, basis),
                ) {
                    Some(SizingKeywordResolution::Exact(height)) => Some(height),
                    _ => None,
                };
            }

            // Apply height based on stretch alignment if:
            //  - Alignment style is "stretch" or "normal" (see the note on width above)
            //  - The node is not absolutely positioned
            //  - The node does not have auto margins in this axis.
            if !self.margin.top.is_auto()
                && !self.margin.bottom.is_auto()
                && self.is_stretch_aligned(self.align_self)
            {
                return grid_area_minus_item_margins_size.height;
            }

            None
        });
        // Reapply aspect ratio after stretch and absolute position height adjustments
        let Size { width, height } = maybe_apply_aspect_ratio_with_box_sizing(
            Size { width, height },
            aspect_ratio,
            self.box_sizing,
            padding_border_size,
        );

        // Clamp size by min and max width/height
        let Size { width, height } = Size { width, height }.maybe_clamp(min_size, max_size);

        Size { width, height }
    }

    /// Returns the grid area's size in the specified axis when every spanned track has a definite fixed size.
    ///
    /// During intrinsic sizing, percentages on grid items resolve against the size of the grid area,
    /// not the grid container. If the spanned tracks in an axis are not all definite yet, the grid
    /// area is still indefinite in that axis and percentage-dependent values must stay unresolved here.
    ///
    /// Spec:
    /// https://www.w3.org/TR/css-grid-1/#grid-item-sizing
    /// https://www.w3.org/TR/css-grid-1/#algo-overview
    ///
    /// Compute the available_space to be passed to the child sizing functions
    /// These are estimates based on either the max track sizing function or the provisional base size in the opposite
    /// axis to the one currently being sized.
    /// https://www.w3.org/TR/css-grid-1/#algo-overview
    pub fn grid_area_size(
        &self,
        axis: AbstractAxis,
        axis_tracks: &[GridTrack],
        other_axis_tracks: &[GridTrack],
        available_space: Size<Option<f32>>,
        get_track_size_estimate: impl Fn(&GridTrack, Option<f32>) -> Option<f32>,
        resolve_calc_value: &impl Fn(*const (), f32) -> f32,
    ) -> Size<Option<f32>> {
        let mut size = Size::NONE;
        size.set(
            axis,
            axis_tracks[self.track_range_excluding_lines(axis)]
                .iter()
                .map(|track| {
                    let min_size = track
                        .min_track_sizing_function
                        .definite_value(available_space.get(axis), resolve_calc_value)?;
                    let max_size = track
                        .max_track_sizing_function
                        .definite_value(available_space.get(axis), resolve_calc_value)?;

                    if min_size == max_size {
                        Some(f64::from(track.base_size))
                    } else {
                        None
                    }
                })
                .sum::<Option<f64>>()
                .map(|sum| sum as f32),
        );

        size.set(
            axis.other(),
            other_axis_tracks[self.track_range_excluding_lines(axis.other())]
                .iter()
                .map(|track| {
                    get_track_size_estimate(track, available_space.get(axis.other()))
                        .map(|size| f64::from(size) + f64::from(track.content_alignment_adjustment))
                })
                .sum::<Option<f64>>()
                .map(|sum| sum as f32),
        );

        size
    }

    /// Retrieve the available_space from the cache or compute them using the passed parameters
    pub fn grid_area_size_cached(
        &mut self,
        axis: AbstractAxis,
        axis_tracks: &[GridTrack],
        other_axis_tracks: &[GridTrack],
        available_space: Size<Option<f32>>,
        get_track_size_estimate: impl Fn(&GridTrack, Option<f32>) -> Option<f32>,
        resolve_calc_value: &impl Fn(*const (), f32) -> f32,
    ) -> Size<Option<f32>> {
        self.grid_area_size_cache.unwrap_or_else(|| {
            let grid_area_size = self.grid_area_size(
                axis,
                axis_tracks,
                other_axis_tracks,
                available_space,
                get_track_size_estimate,
                resolve_calc_value,
            );
            self.grid_area_size_cache = Some(grid_area_size);
            grid_area_size
        })
    }

    /// Compute the item's resolved margins for size contributions. Percentage margins resolve against
    /// the width of the grid area, and to zero while that width is still being computed as otherwise
    /// this would introduce a cyclic dependency.
    #[inline(always)]
    pub fn margins_axis_sums_with_baseline_shims(
        &self,
        grid_area_width: Option<f32>,
        tree: &impl LayoutPartialTree,
    ) -> Size<f32> {
        let basis = Some(grid_area_width.unwrap_or(0.0));
        let margin = self
            .margin
            .map(|side| side.resolve_or_zero(basis, |val, basis| tree.calc(val, basis)));
        let shim_at_end = self.align_self.keyword == AlignItemsKeyword::LastBaseline;
        Rect {
            left: margin.left,
            right: margin.right,
            top: margin.top + if shim_at_end { 0.0 } else { self.baseline_shim },
            bottom: margin.bottom + if shim_at_end { self.baseline_shim } else { 0.0 },
        }
        .sum_axes()
    }

    /// 영역의 너비를 모를 때 백분율 최대 너비가 있는 대체 요소는 0까지 줄어들 수 있다.
    /// 이때 최소 내용 너비가 넘지 않아야 하는 바깥 크기를 돌려준다.
    /// <https://drafts.csswg.org/css-sizing-3/#replaced-percentage-min-contribution>
    fn compressed_width_limit(
        &self,
        axis: AbstractAxis,
        tree: &impl LayoutPartialTree,
        grid_area_size: Size<Option<f32>>,
    ) -> Option<f32> {
        if axis != AbstractAxis::Inline
            || !self.is_compressible_replaced
            || grid_area_size.width.is_some()
            || !self.max_size.width.0.uses_percentage()
        {
            return None;
        }
        let padding_border = (self
            .padding
            .resolve_or_zero(None, |val, basis| tree.calc(val, basis))
            + self
                .border
                .resolve_or_zero(None, |val, basis| tree.calc(val, basis)))
        .horizontal_axis_sum();
        let limit = self
            .max_size
            .width
            .maybe_resolve(Some(0.0), |val, basis| tree.calc(val, basis))?;
        Some(match self.box_sizing {
            BoxSizing::ContentBox => f32_max(limit, 0.0) + padding_border,
            BoxSizing::BorderBox => f32_max(limit, padding_border),
        })
    }

    /// Compute the item's min content contribution from the provided parameters
    pub fn min_content_contribution(
        &mut self,
        axis: AbstractAxis,
        tree: &mut impl LayoutPartialTree,
        grid_area_size: Size<Option<f32>>,
        available_space: Size<Option<f32>>,
    ) -> f32 {
        let limit = self.compressed_width_limit(axis, tree, grid_area_size);
        self.uncompressed_min_content_contribution(axis, tree, grid_area_size, available_space)
            .maybe_min(limit)
    }

    /// 대체 요소의 압축을 적용하기 전의 최소 내용 기여다.
    fn uncompressed_min_content_contribution(
        &mut self,
        axis: AbstractAxis,
        tree: &mut impl LayoutPartialTree,
        grid_area_size: Size<Option<f32>>,
        available_space: Size<Option<f32>>,
    ) -> f32 {
        let known_dimensions =
            self.known_dimensions_for_axis(axis, tree, grid_area_size, available_space);
        // If the item's size in the axis being measured is already known then that size is its contribution,
        // and we can avoid calling into the child entirely.
        if let Some(size) = known_dimensions.get(axis) {
            let content_size = self.non_replaced_ratio_content_contribution(
                axis,
                tree,
                grid_area_size,
                available_space,
                known_dimensions,
                true,
            );
            return content_size.map_or(size, |content| size.max(content));
        }
        if let Some(content_size) = self.non_replaced_ratio_content_contribution(
            axis,
            tree,
            grid_area_size,
            available_space,
            known_dimensions,
            true,
        ) {
            return content_size;
        }
        // The child sees the grid area as its containing block during intrinsic measurement, so
        // percentage box properties resolve against the grid area when that size is definite.
        // Spec:
        // https://www.w3.org/TR/css-grid-1/#grid-item-sizing
        // https://www.w3.org/TR/css-grid-1/#algo-overview
        tree.measure_child_size(
            self.node,
            known_dimensions,
            grid_area_size,
            self.keyword_adjusted_available_space(
                grid_area_size,
                self.available_space_minus_margins(grid_area_size, available_space, tree)
                    .map(|opt| match opt {
                        Some(size) => AvailableSpace::Definite(size),
                        None => AvailableSpace::MinContent,
                    }),
                tree,
            ),
            SizingMode::InherentSize,
            axis.as_abs_naive(),
            Line::FALSE,
        )
    }

    /// Retrieve the item's min content contribution from the cache or compute it using the provided parameters
    #[inline(always)]
    pub fn min_content_contribution_cached(
        &mut self,
        axis: AbstractAxis,
        tree: &mut impl LayoutPartialTree,
        grid_area_size: Size<Option<f32>>,
        available_space: Size<Option<f32>>,
    ) -> f32 {
        self.min_content_contribution_cache
            .get(axis)
            .unwrap_or_else(|| {
                let size =
                    self.min_content_contribution(axis, tree, grid_area_size, available_space);
                self.min_content_contribution_cache.set(axis, Some(size));
                size
            })
    }

    /// Compute the item's max content contribution from the provided parameters
    pub fn max_content_contribution(
        &mut self,
        axis: AbstractAxis,
        tree: &mut impl LayoutPartialTree,
        grid_area_size: Size<Option<f32>>,
        available_space: Size<Option<f32>>,
    ) -> f32 {
        let known_dimensions =
            self.known_dimensions_for_axis(axis, tree, grid_area_size, available_space);
        // If the item's size in the axis being measured is already known then that size is its contribution,
        // and we can avoid calling into the child entirely.
        if let Some(size) = known_dimensions.get(axis) {
            let content_size = self.non_replaced_ratio_content_contribution(
                axis,
                tree,
                grid_area_size,
                available_space,
                known_dimensions,
                false,
            );
            return content_size.map_or(size, |content| size.max(content));
        }
        if let Some(content_size) = self.non_replaced_ratio_content_contribution(
            axis,
            tree,
            grid_area_size,
            available_space,
            known_dimensions,
            false,
        ) {
            return content_size;
        }
        // See the min-content path above. Max-content measurement uses the same containing-block
        // basis so percentage-dependent item geometry is measured from the grid area rather than
        // from the container.
        tree.measure_child_size(
            self.node,
            known_dimensions,
            grid_area_size,
            self.keyword_adjusted_available_space(
                grid_area_size,
                self.available_space_minus_margins(grid_area_size, available_space, tree)
                    .map(|opt| match opt {
                        Some(size) => AvailableSpace::Definite(size),
                        None => AvailableSpace::MaxContent,
                    }),
                tree,
            ),
            SizingMode::InherentSize,
            axis.as_abs_naive(),
            Line::FALSE,
        )
    }

    /// Ratio-derived known sizes cannot erase the intrinsic content contribution
    /// of an auto-sized, non-replaced Grid item.
    fn non_replaced_ratio_content_contribution(
        &self,
        axis: AbstractAxis,
        tree: &mut impl LayoutPartialTree,
        grid_area_size: Size<Option<f32>>,
        available_space: Size<Option<f32>>,
        known_dimensions: Size<Option<f32>>,
        min_content: bool,
    ) -> Option<f32> {
        if self.is_replaced
            || self.aspect_ratio.is_none()
            || !self.size.width.is_auto()
            || !self.size.height.is_auto()
        {
            return None;
        }

        let has_size_constraints = !self.min_size.width.is_auto()
            || !self.min_size.height.is_auto()
            || !self.max_size.width.is_auto()
            || !self.max_size.height.is_auto();
        if known_dimensions.get(axis).is_none() && !has_size_constraints {
            return None;
        }

        let padding = self
            .padding
            .resolve_or_zero(grid_area_size.width, |val, basis| tree.calc(val, basis));
        let border = self
            .border
            .resolve_or_zero(grid_area_size.width, |val, basis| tree.calc(val, basis));
        let padding_border_size = (padding + border).sum_axes();
        let box_sizing_adjustment = if self.box_sizing == BoxSizing::ContentBox {
            padding_border_size
        } else {
            Size::ZERO
        };
        let preferred_size = self
            .size
            .maybe_resolve(grid_area_size, |val, basis| tree.calc(val, basis));
        let minimum_size = self
            .min_size
            .maybe_resolve(grid_area_size, |val, basis| tree.calc(val, basis));
        let maximum_size = self
            .max_size
            .maybe_resolve(grid_area_size, |val, basis| tree.calc(val, basis));
        let (minimum_size, maximum_size) = maybe_apply_aspect_ratio_to_min_max_constraints(
            minimum_size,
            maximum_size,
            preferred_size,
            self.aspect_ratio,
        );
        let minimum_size = minimum_size
            .maybe_add(box_sizing_adjustment)
            .or(padding_border_size.map(Some))
            .maybe_max(padding_border_size);
        let maximum_size = maximum_size.maybe_add(box_sizing_adjustment);

        let mut content_dimensions = known_dimensions;
        content_dimensions.set(axis, None);
        let available_space = self
            .available_space_minus_margins(grid_area_size, available_space, tree)
            .map(|space| match space {
                Some(size) => AvailableSpace::Definite(size),
                None if min_content => AvailableSpace::MinContent,
                None => AvailableSpace::MaxContent,
            });
        let available_space =
            self.keyword_adjusted_available_space(grid_area_size, available_space, tree);
        let mut content_size = tree.measure_child_size(
            self.node,
            content_dimensions,
            grid_area_size,
            available_space,
            SizingMode::ContentSize,
            axis.as_abs_naive(),
            Line::FALSE,
        );

        // An automatic minimum keeps the content-size suggestion, then applies any transferred
        // minimum as a floor. A direct minimum replaces that automatic behavior, so its direct
        // and transferred maximum constraints can clamp the contribution.
        let direct_minimum = !self.min_size.get(axis).is_auto();
        let direct_maximum = !self.max_size.get(axis).is_auto();
        if direct_minimum || direct_maximum {
            content_size = content_size.maybe_clamp(minimum_size.get(axis), maximum_size.get(axis));
        } else {
            content_size = content_size.max(minimum_size.get(axis).unwrap_or(0.0));
        }
        content_size = content_size.max(known_dimensions.get(axis).unwrap_or(0.0));
        Some(content_size)
    }

    /// Subtract the item's margins (and baseline shim) from the definite axes of the space available
    /// to the item's margin box, giving the available space that is passed to the item.
    /// As when the item is laid out into its final position, margins resolve against the width
    /// of the grid area and `auto` margins are treated as zero.
    #[inline(always)]
    fn available_space_minus_margins(
        &self,
        grid_area_size: Size<Option<f32>>,
        available_space: Size<Option<f32>>,
        tree: &impl LayoutPartialTree,
    ) -> Size<Option<f32>> {
        if available_space.width.is_none() && available_space.height.is_none() {
            return available_space;
        }
        let margin = self
            .margin
            .resolve_or_zero(grid_area_size.width, |val, basis| tree.calc(val, basis));
        Size {
            width: available_space
                .width
                .map(|width| f32_max(width - margin.horizontal_axis_sum(), 0.0)),
            height: available_space.height.map(|height| {
                f32_max(
                    height - margin.vertical_axis_sum() - self.baseline_shim,
                    0.0,
                )
            }),
        }
    }

    /// Override the available space in each axis whose size style is a sizing keyword that
    /// measures the item under a specific available space constraint
    /// (min-content, max-content, fit-content, fit-content(...))
    fn keyword_adjusted_available_space(
        &self,
        grid_area_size: Size<Option<f32>>,
        available_space: Size<AvailableSpace>,
        tree: &impl LayoutPartialTree,
    ) -> Size<AvailableSpace> {
        if !self.size.width.is_sizing_keyword() && !self.size.height.is_sizing_keyword() {
            return available_space;
        }
        let margins = self.margins_axis_sums_with_baseline_shims(grid_area_size.width, tree);
        let mut adjusted = available_space;
        for axis in [AbstractAxis::Inline, AbstractAxis::Block] {
            let size_style = self.size.get(axis);
            if !size_style.is_sizing_keyword() {
                continue;
            }
            let stretch_size = grid_area_size
                .get(axis)
                .maybe_sub(margins.get(axis))
                .maybe_max(0.0);
            if let Some(SizingKeywordResolution::Measure(available)) = resolve_sizing_keyword(
                size_style,
                stretch_size,
                grid_area_size.get(axis),
                |val, basis| tree.calc(val, basis),
            ) {
                adjusted.set(axis, available);
            }
        }
        adjusted
    }

    /// Retrieve the item's max content contribution from the cache or compute it using the provided parameters
    #[inline(always)]
    pub fn max_content_contribution_cached(
        &mut self,
        axis: AbstractAxis,
        tree: &mut impl LayoutPartialTree,
        grid_area_size: Size<Option<f32>>,
        available_space: Size<Option<f32>>,
    ) -> f32 {
        self.max_content_contribution_cache
            .get(axis)
            .unwrap_or_else(|| {
                let size =
                    self.max_content_contribution(axis, tree, grid_area_size, available_space);
                self.max_content_contribution_cache.set(axis, Some(size));
                size
            })
    }

    /// The minimum contribution of an item is the smallest outer size it can have.
    /// Specifically:
    ///   - If the item’s computed preferred size behaves as auto or depends on the size of its containing block in the relevant axis:
    ///     Its minimum contribution is the outer size that would result from assuming the item’s used minimum size as its preferred size;
    ///   - Else the item’s minimum contribution is its min-content contribution.
    ///
    /// Because the minimum contribution often depends on the size of the item’s content, it is considered a type of intrinsic size contribution.
    /// See: https://www.w3.org/TR/css-grid-1/#min-size-auto
    pub fn minimum_contribution(
        &mut self,
        tree: &mut impl LayoutPartialTree,
        axis: AbstractAxis,
        axis_tracks: &[GridTrack],
        opposite_axis_tracks: &[GridTrack],
        grid_area_size: Size<Option<f32>>,
        inner_node_size: Size<Option<f32>>,
    ) -> GridTrackSizingMinimumContribution {
        let padding = self
            .padding
            .resolve_or_zero(grid_area_size.width, |val, basis| tree.calc(val, basis));
        let border = self
            .border
            .resolve_or_zero(grid_area_size.width, |val, basis| tree.calc(val, basis));
        let padding_border_size = (padding + border).sum_axes();
        let box_sizing_adjustment = if self.box_sizing == BoxSizing::ContentBox {
            padding_border_size
        } else {
            Size::ZERO
        };
        if let Some(size) = self
            .size
            .maybe_resolve(grid_area_size, |val, basis| tree.calc(val, basis))
            .maybe_add(box_sizing_adjustment)
            .get(axis)
        {
            // A definite preferred size is clamped by the minimum and maximum sizes. For a compressible replaced
            // element, an indefinite percentage maximum size is resolved against zero.
            let min_size = self.min_size.get(axis);
            let max_size = self.max_size.get(axis);
            let clamped_by_min_or_max = !min_size.is_auto() || !max_size.is_auto();
            let value = if clamped_by_min_or_max {
                let basis = grid_area_size.get(axis);
                let max_size_basis = if self.is_compressible_replaced {
                    basis.or(Some(0.0))
                } else {
                    basis
                };
                let adjustment = box_sizing_adjustment.get(axis);
                let min_size = min_size.maybe_resolve(basis, |val, basis| tree.calc(val, basis));
                let max_size =
                    max_size.maybe_resolve(max_size_basis, |val, basis| tree.calc(val, basis));
                size.maybe_clamp(
                    min_size.maybe_add(adjustment),
                    max_size.maybe_add(adjustment),
                )
            } else {
                size
            }
            .max(padding_border_size.get(axis));
            // An absolute preferred size contributes its min-content size directly. The fixed
            // grid-area cap applies to the content-based automatic minimum when the preferred
            // size depends on the containing block (and to replaced-item transfer inputs below).
            let fixed_track_limit = if self.is_replaced || self.size.get(axis).0.uses_percentage() {
                self.spanned_fixed_track_limit(
                    axis,
                    axis_tracks,
                    inner_node_size.get(axis),
                    &|val, basis| tree.resolve_calc_value(val, basis),
                )
            } else {
                None
            };
            let value = value.maybe_min(
                fixed_track_limit
                    .and_then(FixedAreaLimit::as_f32_limit)
                    .map(|limit| f32_max(limit, padding_border_size.get(axis))),
            );
            return GridTrackSizingMinimumContribution {
                value,
                source: GridTrackSizingMinimumContributionSource::PreferredSize {
                    clamped_by_min_or_max,
                    fixed_track_limit: fixed_track_limit.map(FixedAreaLimit::total),
                    fixed_track_sum: fixed_track_limit.map(|limit| limit.track_sum),
                    fixed_gutter_sum: fixed_track_limit.map(|limit| limit.gutter_sum),
                },
            };
        }

        // `min-content`와 `max-content`는 자동 크기가 아니므로 그 크기를 그대로 쓴다.
        // `stretch`와 `fit-content`는 영역의 크기를 알아야 정해지므로 자동 크기로 본다.
        let size = self.size.get(axis);
        if size.is_sizing_keyword()
            && !size.is_stretch()
            && size.tag() != crate::CompactLength::FIT_CONTENT_KEYWORD_TAG
        {
            return GridTrackSizingMinimumContribution {
                value: self.min_content_contribution_cached(
                    axis,
                    tree,
                    grid_area_size,
                    grid_area_size,
                ),
                source: GridTrackSizingMinimumContributionSource::SizingKeywordUsesMinContent,
            };
        }

        if let Some(value) = self
            .min_size
            .maybe_resolve(
                grid_area_size.map(|size| size.unwrap_or(0.0)),
                |val, basis| tree.calc(val, basis),
            )
            .maybe_add(box_sizing_adjustment)
            .get(axis)
        {
            return GridTrackSizingMinimumContribution {
                value: f32_max(value, padding_border_size.get(axis)),
                source: GridTrackSizingMinimumContributionSource::SpecifiedMinimum,
            };
        }

        if let Some(value) = self.overflow.get(axis).maybe_into_automatic_min_size() {
            // 자동 최소 크기가 0이어도 바깥 크기는 안쪽 여백과 테두리보다 작아지지 않는다.
            return GridTrackSizingMinimumContribution {
                value: f32_max(value, padding_border_size.get(axis)),
                source: GridTrackSizingMinimumContributionSource::OverflowAutomaticMinimum,
            };
        }

        // Automatic minimum size. See https://www.w3.org/TR/css-grid-1/#min-size-auto
        let item_axis_tracks = &axis_tracks[self.track_range_excluding_lines(axis)];

        // minimum sizing function이 `auto`처럼 동작하는 track을 하나 이상 span합니다.
        // 기준을 모르는 백분율 간격은 0이며 트랙이 아니다.
        let spans_auto_min_track = item_axis_tracks.iter().any(|track| {
            track.kind == GridTrackKind::Track
                && track
                    .min_track_sizing_function
                    .behaves_as_auto(inner_node_size.get(axis))
        });
        let spans_multiple_tracks = item_axis_tracks.len() > 1;
        let spans_flexible_max_track = item_axis_tracks
            .iter()
            .any(|track| track.max_track_sizing_function.is_fr());
        let content_based =
            spans_auto_min_track && (!spans_multiple_tracks || !spans_flexible_max_track);

        // Otherwise, the automatic minimum size is zero, as usual.
        let (value, fixed_track_limit) = if content_based {
            let transferred_size = self.transferred_size_suggestion(
                axis,
                tree,
                opposite_axis_tracks,
                grid_area_size,
                inner_node_size,
                box_sizing_adjustment,
            );
            let mut minimum_contribution = transferred_size.unwrap_or_else(|| {
                self.min_content_contribution_cached(axis, tree, grid_area_size, grid_area_size)
            });

            // 크기를 줄일 수 있는 replaced element라면 definite preferred·maximum size suggestion으로 결과를 제한합니다.
            if self.is_compressible_replaced {
                // 행이 정해지지 않은 이미지의 백분율 높이를 0으로 제한하지 않는다.
                let basis = if axis == AbstractAxis::Block && self.is_replaced {
                    None
                } else {
                    Some(0.0)
                };
                let size = self
                    .size
                    .get(axis)
                    .maybe_resolve(basis, |val, basis| tree.calc(val, basis));
                let max_size = self
                    .max_size
                    .get(axis)
                    .maybe_resolve(Some(0.0), |val, basis| tree.calc(val, basis));
                let with_edges = |limit: Option<f32>| {
                    limit.map(|limit| {
                        f32_max(
                            limit + box_sizing_adjustment.get(axis),
                            padding_border_size.get(axis),
                        )
                    })
                };
                minimum_contribution = minimum_contribution
                    .maybe_min(with_edges(size))
                    .maybe_min(with_edges(max_size));
            }

            // content 기반 automatic minimum을 item이 span한 fixed max track sizing function으로 제한합니다.
            // 상한은 바깥 여백과 기준선 보정량까지 포함한 영역의 크기이므로 둘을 뺀 값과 비교합니다.
            let fixed_track_limit = self.spanned_fixed_track_limit(
                axis,
                axis_tracks,
                inner_node_size.get(axis),
                &|val, basis| tree.resolve_calc_value(val, basis),
            );
            let margin = self
                .margin
                .resolve_or_zero(grid_area_size.width, |val, basis| tree.calc(val, basis))
                .sum_axes()
                .get(axis);
            let shim = match axis {
                AbstractAxis::Inline => 0.0,
                AbstractAxis::Block => self.baseline_shim,
            };
            (
                minimum_contribution.maybe_min(
                    fixed_track_limit
                        .and_then(FixedAreaLimit::as_f32_limit)
                        .map(|limit| f32_max(limit - margin - shim, padding_border_size.get(axis))),
                ),
                fixed_track_limit,
            )
        } else {
            (padding_border_size.get(axis), None)
        };
        GridTrackSizingMinimumContribution {
            value,
            source: GridTrackSizingMinimumContributionSource::AutomaticMinimum {
                spans_auto_min_track,
                spans_multiple_tracks,
                spans_flexible_max_track,
                content_based,
                is_compressible_replaced: self.is_compressible_replaced,
                fixed_track_limit: fixed_track_limit.map(FixedAreaLimit::total),
                fixed_track_sum: fixed_track_limit.map(|limit| limit.track_sum),
                fixed_gutter_sum: fixed_track_limit.map(|limit| limit.gutter_sum),
            },
        }
    }

    /// Computes Grid's transferred size suggestion for a replaced item with a preferred aspect ratio.
    /// The opposite-axis preferred size is clamped by its own constraints and fixed spanned tracks
    /// before conversion, then the suggestion is capped by definite preferred/max sizes in this axis.
    fn transferred_size_suggestion(
        &self,
        axis: AbstractAxis,
        tree: &mut impl LayoutPartialTree,
        opposite_axis_tracks: &[GridTrack],
        grid_area_size: Size<Option<f32>>,
        inner_node_size: Size<Option<f32>>,
        box_sizing_adjustment: Size<f32>,
    ) -> Option<f32> {
        if !self.is_replaced {
            return None;
        }

        let ratio = self.aspect_ratio?;
        let opposite_axis = match axis {
            AbstractAxis::Inline => AbstractAxis::Block,
            AbstractAxis::Block => AbstractAxis::Inline,
        };
        let opposite_basis = grid_area_size.get(opposite_axis);
        let opposite_preferred_size = self
            .size
            .get(opposite_axis)
            .maybe_resolve(opposite_basis, |val, basis| tree.calc(val, basis))?;
        let opposite_min_size = self
            .min_size
            .get(opposite_axis)
            .maybe_resolve(opposite_basis, |val, basis| tree.calc(val, basis));
        let opposite_max_size = self
            .max_size
            .get(opposite_axis)
            .maybe_resolve(opposite_basis, |val, basis| tree.calc(val, basis));
        let opposite_size =
            opposite_preferred_size.maybe_clamp(opposite_min_size, opposite_max_size);
        let opposite_fixed_track_limit = self
            .spanned_fixed_track_limit(
                opposite_axis,
                opposite_axis_tracks,
                inner_node_size.get(opposite_axis),
                &|val, basis| tree.resolve_calc_value(val, basis),
            )
            // Track sizing functions limit the item's border box, while the transferred input
            // is the preferred content-box size for content-box items.
            .map(|limit| (limit.total() - box_sizing_adjustment.get(opposite_axis) as f64).max(0.0))
            .and_then(|limit| (limit <= f32::MAX as f64).then_some(limit as f32));
        let opposite_size = opposite_size.maybe_min(opposite_fixed_track_limit);

        let transferred = match axis {
            AbstractAxis::Inline => opposite_size * ratio,
            AbstractAxis::Block => opposite_size / ratio,
        } + box_sizing_adjustment.get(axis);

        // Compressible replaced items resolve indefinite percentage preferred/max sizes against zero
        // when capping an automatic minimum contribution.
        let target_basis = grid_area_size.get(axis);
        let basis = if self.is_compressible_replaced {
            target_basis.or(Some(0.0))
        } else {
            target_basis
        };
        let preferred_size = self
            .size
            .get(axis)
            .maybe_resolve(basis, |val, basis| tree.calc(val, basis));
        let max_size = self
            .max_size
            .get(axis)
            .maybe_resolve(basis, |val, basis| tree.calc(val, basis));
        Some(transferred.maybe_min(preferred_size).maybe_min(max_size))
    }

    /// Retrieve the item's minimum contribution from the cache or compute it using the provided parameters
    #[inline(always)]
    pub fn minimum_contribution_cached(
        &mut self,
        tree: &mut impl LayoutPartialTree,
        axis: AbstractAxis,
        axis_tracks: &[GridTrack],
        opposite_axis_tracks: &[GridTrack],
        grid_area_size: Size<Option<f32>>,
        inner_node_size: Size<Option<f32>>,
    ) -> GridTrackSizingMinimumContribution {
        self.minimum_contribution_cache
            .get(axis)
            .unwrap_or_else(|| {
                let contribution = self.minimum_contribution(
                    tree,
                    axis,
                    axis_tracks,
                    opposite_axis_tracks,
                    grid_area_size,
                    inner_node_size,
                );
                self.minimum_contribution_cache
                    .set(axis, Some(contribution));
                contribution
            })
    }
}
