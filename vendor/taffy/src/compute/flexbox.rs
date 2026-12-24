//! Computes the [flexbox](https://css-tricks.com/snippets/css/a-guide-to-flexbox/) layout algorithm on [`TaffyTree`](crate::TaffyTree) according to the [spec](https://www.w3.org/TR/css-flexbox-1/)
use crate::compute::common::alignment::{compute_alignment_offset, resolve_self_alignment_safety};
use crate::geometry::{Line, Point, Rect, Size};
use crate::style::{
    AlignContent, AlignContentKeyword, AlignItems, AlignItemsKeyword, AlignSelf, AvailableSpace,
    Contain, JustifyContent, LengthPercentageAuto, Overflow, Position,
};
use crate::style::{CoreStyle, FlexDirection, FlexboxContainerStyle, FlexboxItemStyle};
use crate::style_helpers::{TaffyMaxContent, TaffyMinContent};
use crate::tree::{
    AxisStaticAlign, AxisStaticEdge, AxisStaticPosition, LayoutFlexboxContainer,
    LayoutPartialTreeExt, NodeId, OofPositioningArea,
};
use crate::tree::{
    Baselines, Layout, LayoutInput, LayoutOutput, OofCandidate, OofCandidates, RunMode, SizingMode,
};
use crate::util::debug::debug_log;
use crate::util::sys::{f32_max, f32_min, new_vec_with_capacity, Vec};
use crate::util::MaybeMath;
use crate::util::{MaybeResolve, ResolveOrZero};
use crate::{BoxGenerationMode, BoxSizing, Dimension, Direction, RequestedAxis};

use super::common::alignment::apply_alignment_fallback;
use super::common::preferred_ratio::{RatioBox, RatioHeight};
#[cfg(feature = "content_size")]
use super::common::scrollable_overflow::compute_scrollable_overflow_contribution;
use super::common::sizing_keyword::{resolve_sizing_keyword, SizingKeywordResolution};

/// The intermediate results of a flexbox calculation for a single item
struct FlexItem {
    /// The identifier for the associated node
    node: NodeId,

    /// The order of the node relative to it's siblings
    order: u32,

    /// The base size of this item
    size: Size<Option<f32>>,
    /// The raw size style of this item. Used to detect and resolve sizing
    /// keywords (`min-content`, `max-content`, `fit-content`, `fit-content(...)`, and `stretch`)
    size_style: Size<Dimension>,
    /// `flex-basis`가 `auto`인지 나타낸다.
    flex_basis_is_auto: bool,
    /// 컨테이너의 높이가 자식에서 결정되어 백분율 높이와 제한의 기준이 되지 않는 경우.
    indefinite_height_basis: bool,
    /// 너비나 최대 너비가 백분율인 이미지. 부모의 최소 내용 너비를 늘리지 않는다.
    /// <https://www.w3.org/TR/css-sizing-3/#min-content-zero>
    is_compressible: bool,
    /// 기본 크기를 잴 때 쓴 교차축 크기와 남은 높이. 내재 너비를 잴 때 다시 쓴다.
    known_dimensions: Size<Option<f32>>,
    available_height: AvailableSpace,
    /// The minimum allowable size of this item
    min_size: Size<Option<f32>>,
    /// 백분율이 들어간 최소 크기인지
    min_size_uses_percentage: Size<bool>,
    /// The maximum allowable size of this item
    max_size: Size<Option<f32>>,
    /// The aspect ratio of this item
    aspect_ratio: Option<f32>,
    /// 교체 요소가 아닌 항목의 선호 비율
    preferred_ratio: Option<RatioBox>,
    /// The cross-alignment of this item
    align_self: AlignSelf,

    /// The overflow style of the item
    overflow: Point<Overflow>,
    /// The contain style of the item
    contain: Contain,
    /// The width of the scrollbars (if it has any)
    scrollbar_width: f32,
    /// The flex shrink style of the item
    flex_shrink: f32,
    /// The flex grow style of the item
    flex_grow: f32,
    /// Whether the item's used flex basis is definite (rather than derived from the item's content)
    flex_basis_is_definite: bool,

    /// The minimum size of the item. This differs from min_size above because it also
    /// takes into account content based automatic minimum sizes
    resolved_minimum_main_size: f32,

    /// The `position: relative` offset of this item, resolved to (width, height) in the
    /// container's coordinate space (zero for non-relative items)
    relative_inset: Size<f32>,
    /// The margin of this item
    margin: Rect<f32>,
    /// Whether each margin is an auto margin or not
    margin_is_auto: Rect<bool>,
    /// The padding of this item
    padding: Rect<f32>,
    /// The border of this item
    border: Rect<f32>,

    /// The default size of this item
    flex_basis: f32,
    /// The default size of this item, minus padding and border
    inner_flex_basis: f32,
    /// The amount by which this item has deviated from its target size
    violation: f32,
    /// Is the size of this item locked
    frozen: bool,

    /// The proposed inner size of this item
    hypothetical_inner_size: Size<f32>,
    /// The proposed outer size of this item
    hypothetical_outer_size: Size<f32>,
    /// The size that this item wants to be
    target_size: Size<f32>,
    /// The size that this item wants to be, plus any padding and border
    outer_target_size: Size<f32>,

    /// 측정 중에는 참여한 그룹의 기준선, 배치 뒤에는 부모 기준 첫 줄의 좌표입니다.
    baseline: f32,
    last_baseline: f32,

    /// A temporary value for the main offset
    ///
    /// Offset is the relative position from the item's natural flow position based on
    /// relative position values, alignment, and justification. Does not include margin/padding/border.
    offset_main: f32,
    /// A temporary value for the cross offset
    ///
    /// Offset is the relative position from the item's natural flow position based on
    /// relative position values, alignment, and justification. Does not include margin/padding/border.
    offset_cross: f32,

    /// Out-of-flow candidates bubbled out of this item's subtree. Anchors are relative to the
    /// container's border box (translated when the item's final layout is computed).
    oof_candidates: OofCandidates,
}

impl FlexItem {
    fn parent_size(&self, constants: &AlgoConstants) -> Size<Option<f32>> {
        let height = if self.indefinite_height_basis {
            None
        } else {
            constants
                .percentage_height
                .or(constants.node_inner_size.height)
        };
        Size {
            height,
            ..constants.node_inner_size
        }
    }

    /// 가로 Flex에서 항목의 높이가 비율로 정해지는지 여부
    fn has_ratio_height(&self, constants: &AlgoConstants) -> bool {
        self.preferred_ratio.is_some() && constants.dir.is_row() && self.size.height.is_none()
    }

    /// 너비의 최소·최대다. 비율이 있고 두 축이 모두 정해지지 않았으면 높이의 제한도 너비로 옮겨 합친다.
    fn width_limits(&self) -> (Option<f32>, Option<f32>) {
        let (min, max) = (self.min_size, self.max_size);
        match self.preferred_ratio {
            Some(ratio)
                if self.size.width.is_none()
                    && self.size.height.or(self.known_dimensions.height).is_none() =>
            {
                let (min_width, max_width) = ratio.width_limits(min, max);
                // 높이를 풀 수 없는 백분율로 지정했으면 내용보다 좁히지 않으므로 옮긴 상한은 쓰지 않는다.
                if self.size_style.height.is_auto() {
                    (min_width, max_width)
                } else {
                    (min_width, max.width)
                }
            }
            _ => (
                min.maybe_apply_aspect_ratio(self.aspect_ratio).width,
                max.maybe_apply_aspect_ratio(self.aspect_ratio).width,
            ),
        }
    }

    fn uses_last_baseline(&self) -> bool {
        self.align_self.keyword == AlignItemsKeyword::LastBaseline
    }

    /// Returns true if the item is a <https://www.w3.org/TR/css-overflow-3/#scroll-container>
    fn is_scroll_container(&self) -> bool {
        self.overflow.x.is_scroll_container() | self.overflow.y.is_scroll_container()
    }

    /// Returns true if the item participates in baseline alignment: it has `align-self: baseline`
    /// and neither of its cross-axis margins are `auto`.
    /// See <https://www.w3.org/TR/css-flexbox-1/#baseline-participation>
    fn participates_in_baseline_alignment(&self, dir: FlexDirection) -> bool {
        matches!(
            self.align_self.keyword,
            AlignItemsKeyword::Baseline | AlignItemsKeyword::LastBaseline
        ) && !self.margin_is_auto.cross_start(dir)
            && !self.margin_is_auto.cross_end(dir)
    }
}

/// 첫 줄과 마지막 줄에 맞춘 두 그룹이 서로의 높이와 위치를 바꾸지 않도록 분리합니다.
struct BaselineGroups {
    above: [f32; 2],
    below: [f32; 2],
}

impl BaselineGroups {
    fn measure(items: &[FlexItem], dir: FlexDirection, outer: impl Fn(&FlexItem) -> f32) -> Self {
        // 음수 여백으로 한 그룹 전체의 기준선이 줄 밖에 놓일 수 있습니다.
        // 각 그룹의 참여자만 이 값을 읽고, 0 하한은 줄 높이에 한 번만 적용합니다.
        let mut groups = Self {
            above: [f32::NEG_INFINITY; 2],
            below: [f32::NEG_INFINITY; 2],
        };
        for item in items {
            if item.participates_in_baseline_alignment(dir) {
                let group = usize::from(item.uses_last_baseline());
                groups.above[group] = groups.above[group].max(item.baseline);
                groups.below[group] = groups.below[group].max(outer(item) - item.baseline);
            }
        }
        groups
    }
}

/// A line of [`FlexItem`] used for intermediate computation
struct FlexLine<'a> {
    /// The slice of items to iterate over during computation of this line
    items: &'a mut [FlexItem],
    /// The dimensions of the cross-axis
    cross_size: f32,
    /// The relative offset of the cross-axis
    offset_cross: f32,
}

/// Values that can be cached during the flexbox algorithm
struct AlgoConstants {
    /// The direction of the current segment being laid out
    dir: FlexDirection,
    /// The layout direction of the current segment being laid out
    layout_direction: Direction,
    /// Is this segment a row
    is_row: bool,
    /// Is this segment a column
    is_column: bool,
    /// Is wrapping enabled (in either direction)
    is_wrap: bool,
    /// Is the wrap direction inverted
    is_wrap_reverse: bool,
    /// Are items balanced across lines (`flex-wrap: balance`)?
    #[cfg(feature = "flexbox_balance")]
    is_balance: bool,
    /// The requested minimum number of lines (`flex-line-count`). `Some` for every
    /// multi-line container, `None` for `nowrap`.
    #[cfg(feature = "flexbox_balance")]
    line_count: Option<u16>,

    /// The item's min_size style
    min_size: Size<Option<f32>>,
    /// The item's max_size style
    max_size: Size<Option<f32>>,
    /// The border of this section
    border: Rect<f32>,
    /// The space between the content box and the border box.
    /// This consists of padding + border + scrollbar_gutter.
    content_box_inset: Rect<f32>,
    /// The size reserved for scrollbar gutters in each axis
    scrollbar_gutter: Point<f32>,
    /// Whether the node being laid out is a scroll container
    #[cfg(feature = "content_size")]
    is_scroll_container: bool,
    /// The gap of this section
    gap: Size<f32>,
    /// The align_items property of this node
    align_items: AlignItems,
    /// The align_content property of this node
    align_content: AlignContent,
    /// The justify_content property of this node
    justify_content: JustifyContent,

    /// The border-box size of the node being laid out (if known)
    node_outer_size: Size<Option<f32>>,
    /// The content-box size of the node being laid out (if known)
    node_inner_size: Size<Option<f32>>,
    /// Whether the known main size of the node (if any) is definite. This is `false` when a parent
    /// imposes a main size on this node that is derived from the node's own content, in which case
    /// it is indefinite for the purposes of resolving percentage sizes of items and collecting items
    /// into flex lines. See <https://www.w3.org/TR/css-flexbox-1/#definite-sizes>.
    known_main_size_is_definite: bool,
    /// Whether the node has a known main size which is definite (as of the start of layout,
    /// before the main size is determined from the node's contents)
    has_definite_main_size: bool,
    /// 세로 Flex가 다음 줄로 넘어가는 안쪽 높이. 부모가 정한 높이, 자신의 높이, 최대 높이 순으로 쓴다.
    line_height_limit: Option<f32>,
    /// Whether the node has a known cross size which is definite
    has_definite_cross_size: bool,
    /// Whether the cross-axis space that non-stretched items are fit-content sized into is
    /// definite (either the node's cross size is definite, or the cross-axis available space is).
    /// A size resolved by fit-content sizing against definite available space is itself definite
    /// (see <https://www.w3.org/TR/css-sizing-3/#definite>).
    cross_axis_available_space_is_definite: bool,

    /// 비율로 정한 높이가 내용만큼 늘어날 수 있을 때 자식 백분율 높이의 기준이 되는 안쪽 높이
    percentage_height: Option<f32>,

    /// The size of the virtual container containing the flex items.
    container_size: Size<f32>,
    /// The size of the internal container
    inner_container_size: Size<f32>,
}

impl AlgoConstants {
    /// When a multi-line container requests a minimum number of lines (`flex-line-count`),
    /// definite cross-axis available space for measuring items is divided between the requested
    /// number of lines (after subtracting the cross-axis gaps between them).
    /// See <https://github.com/w3c/csswg-drafts/issues/13414>
    #[inline]
    fn divided_cross_space(&self, cross_available_space: f32) -> f32 {
        #[cfg(feature = "flexbox_balance")]
        if let Some(line_count) = self.line_count {
            if line_count > 1 {
                let line_count = line_count as f32;
                return (cross_available_space - (line_count - 1.0) * self.gap.cross(self.dir))
                    / line_count;
            }
        }
        cross_available_space
    }
}

/// Computes the layout of a box according to the flexbox algorithm
pub fn compute_flexbox_layout(
    tree: &mut impl LayoutFlexboxContainer,
    node: NodeId,
    inputs: LayoutInput,
) -> LayoutOutput {
    let LayoutInput {
        known_dimensions,
        parent_size,
        run_mode,
        ..
    } = inputs;
    let style = tree.get_flexbox_container_style(node);

    // Pull these out earlier to avoid borrowing issues
    let contain = style.contain();
    let aspect_ratio = style.aspect_ratio();
    let padding = style
        .padding()
        .resolve_or_zero(parent_size.width, |val, basis| tree.calc(val, basis));
    let border = style
        .border()
        .resolve_or_zero(parent_size.width, |val, basis| tree.calc(val, basis));
    let padding_border_sum = padding.sum_axes() + border.sum_axes();
    let box_sizing_adjustment = if style.box_sizing() == BoxSizing::ContentBox {
        padding_border_sum
    } else {
        Size::ZERO
    };

    // 내용 크기만 물을 때는 자신의 크기 제한을 빼고 답한다. 제한은 부모가 적용한다.
    let is_inherent_size = inputs.sizing_mode == SizingMode::InherentSize;
    let min_size = style
        .min_size()
        .maybe_resolve(parent_size, |val, basis| tree.calc(val, basis))
        .maybe_apply_aspect_ratio(aspect_ratio)
        .maybe_add(box_sizing_adjustment)
        .map(|size| size.filter(|_| is_inherent_size));
    let max_size = style
        .max_size()
        .maybe_resolve(parent_size, |val, basis| tree.calc(val, basis))
        .maybe_apply_aspect_ratio(aspect_ratio)
        .maybe_add(box_sizing_adjustment)
        .map(|size| size.filter(|_| is_inherent_size));
    let clamped_style_size = if is_inherent_size {
        style
            .size()
            .maybe_resolve(parent_size, |val, basis| tree.calc(val, basis))
            .maybe_apply_aspect_ratio(aspect_ratio)
            .maybe_add(box_sizing_adjustment)
            .maybe_clamp(min_size, max_size)
    } else {
        Size::NONE
    };

    // If both min and max in a given axis are set and max <= min then this determines the size in that axis
    let min_max_definite_size = min_size.zip_map(max_size, |min, max| match (min, max) {
        (Some(min), Some(max)) if max <= min => Some(min),
        _ => None,
    });

    // The size of the container should be floored by the padding and border
    let mut styled_based_known_dimensions = known_dimensions
        .or(min_max_definite_size)
        .or(clamped_style_size)
        .maybe_max(padding_border_sum);

    // 자동 높이인데 너비와 비율로 높이를 정할 수 있으면 그 높이를 확정된 값으로 다룬다.
    // 내용이 더 높으면 항목의 크기를 구한 다음에 늘린다.
    let ratio_height = RatioHeight::new(
        &style,
        padding_border_sum,
        styled_based_known_dimensions.width,
        min_size.height,
        max_size.height,
        inputs.sizing_mode,
    )
    .filter(|_| {
        known_dimensions
            .height
            .or(clamped_style_size.height)
            .is_none()
    });
    if let Some(ratio) = ratio_height {
        styled_based_known_dimensions.height = Some(ratio.height);
    }
    let has_ratio_height = ratio_height.is_some();
    let ratio_height = ratio_height.filter(|ratio| ratio.grows);

    // Short-circuit layout if the container's size is fully determined by the container's size and the run mode
    // is ComputeSize (and thus the container's size is all that we're interested in)
    if run_mode == RunMode::ComputeSize && ratio_height.is_none() {
        if let Size {
            width: Some(width),
            height: Some(height),
        } = styled_based_known_dimensions
        {
            return LayoutOutput::from_outer_size(Size { width, height });
        }
    }
    if run_mode == RunMode::ComputeSize {
        // We can also short-circuit if the width is known and only the width has been requested.
        if inputs.axis == RequestedAxis::Horizontal {
            if let Some(width) = styled_based_known_dimensions.width {
                return LayoutOutput::from_outer_size(Size { width, height: 0.0 });
            }
        }
    }

    debug_log!("FLEX:", dbg:style.flex_direction());
    let is_wrapping_row =
        style.flex_direction().is_row() && style.flex_wrap() != crate::FlexWrap::NoWrap;
    drop(style);

    // Normalize the definiteness flags: they only apply to dimensions which were passed in as known
    // by the parent. Dimensions resolved from the node's own style are always definite.
    let mut known_dimensions_are_definite = inputs
        .known_dimensions_are_definite
        .zip_map(known_dimensions, |is_definite, known_dimension| {
            is_definite || known_dimension.is_none()
        });
    // 자동 높이는 최소·최대 높이가 한 값으로 정해도 자식 백분율 높이의 기준이 되지 않는다.
    if known_dimensions.height.is_none() && clamped_style_size.height.is_none() && !has_ratio_height
    {
        known_dimensions_are_definite.height = false;
    }

    if styled_based_known_dimensions.width.is_none() {
        let width = determine_width(
            tree,
            node,
            LayoutInput {
                known_dimensions: styled_based_known_dimensions,
                known_dimensions_are_definite,
                ..inputs
            },
            is_wrapping_row,
        )
        .maybe_clamp(min_size.width, max_size.width)
        .max(padding_border_sum.width);
        if run_mode == RunMode::ComputeSize && inputs.axis == RequestedAxis::Horizontal {
            return LayoutOutput::from_outer_size(Size { width, height: 0.0 });
        }
        styled_based_known_dimensions.width = Some(width);
    }

    let mut output = compute_preliminary(
        tree,
        node,
        LayoutInput {
            known_dimensions: styled_based_known_dimensions,
            known_dimensions_are_definite,
            ..inputs
        },
        ratio_height,
    );

    // Layout containment suppresses the box's baseline for baseline-alignment purposes
    if contain.suppresses_baseline() {
        output.baselines = Baselines::NONE;
    }

    output
}

/// 너비를 모르는 컨테이너의 너비를 정한다. 남은 폭이 있으면 최소·최대 내용 너비로 맞춘다.
/// 너비를 먼저 확정해야 항목의 백분율과 줄 수를 그 너비에서 계산할 수 있다.
/// <https://www.w3.org/TR/css-sizing-3/#fit-content-size>
fn determine_width(
    tree: &mut impl LayoutFlexboxContainer,
    node: NodeId,
    inputs: LayoutInput,
    is_wrapping_row: bool,
) -> f32 {
    let mut measure = |width| {
        let inputs = LayoutInput {
            run_mode: RunMode::ComputeSize,
            axis: RequestedAxis::Horizontal,
            available_space: Size {
                width,
                ..inputs.available_space
            },
            ..inputs
        };
        compute_preliminary(tree, node, inputs, None).size.width
    };
    if inputs.available_space.width == AvailableSpace::MinContent {
        return measure(AvailableSpace::MinContent);
    }
    let mut max_content = measure(AvailableSpace::MaxContent);
    if is_wrapping_row {
        // 여러 줄 Flex에서는 최소 내용 너비가 늘어나지 못하는 항목의 기본 크기 합보다 클 수 있다.
        max_content = max_content.max(measure(AvailableSpace::MinContent));
    }
    let AvailableSpace::Definite(limit) = inputs.available_space.width else {
        return max_content;
    };
    if max_content <= limit {
        return max_content;
    }
    let min_content = measure(AvailableSpace::MinContent);
    min_content.max(limit).min(max_content)
}

/// Compute a preliminary size for an item
///
/// `ratio_height`는 비율로 정한 높이가 내용만큼 늘어날 수 있을 때만 있다.
fn compute_preliminary(
    tree: &mut impl LayoutFlexboxContainer,
    node: NodeId,
    inputs: LayoutInput,
    ratio_height: Option<RatioHeight>,
) -> LayoutOutput {
    let LayoutInput {
        mut known_dimensions,
        parent_size,
        available_space,
        run_mode,
        ..
    } = inputs;

    // Define some general constants we will need for the remainder of the algorithm.
    let mut constants = compute_constants(
        tree,
        tree.get_flexbox_container_style(node),
        known_dimensions,
        inputs.known_dimensions_are_definite,
        parent_size,
        available_space,
        inputs.sizing_mode,
    );
    if ratio_height.is_some() {
        constants.percentage_height = constants.node_inner_size.height;
    }

    // 9. Flex Layout Algorithm

    // 9.1. Initial Setup

    // 1. Generate anonymous flex items as described in §4 Flex Items.
    debug_log!("generate_anonymous_flex_items");
    let mut flex_items = generate_anonymous_flex_items(tree, node, &constants);

    // 9.2. Line Length Determination

    // 2. Determine the available main and cross space for the flex items
    debug_log!("determine_available_space");
    let available_space = determine_available_space(known_dimensions, available_space, &constants);

    // 3. Determine the flex base size and hypothetical main size of each item.
    debug_log!("determine_flex_base_size");
    determine_flex_base_size(tree, &constants, available_space, &mut flex_items);

    #[cfg(feature = "debug")]
    for item in flex_items.iter() {
        debug_log!("item.flex_basis", item.flex_basis);
        debug_log!("item.inner_flex_basis", item.inner_flex_basis);
        debug_log!("item.hypothetical_outer_size", dbg:item.hypothetical_outer_size);
        debug_log!("item.hypothetical_inner_size", dbg:item.hypothetical_inner_size);
        debug_log!("item.resolved_minimum_main_size", dbg:item.resolved_minimum_main_size);
    }

    // 4. Determine the main size of the flex container
    // This has already been done as part of compute_constants. The inner size is exposed as constants.node_inner_size.

    // 9.3. Main Size Determination

    // 5. Collect flex items into flex lines.
    debug_log!("collect_flex_lines");
    #[cfg(feature = "flexbox_balance")]
    let mut flex_lines = if constants.is_balance {
        collect_balanced_flex_lines(&constants, available_space, &mut flex_items)
    } else {
        collect_flex_lines(&constants, available_space, &mut flex_items)
    };
    #[cfg(not(feature = "flexbox_balance"))]
    let mut flex_lines = collect_flex_lines(&constants, available_space, &mut flex_items);

    // If container size is undefined, determine the container's main size
    // and then re-resolve gaps based on newly determined size
    debug_log!("determine_container_main_size");
    if let Some(ratio) = ratio_height.filter(|_| constants.is_column) {
        let height = ratio.with_content(content_height(&flex_lines, &constants));
        grow_height(height, &mut known_dimensions, &mut constants);
    }
    if let Some(inner_main_size) = constants.node_inner_size.main(constants.dir) {
        let outer_main_size =
            inner_main_size + constants.content_box_inset.main_axis_sum(constants.dir);
        constants
            .inner_container_size
            .set_main(constants.dir, inner_main_size);
        constants
            .container_size
            .set_main(constants.dir, outer_main_size);
    } else {
        // Sets constants.container_size and constants.outer_container_size
        determine_container_main_size(tree, available_space, &flex_lines, &mut constants);
        constants.node_inner_size.set_main(
            constants.dir,
            Some(constants.inner_container_size.main(constants.dir)),
        );
        constants.node_outer_size.set_main(
            constants.dir,
            Some(constants.container_size.main(constants.dir)),
        );

        debug_log!("constants.node_outer_size", dbg:constants.node_outer_size);
        debug_log!("constants.node_inner_size", dbg:constants.node_inner_size);

        // Re-resolve percentage gaps
        let style = tree.get_flexbox_container_style(node);
        let inner_container_size = constants.inner_container_size.main(constants.dir);
        let new_gap = style
            .gap()
            .main(constants.dir)
            .maybe_resolve(inner_container_size, |val, basis| tree.calc(val, basis))
            .unwrap_or(0.0);
        constants.gap.set_main(constants.dir, new_gap);
    }

    // If only the container's main size has been requested then we are done, as nothing below changes it. This
    // avoids measuring the cross size of every item.
    if run_mode == RunMode::ComputeSize {
        let main_axis_is_requested_axis = match inputs.axis {
            RequestedAxis::Horizontal => constants.dir.is_row(),
            RequestedAxis::Vertical => constants.dir.is_column(),
            RequestedAxis::Both => false,
        };
        if main_axis_is_requested_axis {
            let size =
                Size::ZERO.with_main(constants.dir, constants.container_size.main(constants.dir));
            return LayoutOutput::from_outer_size(size);
        }
    }

    // 6. Resolve the flexible lengths of all the flex items to find their used main size.
    debug_log!("resolve_flexible_lengths");
    for line in &mut flex_lines {
        resolve_flexible_lengths(line, &constants);
    }

    // 9.4. Cross Size Determination

    // 7. Determine the hypothetical cross size of each item.
    debug_log!("determine_hypothetical_cross_size");
    for line in &mut flex_lines {
        determine_hypothetical_cross_size(tree, line, &constants, available_space);
    }

    // 세로 Flex의 내재 너비는 가장 넓은 항목이 정한다. 줄을 나눌 수 있으면 최대 내용 너비만
    // 줄 너비를 모두 더한다. 항목끼리 기준선을 맞춰 넓어진 만큼은 내재 너비에 넣지 않는다.
    if run_mode == RunMode::ComputeSize
        && inputs.axis == RequestedAxis::Horizontal
        && constants.is_column
        && !(constants.is_wrap && available_space.width == AvailableSpace::MaxContent)
    {
        let width = flex_lines
            .iter()
            .flat_map(|line| line.items.iter())
            .map(|item| item.hypothetical_outer_size.width)
            .fold(0.0, f32_max);
        return LayoutOutput::from_outer_size(Size {
            width: width + constants.content_box_inset.horizontal_axis_sum(),
            height: 0.0,
        });
    }

    // Calculate child baselines. This function is internally smart and only computes child baselines
    // if they are necessary.
    debug_log!("calculate_children_base_lines");
    calculate_children_base_lines(
        tree,
        known_dimensions,
        available_space,
        &mut flex_lines,
        &constants,
    );

    if let Some(ratio) = ratio_height.filter(|_| constants.is_row) {
        // 비율로 정한 높이에 맞춰 늘어나는 항목은 내용이 더 높아도 줄을 늘리지 않는다.
        if !constants.is_wrap {
            for item in flex_lines.iter_mut().flat_map(|line| line.items.iter_mut()) {
                stretch_to_container(item, &constants);
            }
        }
        calculate_cross_size(
            &mut flex_lines,
            Size {
                height: None,
                ..known_dimensions
            },
            &constants,
        );
        let gaps = sum_axis_gaps(constants.gap.height, flex_lines.len());
        let lines = flex_lines.iter().map(|line| line.cross_size).sum::<f32>();
        let content = lines + gaps + constants.content_box_inset.vertical_axis_sum();
        grow_height(
            ratio.with_content(content),
            &mut known_dimensions,
            &mut constants,
        );
    }

    // 8. Calculate the cross size of each flex line.
    debug_log!("calculate_cross_size");
    calculate_cross_size(&mut flex_lines, known_dimensions, &constants);

    // 9. Handle 'align-content: stretch'.
    debug_log!("handle_align_content_stretch");
    handle_align_content_stretch(&mut flex_lines, known_dimensions, &constants);

    // 10. Collapse visibility:collapse items. If any flex items have visibility: collapse,
    //     note the cross size of the line they’re in as the item’s strut size, and restart
    //     layout from the beginning.
    //
    //     In this second layout round, when collecting items into lines, treat the collapsed
    //     items as having zero main size. For the rest of the algorithm following that step,
    //     ignore the collapsed items entirely (as if they were display:none) except that after
    //     calculating the cross size of the lines, if any line’s cross size is less than the
    //     largest strut size among all the collapsed items in the line, set its cross size to
    //     that strut size.
    //
    //     Skip this step in the second layout round.

    // TODO implement once (if ever) we support visibility:collapse

    // 11. Determine the used cross size of each flex item.
    debug_log!("determine_used_cross_size");
    determine_used_cross_size(tree, &mut flex_lines, &constants);

    // 9.5. Main-Axis Alignment

    // 12. Distribute any remaining free space.
    debug_log!("distribute_remaining_free_space");
    distribute_remaining_free_space(&mut flex_lines, &constants);

    // 9.6. Cross-Axis Alignment

    // 13. Resolve cross-axis auto margins (also includes 14).
    debug_log!("resolve_cross_axis_auto_margins");
    resolve_cross_axis_auto_margins(&mut flex_lines, &constants);

    // 15. Determine the flex container’s used cross size.
    debug_log!("determine_container_cross_size");
    let total_line_cross_size =
        determine_container_cross_size(&flex_lines, known_dimensions, &mut constants);

    // We have the container size.
    // If our caller does not care about performing layout we are done now.
    if run_mode == RunMode::ComputeSize {
        return LayoutOutput::from_outer_size(constants.container_size);
    }

    // 16. Align all flex lines per align-content.
    debug_log!("align_flex_lines_per_align_content");
    align_flex_lines_per_align_content(&mut flex_lines, &constants, total_line_cross_size);

    // Do a final layout pass and gather the resulting layouts
    debug_log!("final_layout_pass");
    let inflow_overflow_rect = final_layout_pass(tree, &mut flex_lines, &constants);

    // Collect out-of-flow candidates in document order (direct out-of-flow children interleaved
    // with candidates bubbled from in-flow children's subtrees). These are laid out by the
    // out-of-flow positioning pass (`compute_oof_layout`), which runs after this algorithm.
    let mut candidates = OofCandidates::new();
    collect_oof_candidates(tree, node, &constants, &mut flex_lines, &mut candidates);

    let absolute_position_inset = constants.border
        + Rect {
            left: if constants.layout_direction.is_rtl() {
                constants.scrollbar_gutter.x
            } else {
                0.0
            },
            right: if constants.layout_direction.is_rtl() {
                0.0
            } else {
                constants.scrollbar_gutter.x
            },
            top: 0.0,
            bottom: constants.scrollbar_gutter.y,
        };
    let absolute_position_area = constants.container_size - absolute_position_inset.sum_axes();
    let absolute_position_offset = Point {
        x: absolute_position_inset.left,
        y: absolute_position_inset.top,
    };

    debug_log!("hidden_layout");
    let len = tree.child_count(node);
    for order in 0..len {
        let child = tree.get_child_id(node, order);
        if tree.get_flexbox_child_style(child).box_generation_mode() == BoxGenerationMode::None {
            tree.set_unrounded_layout(child, &Layout::with_order(order as u32));
            tree.perform_child_layout(
                child,
                Size::NONE,
                Size::NONE,
                Size::MAX_CONTENT,
                SizingMode::ContentSize,
                Line::FALSE,
            );
        }
    }

    // 부모도 각 끝의 줄에서 해당 그룹을 먼저 선택합니다. 참여자가 없으면
    // 반대 그룹, 그마저 없으면 순서가 적용된 가장자리 항목에서 전파합니다.
    let container_baseline = |last: bool| {
        let line = if constants.is_wrap_reverse ^ last {
            flex_lines.last()?
        } else {
            flex_lines.first()?
        };
        if constants.is_row {
            for group in [last, !last] {
                if let Some(child) = line.items.iter().find(|item| {
                    item.participates_in_baseline_alignment(constants.dir)
                        && item.uses_last_baseline() == group
                }) {
                    return Some(if group {
                        child.last_baseline
                    } else {
                        child.baseline
                    });
                }
            }
        }
        let child = if constants.dir.is_reverse() ^ last {
            line.items.last()?
        } else {
            line.items.first()?
        };
        Some(if last {
            child.last_baseline
        } else {
            child.baseline
        })
    };

    let mut output = LayoutOutput::from_sizes_and_baselines(
        constants.container_size,
        inflow_overflow_rect,
        Baselines {
            first: container_baseline(false),
            last: container_baseline(true),
        },
    );
    output.oof_candidates = candidates;
    output.oof_positioning_area = Some(OofPositioningArea {
        size: absolute_position_area,
        offset: absolute_position_offset,
    });
    output
}

/// Resolve the `normal` alignment keyword, which behaves as `stretch` for flex items.
/// <https://www.w3.org/TR/css-align-3/#align-flex>
#[inline(always)]
fn resolve_normal_alignment(alignment: AlignItems) -> AlignItems {
    match alignment.keyword {
        AlignItemsKeyword::Normal => AlignItems::STRETCH,
        _ => alignment,
    }
}

/// Compute constants that can be reused during the flexbox algorithm.
#[inline]
fn compute_constants(
    tree: &impl LayoutFlexboxContainer,
    style: impl FlexboxContainerStyle,
    known_dimensions: Size<Option<f32>>,
    known_dimensions_are_definite: Size<bool>,
    parent_size: Size<Option<f32>>,
    available_space: Size<AvailableSpace>,
    sizing_mode: SizingMode,
) -> AlgoConstants {
    let is_inherent_size = sizing_mode == SizingMode::InherentSize;
    let dir = style.flex_direction();
    let is_row = dir.is_row();
    let is_column = dir.is_column();
    let flex_wrap = style.flex_wrap();
    let is_wrap = flex_wrap.is_multi_line();
    let is_wrap_reverse = flex_wrap.is_reverse();
    #[cfg(feature = "flexbox_balance")]
    let is_balance = flex_wrap.is_balance();
    #[cfg(feature = "flexbox_balance")]
    let line_count = if is_wrap {
        Some(style.flex_line_count().max(1))
    } else {
        None
    };

    let aspect_ratio = style.aspect_ratio();
    let padding = style
        .padding()
        .resolve_or_zero(parent_size.width, |val, basis| tree.calc(val, basis));
    let border = style
        .border()
        .resolve_or_zero(parent_size.width, |val, basis| tree.calc(val, basis));
    let padding_border_sum = padding.sum_axes() + border.sum_axes();
    let box_sizing_adjustment = if style.box_sizing() == BoxSizing::ContentBox {
        padding_border_sum
    } else {
        Size::ZERO
    };

    // `normal` behaves as `stretch` for flex items. This is resolved once here so that
    // items with an `align_self` of `None`, which defer to this value, are also resolved.
    let align_items = resolve_normal_alignment(style.align_items());
    // `normal` behaves as `stretch` for flex containers. In the main axis `stretch` behaves as
    // `flex-start`, so a `normal` justify-content is resolved straight to `flex-start`.
    // <https://www.w3.org/TR/css-align-3/#distribution-flex>
    let align_content = match style.align_content() {
        AlignContent {
            keyword: AlignContentKeyword::Normal,
            ..
        } => AlignContent::STRETCH,
        align_content => align_content,
    };
    let justify_content = match style.justify_content() {
        JustifyContent {
            keyword: AlignContentKeyword::Normal,
            ..
        } => JustifyContent::FLEX_START,
        justify_content => justify_content,
    };
    let layout_direction = style.direction();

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
    let mut content_box_inset = padding + border;
    content_box_inset.bottom += scrollbar_gutter.y;

    match layout_direction {
        Direction::Ltr => content_box_inset.right += scrollbar_gutter.x,
        Direction::Rtl => content_box_inset.left += scrollbar_gutter.x,
    };

    let node_outer_size = known_dimensions;
    let node_inner_size = node_outer_size.maybe_sub(content_box_inset.sum_axes());
    let known_main_size_is_definite = known_dimensions_are_definite.main(dir);
    let has_definite_main_size =
        known_main_size_is_definite && known_dimensions.main(dir).is_some();
    // 높이를 넘겨받지 않고 내용의 크기를 잴 때도 자신의 높이나 비율, 최대 높이에서 줄을 나눈다.
    let line_height_limit = node_inner_size.height.or_else(|| {
        let calc = |val, basis| tree.calc(val, basis);
        let basis = parent_size.height;
        let border_box = |height: Option<f32>| height.maybe_add(box_sizing_adjustment.height);
        let min = border_box(style.min_size().height.maybe_resolve(basis, calc));
        let max = border_box(style.max_size().height.maybe_resolve(basis, calc));
        let edges = (padding + border).sum_axes();
        let ratio_height = RatioBox::new(&style, edges)
            .zip(node_outer_size.width)
            .map(|(ratio, width)| ratio.height_from(width));
        let limit = border_box(style.size().height.maybe_resolve(basis, calc))
            .or(ratio_height)
            .maybe_min(max)
            .or(max)
            .maybe_max(min);
        limit.map(|limit| (limit - content_box_inset.vertical_axis_sum()).max(0.0))
    });
    let has_definite_cross_size =
        known_dimensions_are_definite.cross(dir) && known_dimensions.cross(dir).is_some();
    let cross_axis_available_space_is_definite = has_definite_cross_size
        || matches!(available_space.cross(dir), AvailableSpace::Definite(_));
    let gap = style
        .gap()
        .resolve_or_zero(node_inner_size.or(Size::zero()), |val, basis| {
            tree.calc(val, basis)
        });

    let container_size = Size::zero();
    let inner_container_size = Size::zero();

    AlgoConstants {
        dir,
        layout_direction,
        is_row,
        is_column,
        is_wrap,
        is_wrap_reverse,
        #[cfg(feature = "flexbox_balance")]
        is_balance,
        #[cfg(feature = "flexbox_balance")]
        line_count,
        min_size: style
            .min_size()
            .maybe_resolve(parent_size, |val, basis| tree.calc(val, basis))
            .maybe_apply_aspect_ratio(aspect_ratio)
            .maybe_add(box_sizing_adjustment)
            .map(|size| size.filter(|_| is_inherent_size)),
        max_size: style
            .max_size()
            .maybe_resolve(parent_size, |val, basis| tree.calc(val, basis))
            .maybe_apply_aspect_ratio(aspect_ratio)
            .maybe_add(box_sizing_adjustment)
            .map(|size| size.filter(|_| is_inherent_size)),
        border,
        gap,
        content_box_inset,
        scrollbar_gutter,
        #[cfg(feature = "content_size")]
        is_scroll_container,
        align_items,
        align_content,
        justify_content,
        node_outer_size,
        node_inner_size,
        known_main_size_is_definite,
        has_definite_main_size,
        line_height_limit,
        has_definite_cross_size,
        cross_axis_available_space_is_definite,
        percentage_height: None,
        container_size,
        inner_container_size,
    }
}

/// Resolve a `position: relative` item's inset to a single offset in the container's flex axes,
/// accounting for flex direction and writing direction.
fn resolve_relative_inset(inset: Rect<Option<f32>>, constants: &AlgoConstants) -> Size<f32> {
    let direction = constants.dir;
    let is_rtl_row = direction.is_row() && constants.layout_direction.is_rtl();
    let is_rtl_column = direction.is_column() && constants.layout_direction.is_rtl();
    let main = if is_rtl_row {
        inset
            .main_end(direction)
            .or(inset.main_start(direction).map(|pos| -pos))
            .unwrap_or(0.0)
    } else {
        inset
            .main_start(direction)
            .or(inset.main_end(direction).map(|pos| -pos))
            .unwrap_or(0.0)
    };
    let cross = if is_rtl_column {
        inset
            .cross_end(direction)
            .map(|pos| -pos)
            .or(inset.cross_start(direction))
            .unwrap_or(0.0)
    } else {
        inset
            .cross_start(direction)
            .or(inset.cross_end(direction).map(|pos| -pos))
            .unwrap_or(0.0)
    };
    let mut out = Size::ZERO;
    out.set_main(direction, main);
    out.set_cross(direction, cross);
    out
}

/// Generate anonymous flex items.
///
/// # [9.1. Initial Setup](https://www.w3.org/TR/css-flexbox-1/#box-manip)
///
/// - [**Generate anonymous flex items**](https://www.w3.org/TR/css-flexbox-1/#algo-anon-box) as described in [§4 Flex Items](https://www.w3.org/TR/css-flexbox-1/#flex-items).
#[inline]
fn generate_anonymous_flex_items(
    tree: &impl LayoutFlexboxContainer,
    node: NodeId,
    constants: &AlgoConstants,
) -> Vec<FlexItem> {
    // Percentage sizes of items resolve against the container's inner size, but only if that size
    // is definite. A known main size which is derived from the container's own content is treated
    // as indefinite here.
    let percent_resolution_size = if constants.known_main_size_is_definite {
        constants.node_inner_size
    } else {
        constants.node_inner_size.with_main(constants.dir, None)
    };

    tree.child_ids(node)
        .enumerate()
        .map(|(index, child)| (index, child, tree.get_flexbox_child_style(child)))
        .filter(|(_, _, style)| !style.position().is_out_of_flow())
        .filter(|(_, _, style)| style.box_generation_mode() != BoxGenerationMode::None)
        .map(|(index, child, child_style)| {
            let aspect_ratio = child_style.aspect_ratio();
            let padding = child_style
                .padding()
                .resolve_or_zero(constants.node_inner_size.width, |val, basis| {
                    tree.calc(val, basis)
                });
            let border = child_style
                .border()
                .resolve_or_zero(constants.node_inner_size.width, |val, basis| {
                    tree.calc(val, basis)
                });
            let pb_sum = (padding + border).sum_axes();
            let box_sizing_adjustment = if child_style.box_sizing() == BoxSizing::ContentBox {
                pb_sum
            } else {
                Size::ZERO
            };
            // 중첩된 Flex 항목은 내용에서 얻은 높이를 다음 배치 때 알고 있어도
            // 그 높이를 항목의 높이나 제한에 다시 사용하면 순환한다.
            let has_definite_height = if constants.is_row {
                constants.has_definite_cross_size
            } else {
                constants.has_definite_main_size
            };
            let indefinite_height_basis = !has_definite_height
                && (child_style.size().height.into_raw().uses_percentage()
                    || child_style.min_size().height.into_raw().uses_percentage()
                    || child_style.max_size().height.into_raw().uses_percentage());
            let item_resolution_size = if indefinite_height_basis {
                Size {
                    height: None,
                    ..percent_resolution_size
                }
            } else {
                percent_resolution_size
            };
            FlexItem {
                node: child,
                indefinite_height_basis,
                is_compressible: child_style.is_compressible_replaced()
                    && (child_style.size().width.into_raw().uses_percentage()
                        || child_style.max_size().width.into_raw().uses_percentage()),
                order: index as u32,
                size: child_style
                    .size()
                    .maybe_resolve(item_resolution_size, |val, basis| tree.calc(val, basis))
                    .maybe_apply_aspect_ratio(aspect_ratio)
                    .maybe_add(box_sizing_adjustment),
                size_style: child_style.size(),
                flex_basis_is_auto: child_style.flex_basis().is_auto(),
                min_size: child_style
                    .min_size()
                    .maybe_resolve(item_resolution_size, |val, basis| tree.calc(val, basis))
                    .maybe_add(box_sizing_adjustment),
                min_size_uses_percentage: child_style
                    .min_size()
                    .map(|size| size.into_raw().uses_percentage()),
                max_size: child_style
                    .max_size()
                    .maybe_resolve(item_resolution_size, |val, basis| tree.calc(val, basis))
                    .maybe_add(box_sizing_adjustment),
                aspect_ratio,
                preferred_ratio: RatioBox::new(&child_style, pb_sum),

                relative_inset: if child_style.position() == Position::Relative {
                    // 내용으로 정한 높이는 백분율의 기준이 아니다.
                    let height_is_definite = if constants.dir.is_row() {
                        constants.has_definite_cross_size
                    } else {
                        constants.has_definite_main_size
                    };
                    let basis = Size {
                        height: constants
                            .node_inner_size
                            .height
                            .filter(|_| height_is_definite),
                        ..constants.node_inner_size
                    };
                    let inset = child_style.inset().zip_size(basis, |p, s| {
                        p.maybe_resolve(s, |val, basis| tree.calc(val, basis))
                    });
                    resolve_relative_inset(inset, constants)
                } else {
                    Size::ZERO
                },
                margin: child_style
                    .margin()
                    .resolve_or_zero(constants.node_inner_size.width, |val, basis| {
                        tree.calc(val, basis)
                    }),
                margin_is_auto: child_style.margin().map(LengthPercentageAuto::is_auto),
                padding: child_style
                    .padding()
                    .resolve_or_zero(constants.node_inner_size.width, |val, basis| {
                        tree.calc(val, basis)
                    }),
                border: child_style
                    .border()
                    .resolve_or_zero(constants.node_inner_size.width, |val, basis| {
                        tree.calc(val, basis)
                    }),
                align_self: resolve_normal_alignment(
                    child_style.align_self().unwrap_or(constants.align_items),
                )
                .resolve_self_relative(
                    child_style.direction(),
                    constants.layout_direction,
                    constants.is_column,
                ),
                overflow: child_style.overflow(),
                contain: child_style.contain(),
                scrollbar_width: child_style.scrollbar_width(),
                flex_grow: child_style.flex_grow(),
                flex_shrink: child_style.flex_shrink(),
                known_dimensions: Size::NONE,
                available_height: AvailableSpace::MaxContent,
                flex_basis_is_definite: false,
                flex_basis: 0.0,
                inner_flex_basis: 0.0,
                violation: 0.0,
                frozen: false,

                resolved_minimum_main_size: 0.0,
                hypothetical_inner_size: Size::zero(),
                hypothetical_outer_size: Size::zero(),
                target_size: Size::zero(),
                outer_target_size: Size::zero(),

                baseline: 0.0,
                last_baseline: 0.0,

                offset_main: 0.0,
                offset_cross: 0.0,

                oof_candidates: OofCandidates::NONE,
            }
        })
        .collect()
}

/// Determine the available main and cross space for the flex items.
///
/// # [9.2. Line Length Determination](https://www.w3.org/TR/css-flexbox-1/#line-sizing)
///
/// - [**Determine the available main and cross space for the flex items**](https://www.w3.org/TR/css-flexbox-1/#algo-available).
///
/// For each dimension, if that dimension of the flex container’s content box is a definite size, use that;
/// if that dimension of the flex container is being sized under a min or max-content constraint, the available space in that dimension is that constraint;
/// otherwise, subtract the flex container’s margin, border, and padding from the space available to the flex container in that dimension and use that value.
/// **This might result in an infinite value**.
///
/// Note: the flex container's margins have already been subtracted from `outer_available_space` by its parent.
#[inline]
#[must_use]
fn determine_available_space(
    known_dimensions: Size<Option<f32>>,
    outer_available_space: Size<AvailableSpace>,
    constants: &AlgoConstants,
) -> Size<AvailableSpace> {
    // Note: min/max/preferred size styles have already been applied to known_dimensions in the `compute` function above
    let width = match known_dimensions.width {
        Some(node_width) => AvailableSpace::Definite(
            (node_width - constants.content_box_inset.horizontal_axis_sum()).max(0.0),
        ),
        None => outer_available_space
            .width
            .maybe_sub(constants.content_box_inset.horizontal_axis_sum())
            .maybe_max(0.0),
    };

    let height = match known_dimensions.height {
        Some(node_height) => AvailableSpace::Definite(
            (node_height - constants.content_box_inset.vertical_axis_sum()).max(0.0),
        ),
        None => outer_available_space
            .height
            .maybe_sub(constants.content_box_inset.vertical_axis_sum())
            .maybe_max(0.0),
    };

    Size { width, height }
}

/// `min-content`나 `max-content`로 지정한 너비를 잴 때의 남은 폭이다. 다른 값에서는 `None`이다.
fn keyword_width_space(
    tree: &impl LayoutFlexboxContainer,
    child: &FlexItem,
) -> Option<AvailableSpace> {
    let keyword = resolve_sizing_keyword(child.size_style.width, None, None, |val, basis| {
        tree.calc(val, basis)
    });
    match keyword {
        Some(SizingKeywordResolution::Measure(
            space @ (AvailableSpace::MinContent | AvailableSpace::MaxContent),
        )) => Some(space),
        _ => None,
    }
}

/// 주어진 남은 폭에서 항목의 내용 너비를 재고 자신의 크기 제한을 적용한다.
fn measure_width(
    tree: &mut impl LayoutFlexboxContainer,
    child: &FlexItem,
    height: Option<f32>,
    height_is_definite: bool,
    parent_size: Size<Option<f32>>,
    space: AvailableSpace,
) -> f32 {
    let output = tree.compute_child_layout(
        child.node,
        LayoutInput {
            run_mode: RunMode::ComputeSize,
            sizing_mode: SizingMode::ContentSize,
            axis: RequestedAxis::Horizontal,
            known_dimensions: Size {
                width: None,
                height,
            },
            known_dimensions_are_definite: Size {
                width: true,
                height: height_is_definite,
            },
            parent_size,
            available_space: Size {
                width: space,
                height: AvailableSpace::MaxContent,
            },
            vertical_margins_are_collapsible: Line::FALSE,
        },
    );
    let width = output.size.width;
    let (min, max) = child.width_limits();
    let edges = (child.padding + child.border).horizontal_axis_sum();
    width.maybe_clamp(min, max).max(edges)
}

/// Determine the flex base size and hypothetical main size of each item.
///
/// # [9.2. Line Length Determination](https://www.w3.org/TR/css-flexbox-1/#line-sizing)
///
/// - [**Determine the flex base size and hypothetical main size of each item:**](https://www.w3.org/TR/css-flexbox-1/#algo-main-item)
///
///     - A. If the item has a definite used flex basis, that’s the flex base size.
///
///     - B. If the flex item has ...
///
///         - an intrinsic aspect ratio,
///         - a used flex basis of content, and
///         - a definite cross size,
///
///       then the flex base size is calculated from its inner cross size and the flex item’s intrinsic aspect ratio.
///
///     - C. If the used flex basis is content or depends on its available space, and the flex container is being sized under a min-content
///       or max-content constraint (e.g. when performing automatic table layout \[CSS21\]), size the item under that constraint.
///       The flex base size is the item’s resulting main size.
///
///     - E. Otherwise, size the item into the available space using its used flex basis in place of its main size, treating a value of content as max-content.
///       If a cross size is needed to determine the main size (e.g. when the flex item’s main size is in its block axis) and the flex item’s cross size is auto and not definite,
///       in this calculation use fit-content as the flex item’s cross size. The flex base size is the item’s resulting main size.
///
///   When determining the flex base size, the item’s min and max main sizes are ignored (no clamping occurs).
///   Furthermore, the sizing calculations that floor the content box size at zero when applying box-sizing are also ignored.
///   (For example, an item with a specified size of zero, positive padding, and box-sizing: border-box will have an outer flex base size of zero—and hence a negative inner flex base size.)
#[inline]
fn determine_flex_base_size(
    tree: &mut impl LayoutFlexboxContainer,
    constants: &AlgoConstants,
    available_space: Size<AvailableSpace>,
    flex_items: &mut [FlexItem],
) {
    let dir = constants.dir;

    for child in flex_items.iter_mut() {
        let child_style = tree.get_flexbox_child_style(child.node);

        // Parent size for child sizing
        let cross_axis_parent_size = constants.node_inner_size.cross(dir);
        // 안쪽 여백의 백분율은 주축과 상관없이 컨테이너의 너비로 계산한다.
        let mut child_parent_size = child.parent_size(constants);
        if dir.is_column() {
            // 비율이 있는 항목은 지정한 높이를 풀 수 있는지에 따라 내용 높이가 달라진다.
            let resolves_ratio_height =
                child.preferred_ratio.is_some() && child.size.height.is_some();
            child_parent_size.height = child_parent_size.height.filter(|_| resolves_ratio_height);
        }

        // Available space for child sizing (excluding the child's margins)
        // Min/max sizes transferred through the aspect ratio are taken into account here
        // https://github.com/w3c/csswg-drafts/issues/10997
        let transferred_min_size = child.min_size.maybe_apply_aspect_ratio(child.aspect_ratio);
        let transferred_max_size = child.max_size.maybe_apply_aspect_ratio(child.aspect_ratio);
        let child_min_cross = transferred_min_size.cross(dir);
        let child_max_cross = transferred_max_size.cross(dir);

        // Clamp available space by min- and max- size
        let cross_axis_available_space: AvailableSpace = match available_space.cross(dir) {
            AvailableSpace::Definite(val) => AvailableSpace::Definite(
                (constants.divided_cross_space(val) - child.margin.cross_axis_sum(dir))
                    .max(0.0)
                    .maybe_clamp(child_min_cross, child_max_cross),
            ),
            AvailableSpace::MinContent => match child_min_cross {
                Some(min) => AvailableSpace::Definite(min),
                None => AvailableSpace::MinContent,
            },
            AvailableSpace::MaxContent => match child_max_cross {
                Some(max) => AvailableSpace::Definite(max),
                None => AvailableSpace::MaxContent,
            },
        };

        // Known dimensions for child sizing
        let mut child_cross_size_is_definite = child.size.cross(dir).is_some();
        let child_known_dimensions = {
            let mut ckd = child.size.with_main(dir, None);
            // Clamp the definite cross size by the cross min/max sizes so that sizes
            // transferred through an intrinsic aspect ratio (e.g. for replaced elements)
            // are based on the used cross size.
            ckd.set_cross(
                dir,
                ckd.cross(dir).maybe_clamp(
                    transferred_min_size.cross(dir),
                    transferred_max_size.cross(dir),
                ),
            );
            // 여러 줄 세로 Flex에서는 줄 너비를 정한 뒤에 늘이므로 부모 너비를 넘기지 않는다.
            let cross_size = child.size_style.cross(dir);
            let is_stretched_later = dir.is_column() && constants.is_wrap;
            if (cross_size.is_stretch()
                || (child.align_self == AlignSelf::STRETCH
                    && cross_size.is_auto()
                    && !is_stretched_later))
                && !child.margin_is_auto.cross_start(constants.dir)
                && !child.margin_is_auto.cross_end(constants.dir)
                && ckd.cross(dir).is_none()
            {
                ckd.set_cross(dir, cross_axis_available_space.into_option());
                // The cross size of a stretched item is definite if the container has a definite
                // cross size (https://www.w3.org/TR/css-flexbox-1/#definite-sizes)
                child_cross_size_is_definite = !constants.is_wrap
                    && constants.has_definite_cross_size
                    && cross_axis_parent_size.is_some();
            }
            // 높이가 확정되지 않았으면 이미지 비율로 너비를 정하는 데 쓰지 않는다.
            if dir.is_row() && !child_cross_size_is_definite {
                ckd.height = None;
            }
            ckd
        };

        // 너비가 `min-content` 같은 키워드여도 높이가 확정됐으면 그 높이를 비율로 옮긴 너비를 쓴다.
        let width_style = child.size_style.width;
        if let (Some(ratio), Some(height), true, true) = (
            child.preferred_ratio,
            child_known_dimensions.height,
            dir.is_row(),
            width_style.is_sizing_keyword() && !width_style.is_stretch(),
        ) {
            child.size.width = Some(ratio.width_from(height));
        }

        // Percentage padding and border resolve against the container's inline size (its width),
        // whichever axis is the main axis
        let container_width = constants.node_inner_size.width;
        let box_sizing_adjustment = if child_style.box_sizing() == BoxSizing::ContentBox {
            let padding = child_style
                .padding()
                .resolve_or_zero(container_width, |val, basis| tree.calc(val, basis));
            let border = child_style
                .border()
                .resolve_or_zero(container_width, |val, basis| tree.calc(val, basis));
            (padding + border).sum_axes()
        } else {
            Size::ZERO
        }
        .main(dir);
        // Percentage flex basis values resolve against the container's inner main size, but only
        // if that size is definite. A known main size which is derived from the container's own
        // content is treated as indefinite here.
        let percent_resolution_main_size = if constants.known_main_size_is_definite {
            constants.node_inner_size.main(dir)
        } else {
            None
        };
        let flex_basis_style = child_style.flex_basis();
        let flex_basis = flex_basis_style
            .maybe_resolve(percent_resolution_main_size, |val, basis| {
                tree.calc(val, basis)
            })
            .maybe_add(box_sizing_adjustment);

        // 이미지는 남은 폭에 맞추지 않으며, 높이 제한이 섞인 너비를 넘기면 기본 높이가 달라진다.
        let is_replaced = child_style.is_compressible_replaced();
        drop(child_style);

        // 세로 Flex에서는 너비를 먼저 확정해야 줄 수와 높이를 잴 수 있다.
        // 이미지처럼 비율이 있는 항목은 두 축을 함께 정하므로 그대로 둔다.
        let mut child_known_dimensions = child_known_dimensions;
        if dir.is_column() && child_known_dimensions.width.is_none() {
            let keyword = keyword_width_space(tree, child);
            let space = keyword.unwrap_or(cross_axis_available_space);
            if keyword.is_some() || (child.aspect_ratio.is_none() && !is_replaced) {
                let width = measure_width(tree, child, None, true, child_parent_size, space);
                child_known_dimensions.width = Some(width);
            }
        }
        child.known_dimensions = child_known_dimensions;
        if dir.is_row() {
            child.available_height = cross_axis_available_space;
        }

        // Chrome은 비율이 있는 세로 Flex 항목의 내용 높이를 잴 때 자식 백분율을 풀지 않는다.
        let content_sizing_mode = if dir.is_column() && child.preferred_ratio.is_some() {
            SizingMode::ContentSizeWithoutRatioBasis
        } else {
            SizingMode::ContentSize
        };

        child.flex_basis = 'flex_basis: {
            // A. If the item has a definite used flex basis, that’s the flex base size.

            // B. If the flex item has an intrinsic aspect ratio,
            //    a used flex basis of content, and a definite cross size,
            //    then the flex base size is calculated from its inner
            //    cross size and the flex item’s intrinsic aspect ratio.

            let main_size = child.size.main(dir);
            let main_stretch_size = percent_resolution_main_size
                .maybe_sub(child.margin.main_axis_sum(dir))
                .maybe_max(0.0);

            // A flex basis that is a sizing keyword (min-content, max-content, fit-content,
            // fit-content(...), stretch) is used in place of the main size property: `stretch`
            // resolves to an exact (definite) size while the other keywords determine the
            // available space constraint the item is measured under. A keyword that cannot be
            // resolved in the current context behaves as `content`.
            let keyword_main_available_space = if flex_basis_style.is_content() {
                // A flex basis of `content` indicates an automatic size based on the item's
                // content: the item is measured (ignoring its main size property) under the
                // default constraint below
                None
            } else if flex_basis_style.is_sizing_keyword() {
                match resolve_sizing_keyword(
                    flex_basis_style,
                    main_stretch_size,
                    percent_resolution_main_size,
                    |val, basis| tree.calc(val, basis),
                ) {
                    Some(SizingKeywordResolution::Exact(size)) => {
                        child.flex_basis_is_definite = true;
                        break 'flex_basis size;
                    }
                    Some(SizingKeywordResolution::Measure(available)) => Some(available),
                    None => None,
                }
            } else {
                if let Some(flex_basis) =
                    flex_basis.or(main_size.filter(|_| flex_basis_style.is_auto()))
                {
                    child.flex_basis_is_definite = true;
                    break 'flex_basis flex_basis;
                };

                // A main size that is a sizing keyword either resolves to an exact size or
                // determines the available space constraint the item is measured under
                if flex_basis_style.is_auto() {
                    match resolve_sizing_keyword(
                        child.size_style.main(dir),
                        main_stretch_size,
                        percent_resolution_main_size,
                        |val, basis| tree.calc(val, basis),
                    ) {
                        Some(SizingKeywordResolution::Exact(size)) => {
                            child.flex_basis_is_definite = true;
                            break 'flex_basis size;
                        }
                        Some(SizingKeywordResolution::Measure(available)) => Some(available),
                        None => None,
                    }
                } else {
                    None
                }
            };

            // C. If the used flex basis is content or depends on its available space,
            //    and the flex container is being sized under a min-content or max-content
            //    constraint (e.g. when performing automatic table layout [CSS21]),
            //    size the item under that constraint. The flex base size is the item’s
            //    resulting main size.

            // This is covered by the implementation of E below, which passes the available_space constraint
            // through to the child size computation. It may need a separate implementation if/when D is implemented.

            // D. Otherwise, if the used flex basis is content or depends on its
            //    available space, the available main size is infinite, and the flex item’s
            //    inline axis is parallel to the main axis, lay the item out using the rules
            //    for a box in an orthogonal flow [CSS3-WRITING-MODES]. The flex base size
            //    is the item’s max-content main size.

            // TODO if/when vertical writing modes are supported

            // If the item has an aspect ratio and a definite cross size then the flex base size
            // is calculated by transferring that cross size through the aspect ratio (case B
            // above), and is therefore definite.
            if child_cross_size_is_definite {
                if let (Some(ratio), Some(cross)) =
                    (child.aspect_ratio, child_known_dimensions.cross(dir))
                {
                    child.flex_basis_is_definite = true;
                    break 'flex_basis if dir.is_row() {
                        cross * ratio
                    } else {
                        cross / ratio
                    };
                }
            }

            // 일반 상자도 교차축 크기를 비율로 옮긴 값이 기준 크기다. 내용보다 작아지지 않게 하는 일은
            // 자동 최소 크기가 맡는다. 세로 Flex에서는 앞에서 잰 너비를 쓴다.
            if let Some(ratio) = child.preferred_ratio {
                let width = child_known_dimensions.width.filter(|_| dir.is_column());
                let height = child_known_dimensions
                    .height
                    .filter(|_| dir.is_row() && child_cross_size_is_definite);
                if let Some(basis) = width
                    .map(|width| ratio.height_from(width))
                    .or(height.map(|height| ratio.width_from(height)))
                {
                    break 'flex_basis basis;
                }
            }

            // E. Otherwise, size the item into the available space using its used flex basis
            //    in place of its main size, treating a value of content as max-content.
            //    If a cross size is needed to determine the main size (e.g. when the
            //    flex item’s main size is in its block axis) and the flex item’s cross size
            //    is auto and not definite, in this calculation use fit-content as the
            //    flex item’s cross size. The flex base size is the item’s resulting main size.

            let child_available_space = Size::MAX_CONTENT
                .with_main(
                    dir,
                    keyword_main_available_space.unwrap_or(
                        // Map AvailableSpace::Definite to AvailableSpace::MaxContent
                        if available_space.main(dir) == AvailableSpace::MinContent {
                            AvailableSpace::MinContent
                        } else {
                            AvailableSpace::MaxContent
                        },
                    ),
                )
                .with_cross(dir, cross_axis_available_space);

            debug_log!("COMPUTE CHILD BASE SIZE:");
            break 'flex_basis tree.measure_child_size(
                child.node,
                child_known_dimensions,
                child_parent_size,
                child_available_space,
                content_sizing_mode,
                dir.main_axis(),
                Line::FALSE,
            );
        };

        // 비율이 있는 일반 상자는 내용에서 얻은 크기를 교차축의 제한에 맞춘다. 가로 Flex에서 높이가
        // 확정됐으면 그 높이를 비율로 옮긴 값을 쓰므로 다시 맞추지 않는다.
        let (ratio_min, ratio_max) = child
            .preferred_ratio
            .filter(|_| dir.is_column() || !child_cross_size_is_definite)
            .map_or((None, None), |ratio| {
                ratio.main_limits(dir.is_row(), child.min_size, child.max_size)
            });
        if !child.flex_basis_is_definite {
            child.flex_basis = child.flex_basis.maybe_clamp(ratio_min, ratio_max);
        }

        // Floor flex-basis by the padding_border_sum (floors inner_flex_basis at zero)
        // This seems to be in violation of the spec which explicitly states that the content box should not be floored at zero
        // (like it usually is) when calculating the flex-basis. But including this matches both Chrome and Firefox's behaviour.
        //
        // TODO: resolve spec violation
        // Spec: https://www.w3.org/TR/css-flexbox-1/#intrinsic-item-contributions
        // Spec: https://www.w3.org/TR/css-flexbox-1/#change-2016-max-contribution
        let padding_border_sum =
            child.padding.main_axis_sum(constants.dir) + child.border.main_axis_sum(constants.dir);
        child.flex_basis = child.flex_basis.max(padding_border_sum);

        // The hypothetical main size is the item’s flex base size clamped according to its
        // used min and max main sizes (and flooring the content box size at zero).

        child.inner_flex_basis = child.flex_basis
            - child.padding.main_axis_sum(constants.dir)
            - child.border.main_axis_sum(constants.dir);

        let padding_border_axes_sums = (child.padding + child.border).sum_axes().map(Some);

        // Note that it is important that the `parent_size` parameter in the main axis is not set for this
        // function call as it used for resolving percentages, and percentage size in an axis should not contribute
        // to a min-content contribution in that same axis. However the `parent_size` and `available_space` *should*
        // be set to their usual values in the cross axis so that wrapping content can wrap correctly.
        //
        // See https://drafts.csswg.org/css-sizing-3/#min-percentage-contribution
        // 기준 크기를 몰라 풀 수 없는 백분율 최소 크기는 `auto`가 아니라 0이다.
        let has_unresolved_min_size =
            child.min_size.main(dir).is_none() && child.min_size_uses_percentage.main(dir);
        let style_min_main_size = child
            .min_size
            .or(child
                .overflow
                .map(Overflow::maybe_into_automatic_min_size)
                .into())
            .main(dir)
            .or(has_unresolved_min_size.then_some(0.0));

        child.resolved_minimum_main_size = style_min_main_size.unwrap_or_else(|| {
            let min_content_main_size = {
                let child_available_space =
                    Size::MIN_CONTENT.with_cross(dir, cross_axis_available_space);

                debug_log!("COMPUTE CHILD MIN SIZE:");
                tree.measure_child_size(
                    child.node,
                    child_known_dimensions,
                    child_parent_size,
                    child_available_space,
                    content_sizing_mode,
                    dir.main_axis(),
                    Line::FALSE,
                )
            };

            // 4.5. Automatic Minimum Size of Flex Items
            // https://www.w3.org/TR/css-flexbox-1/#min-size-auto
            // 세로 Flex에서 높이가 `min-content` 같은 키워드면 비율로 구한 높이가 지정한 크기다.
            let keyword_ratio_height = child
                .preferred_ratio
                .filter(|_| dir.is_column() && child.size_style.height.is_sizing_keyword())
                .zip(child_known_dimensions.width)
                .map(|(ratio, width)| ratio.height_from(width));
            let clamped_min_content_size = min_content_main_size
                .maybe_clamp(ratio_min, ratio_max)
                .maybe_min(keyword_ratio_height)
                .maybe_min(child.size.main(dir))
                .maybe_min(transferred_max_size.main(dir));
            clamped_min_content_size
        });
        child.resolved_minimum_main_size = child
            .resolved_minimum_main_size
            .maybe_max(padding_border_axes_sums.main(dir));

        // Sizes transferred through the aspect ratio clamp the hypothetical main size,
        // but do not participate in resolving flexible lengths or clamping the final size.
        // https://github.com/w3c/csswg-drafts/issues/10997
        let hypothetical_inner_min_main = child
            .resolved_minimum_main_size
            .maybe_max(transferred_min_size.main(constants.dir))
            .maybe_max(padding_border_axes_sums.main(constants.dir));
        let hypothetical_inner_size = child.flex_basis.maybe_clamp(
            Some(hypothetical_inner_min_main),
            transferred_max_size.main(constants.dir),
        );
        let hypothetical_outer_size =
            hypothetical_inner_size + child.margin.main_axis_sum(constants.dir);

        child
            .hypothetical_inner_size
            .set_main(constants.dir, hypothetical_inner_size);
        child
            .hypothetical_outer_size
            .set_main(constants.dir, hypothetical_outer_size);
    }
}

/// Collect flex items into flex lines.
///
/// # [9.3. Main Size Determination](https://www.w3.org/TR/css-flexbox-1/#main-sizing)
///
/// - [**Collect flex items into flex lines**](https://www.w3.org/TR/css-flexbox-1/#algo-line-break):
///
///     - If the flex container is single-line, collect all the flex items into a single flex line.
///
///     - Otherwise, starting from the first uncollected item, collect consecutive items one by one until the first time that the next collected item would not fit into the flex container’s inner main size
///       (or until a forced break is encountered, see [§10 Fragmenting Flex Layout](https://www.w3.org/TR/css-flexbox-1/#pagination)).
///       If the very first uncollected item wouldn't fit, collect just it into the line.
///
///       For this step, the size of a flex item is its outer hypothetical main size. (**Note: This can be negative**.)
///
///       Repeat until all flex items have been collected into flex lines.
///
///       **Note that the "collect as many" line will collect zero-sized flex items onto the end of the previous line even if the last non-zero item exactly "filled up" the line**.
#[inline]
fn collect_flex_lines<'a>(
    constants: &AlgoConstants,
    available_space: Size<AvailableSpace>,
    flex_items: &'a mut Vec<FlexItem>,
) -> Vec<FlexLine<'a>> {
    if !constants.is_wrap {
        let mut lines = new_vec_with_capacity(1);
        lines.push(FlexLine {
            items: flex_items.as_mut_slice(),
            cross_size: 0.0,
            offset_cross: 0.0,
        });
        lines
    } else {
        // 자동 높이는 내용이 정하므로 조상이 넘긴 남은 높이는 줄을 나누지 않는다. 부모가 내용에서
        // 얻은 높이를 그대로 돌려준 경우도 같다. 음수 여백 때문에 중간 합이 더 커도 한 줄이다.
        let content_height = sum_axis_gaps(constants.gap.main(constants.dir), flex_items.len())
            + flex_items
                .iter()
                .map(|item| item.hypothetical_outer_size.height)
                .sum::<f32>();
        let is_content_height = !constants.known_main_size_is_definite
            && constants
                .node_inner_size
                .height
                .is_some_and(|height| (height - content_height).abs() < 1.0 / 64.0);
        let main_axis_available_space = if constants.is_row {
            available_space.width
        } else if is_content_height {
            AvailableSpace::MaxContent
        } else {
            constants
                .line_height_limit
                .map_or(AvailableSpace::MaxContent, AvailableSpace::Definite)
        };

        match main_axis_available_space {
            // If we're sizing under a max-content constraint then the flex items will never wrap
            // (at least for now - future extensions to the CSS spec may add provisions for forced wrap points)
            AvailableSpace::MaxContent => {
                let mut lines = new_vec_with_capacity(1);
                lines.push(FlexLine {
                    items: flex_items.as_mut_slice(),
                    cross_size: 0.0,
                    offset_cross: 0.0,
                });
                lines
            }
            // If flex-wrap is Wrap and we're sizing under a min-content constraint, then we take every possible wrapping opportunity
            // and place each item in it's own line
            AvailableSpace::MinContent => {
                let mut lines = new_vec_with_capacity(flex_items.len());
                let mut items = &mut flex_items[..];
                while !items.is_empty() {
                    let (line_items, rest) = items.split_at_mut(1);
                    lines.push(FlexLine {
                        items: line_items,
                        cross_size: 0.0,
                        offset_cross: 0.0,
                    });
                    items = rest;
                }
                lines
            }
            AvailableSpace::Definite(main_axis_available_space) => {
                let mut lines = new_vec_with_capacity(1);
                let mut flex_items = &mut flex_items[..];
                let main_axis_gap = constants.gap.main(constants.dir);

                while !flex_items.is_empty() {
                    // Find index of the first item in the next line
                    // (or the last item if all remaining items are in the current line)
                    let mut line_length = 0.0;
                    let index = flex_items
                        .iter()
                        .enumerate()
                        .find(|&(idx, child)| {
                            // Gaps only occur between items (not before the first one or after the last one)
                            // So first item in the line does not contribute a gap to the line length
                            let gap_contribution = if idx == 0 { 0.0 } else { main_axis_gap };
                            line_length += child.hypothetical_outer_size.main(constants.dir)
                                + gap_contribution;
                            // Chrome의 배치 단위인 1/64px보다 작은 계산 오차로는 줄을 나누지 않는다.
                            line_length - main_axis_available_space >= 1.0 / 64.0 && idx != 0
                        })
                        .map(|(idx, _)| idx)
                        .unwrap_or(flex_items.len());

                    let (items, rest) = flex_items.split_at_mut(index);
                    lines.push(FlexLine {
                        items,
                        cross_size: 0.0,
                        offset_cross: 0.0,
                    });
                    flex_items = rest;
                }
                lines
            }
        }
    }
}

/// Collect flex items into balanced flex lines (`flex-wrap: balance`), such that the largest
/// line is as small as possible.
///
/// See <https://drafts.csswg.org/css-flexbox-2/#balance-values>
#[cfg(feature = "flexbox_balance")]
fn collect_balanced_flex_lines<'a>(
    constants: &AlgoConstants,
    available_space: Size<AvailableSpace>,
    flex_items: &'a mut [FlexItem],
) -> Vec<FlexLine<'a>> {
    if flex_items.is_empty() {
        return new_vec_with_capacity(0);
    }

    // If the container's known main size is derived from its own content (and is thus indefinite)
    // then items are balanced without a size limit, matching how the container was sized under a
    // min/max-content constraint.
    let main_axis_available_space = if constants.known_main_size_is_definite {
        match constants.max_size.main(constants.dir) {
            Some(max_size) => AvailableSpace::Definite({
                let available = available_space
                    .main(constants.dir)
                    .into_option()
                    .unwrap_or(max_size);
                // If the container's main size is not definite then it is at most the max main size,
                // so the max size (and not the available space) is the limit that items wrap against.
                let available = if constants.has_definite_main_size {
                    available
                } else {
                    available.min(max_size)
                };
                available.maybe_max(constants.min_size.main(constants.dir))
            }),
            // A column container's automatic main size is content-based, so definite available space
            // handed down by an ancestor does not constrain where its lines wrap. Automatic widths
            // resolve against available space, so rows do wrap against it.
            None if !constants.dir.is_row()
                && !constants.has_definite_main_size
                && available_space.main(constants.dir).is_definite() =>
            {
                AvailableSpace::MaxContent
            }
            None => available_space.main(constants.dir),
        }
    } else {
        AvailableSpace::MaxContent
    };

    // If we're sizing under a min-content constraint then we take every possible wrapping
    // opportunity and place each item in its own line, the same as greedy wrapping (the
    // min-content main size of a multi-line container is the size of its largest item)
    if main_axis_available_space == AvailableSpace::MinContent {
        let mut lines = new_vec_with_capacity(flex_items.len());
        let mut items = &mut flex_items[..];
        while !items.is_empty() {
            let (line_items, rest) = items.split_at_mut(1);
            lines.push(FlexLine {
                items: line_items,
                cross_size: 0.0,
                offset_cross: 0.0,
            });
            items = rest;
        }
        return lines;
    }

    let line_break_size = main_axis_available_space
        .into_option()
        .unwrap_or(f32::INFINITY);
    let min_line_count = constants.line_count.unwrap_or(1) as usize;
    let item_counts = balance::balanced_line_item_counts(
        flex_items
            .iter()
            .map(|item| item.hypothetical_outer_size.main(constants.dir)),
        line_break_size,
        constants.gap.main(constants.dir),
        min_line_count,
    );

    let mut lines = new_vec_with_capacity(item_counts.len());
    let mut items = &mut flex_items[..];
    for count in item_counts {
        let (line_items, rest) = items.split_at_mut(count);
        lines.push(FlexLine {
            items: line_items,
            cross_size: 0.0,
            offset_cross: 0.0,
        });
        items = rest;
    }
    debug_assert!(items.is_empty());
    lines
}

/// Compute whether each of an item's known dimensions should be treated as definite when performing
/// layout on the item. An item's post-flexing main size is only treated as definite if the container
/// has a definite main size or the item's used flex basis is definite.
/// See <https://www.w3.org/TR/css-flexbox-1/#definite-sizes>
#[inline]
fn item_known_dimension_definiteness(constants: &AlgoConstants, item: &FlexItem) -> Size<bool> {
    let dir = constants.dir;
    // 너비와 비율로 높이를 정한 세로 Flex 항목은 내용 때문에 늘어나도 확정된 높이로 본다.
    let main_is_definite = constants.has_definite_main_size
        || item.flex_basis_is_definite
        || dir.is_column() && item.preferred_ratio.is_some();

    // An item's cross size is definite if it is stretched (it stretches to the flex line, whose
    // size is known by the time the item's final layout is performed), or if its cross size style
    // resolved to a definite size. Additionally, a non-stretched item's cross *width* is fit-content
    // sized, and a size resolved by fit-content sizing against definite available space is itself
    // definite (<https://www.w3.org/TR/css-sizing-3/#definite>). The same does not apply to cross
    // heights, which are content-based and therefore indefinite when not stretched.

    let has_cross_auto_margins =
        item.margin_is_auto.cross_start(dir) || item.margin_is_auto.cross_end(dir);
    let cross_size = item.size_style.cross(dir);
    let is_stretched = !has_cross_auto_margins
        && (cross_size.is_stretch()
            || (item.align_self == AlignSelf::STRETCH && cross_size.is_auto()));
    let cross_is_definite = is_stretched
        || item.size.cross(dir).is_some()
        || (!dir.is_row() && constants.cross_axis_available_space_is_definite);

    Size {
        width: true,
        height: true,
    }
    .with_main(dir, main_is_definite)
    .with_cross(dir, cross_is_definite)
}

/// 가로 Flex의 최소·최대 내용 너비에 항목이 더하는 바깥 너비다.
/// 늘어나지 못하는 항목은 기본 크기보다 커질 수 없고, 줄지 못하는 항목은 작아질 수 없다.
/// <https://www.w3.org/TR/css-flexbox-1/#intrinsic-item-contributions>
fn intrinsic_width_contribution(
    tree: &mut impl LayoutFlexboxContainer,
    available_space: AvailableSpace,
    constants: &AlgoConstants,
    item: &FlexItem,
) -> f32 {
    let (min_width, max_width) = item.width_limits();
    let edges = (item.padding + item.border).horizontal_axis_sum();
    let margins = item.margin.horizontal_axis_sum();
    let is_min_content = available_space == AvailableSpace::MinContent;
    let is_compressed = is_min_content && item.is_compressible;
    if is_compressed && !item.flex_basis_is_definite {
        return min_width.unwrap_or(0.0).max(edges) + margins;
    }
    let height = item.known_dimensions.height;
    let parent_size = item.parent_size(constants);
    let keyword_space = keyword_width_space(tree, item);
    // 크기 키워드인 비율 상자는 비율로 구한 너비에도 자동 최소 너비를 적용한다. `auto`와 같다.
    let keyword_ratio = item.preferred_ratio.is_some()
        && item.size.width.is_some()
        && item.size_style.width.is_sizing_keyword();
    let known = if is_compressed {
        Some(0.0)
    } else if let Some(width) = item.size.width.filter(|_| !keyword_ratio) {
        Some(width)
    } else {
        keyword_space
            .filter(|_| !keyword_ratio)
            .map(|space| measure_width(tree, item, height, true, parent_size, space))
    };
    let width = known.unwrap_or_else(|| {
        let measured = tree.measure_child_size(
            item.node,
            item.known_dimensions,
            item.parent_size(constants),
            Size {
                width: available_space,
                height: item.available_height,
            },
            SizingMode::ContentSize,
            crate::AbsoluteAxis::Horizontal,
            Line::FALSE,
        );
        // A known cross size is transferred through the item's aspect-ratio
        // and floors the measured content size
        let transferred = item.aspect_ratio.zip(height).map(|(ratio, h)| h * ratio);
        measured.maybe_max(transferred)
    });
    let width = width.maybe_clamp(min_width, max_width).max(edges);
    // 여러 줄이면 항목이 저마다 한 줄을 차지할 수 있으므로 최소 내용 너비를 그대로 쓴다.
    // Chrome은 너비가 크기 키워드인 비율 상자의 기본 크기를 여기서는 비율 없이 내용으로만 구한다.
    // `fit-content`의 자동 최소 너비도 비율로 구한 너비로 줄이지 않는다.
    let content_exceeds_ratio =
        keyword_space.is_none() && width > item.flex_basis && Some(width) > item.size.width;
    let basis_ignores_ratio = keyword_ratio && (item.flex_basis_is_auto || content_exceeds_ratio);
    let is_flexed = !(is_min_content && constants.is_wrap) && !basis_ignores_ratio;
    let inflexible = (width > item.flex_basis && item.flex_grow == 0.0)
        || (width < item.flex_basis && item.flex_shrink == 0.0);
    let width = if is_flexed && inflexible {
        item.hypothetical_inner_size.width
    } else {
        width
    };
    width + margins
}

/// 세로 Flex에서 항목의 가상 주축 크기를 더한 바깥 높이. 여러 줄이면 가장 긴 줄을 쓴다.
fn content_height(lines: &[FlexLine<'_>], constants: &AlgoConstants) -> f32 {
    let longest = lines
        .iter()
        .map(|line| {
            let items = line.items.iter();
            items
                .map(|item| item.hypothetical_outer_size.height)
                .sum::<f32>()
                + sum_axis_gaps(constants.gap.height, line.items.len())
        })
        .fold(0.0, f32_max);
    longest + constants.content_box_inset.vertical_axis_sum()
}

/// 비율로 정한 컨테이너의 높이를 내용에 맞춘 높이로 바꾼다.
fn grow_height(
    height: f32,
    known_dimensions: &mut Size<Option<f32>>,
    constants: &mut AlgoConstants,
) {
    let inner = (height - constants.content_box_inset.vertical_axis_sum()).max(0.0);
    known_dimensions.height = Some(height);
    constants.node_outer_size.height = Some(height);
    constants.node_inner_size.height = Some(inner);
}

/// 한 줄 가로 Flex에서 늘어나는 항목의 높이를 컨테이너의 높이로 정한다.
fn stretch_to_container(item: &mut FlexItem, constants: &AlgoConstants) {
    let dir = constants.dir;
    let has_auto_margin =
        item.margin_is_auto.cross_start(dir) || item.margin_is_auto.cross_end(dir);
    let height = item.size_style.height;
    let is_stretched = height.is_stretch()
        || item.align_self == AlignSelf::STRETCH && height.is_auto() && !has_auto_margin;
    let Some(container) = constants.node_inner_size.height.filter(|_| is_stretched) else {
        return;
    };
    let edges = (item.padding + item.border).vertical_axis_sum();
    let margins = item.margin.vertical_axis_sum();
    let height = (container - margins)
        .maybe_clamp(item.min_size.height, item.max_size.height)
        .max(edges);
    item.hypothetical_inner_size.height = height;
    item.hypothetical_outer_size.height = height + margins;
}

/// Determine the container's main size (if not already known)
fn determine_container_main_size(
    tree: &mut impl LayoutFlexboxContainer,
    available_space: Size<AvailableSpace>,
    lines: &[FlexLine<'_>],
    constants: &mut AlgoConstants,
) {
    let main_content_box_inset = constants.content_box_inset.main_axis_sum(constants.dir);

    let mut longest_line: f32 = 0.0;
    for line in lines {
        let mut length = sum_axis_gaps(constants.gap.main(constants.dir), line.items.len());
        for item in line.items.iter() {
            length += if constants.is_row {
                intrinsic_width_contribution(tree, available_space.width, constants, item)
            } else {
                // 높이를 정하지 않은 세로 Flex는 항목의 가상 주축 크기를 더한 만큼 높아진다.
                // <https://www.w3.org/TR/css-flexbox-1/#algo-main-container>
                item.hypothetical_outer_size.height
            };
        }
        longest_line = longest_line.max(length);
    }
    let outer_main_size = longest_line + main_content_box_inset;

    let outer_main_size = outer_main_size
        .maybe_clamp(
            constants.min_size.main(constants.dir),
            constants.max_size.main(constants.dir),
        )
        .max(main_content_box_inset - constants.scrollbar_gutter.main(constants.dir));

    // let outer_main_size = inner_main_size + constants.padding_border.main_axis_sum(constants.dir);
    let inner_main_size = f32_max(outer_main_size - main_content_box_inset, 0.0);
    constants
        .container_size
        .set_main(constants.dir, outer_main_size);
    constants
        .inner_container_size
        .set_main(constants.dir, inner_main_size);
    constants
        .node_inner_size
        .set_main(constants.dir, Some(inner_main_size));
}

/// Resolve the flexible lengths of the items within a flex line.
/// Sets the `main` component of each item's `target_size` and `outer_target_size`
///
/// # [9.7. Resolving Flexible Lengths](https://www.w3.org/TR/css-flexbox-1/#resolve-flexible-lengths)
#[inline]
fn resolve_flexible_lengths(line: &mut FlexLine, constants: &AlgoConstants) {
    let total_main_axis_gap = sum_axis_gaps(constants.gap.main(constants.dir), line.items.len());

    // 1. Determine the used flex factor. Sum the outer hypothetical main sizes of all
    //    items on the line. If the sum is less than the flex container’s inner main size,
    //    use the flex grow factor for the rest of this algorithm; otherwise, use the
    //    flex shrink factor.

    let total_hypothetical_outer_main_size = line
        .items
        .iter()
        .map(|child| child.hypothetical_outer_size.main(constants.dir))
        .sum::<f32>();
    let used_flex_factor: f32 = total_main_axis_gap + total_hypothetical_outer_main_size;
    let growing = used_flex_factor < constants.node_inner_size.main(constants.dir).unwrap_or(0.0);
    let shrinking = used_flex_factor > constants.node_inner_size.main(constants.dir).unwrap_or(0.0);
    let exactly_sized = !growing & !shrinking;

    // 2. Size inflexible items. Freeze, setting its target main size to its hypothetical main size
    //    - Any item that has a flex factor of zero
    //    - If using the flex grow factor: any item that has a flex base size
    //      greater than its hypothetical main size
    //    - If using the flex shrink factor: any item that has a flex base size
    //      smaller than its hypothetical main size

    for child in line.items.iter_mut() {
        let inner_target_size = child.hypothetical_inner_size.main(constants.dir);
        child.target_size.set_main(constants.dir, inner_target_size);

        if exactly_sized
            || (growing && child.flex_grow == 0.0)
            || (shrinking && child.flex_shrink == 0.0)
            || (growing && child.flex_basis > child.hypothetical_inner_size.main(constants.dir))
            || (shrinking && child.flex_basis < child.hypothetical_inner_size.main(constants.dir))
        {
            child.frozen = true;
            let outer_target_size = inner_target_size + child.margin.main_axis_sum(constants.dir);
            child
                .outer_target_size
                .set_main(constants.dir, outer_target_size);
        }
    }

    if exactly_sized {
        return;
    }

    // 3. Calculate initial free space. Sum the outer sizes of all items on the line,
    //    and subtract this from the flex container’s inner main size. For frozen items,
    //    use their outer target main size; for other items, use their outer flex base size.

    let used_space: f32 = total_main_axis_gap
        + line
            .items
            .iter()
            .map(|child| {
                if child.frozen {
                    child.outer_target_size.main(constants.dir)
                } else {
                    child.flex_basis + child.margin.main_axis_sum(constants.dir)
                }
            })
            .sum::<f32>();

    let initial_free_space = constants
        .node_inner_size
        .main(constants.dir)
        .maybe_sub(used_space)
        .unwrap_or(0.0);

    // 4. Loop

    loop {
        // a. Check for flexible items. If all the flex items on the line are frozen,
        //    free space has been distributed; exit this loop.

        if line.items.iter().all(|child| child.frozen) {
            break;
        }

        // b. Calculate the remaining free space as for initial free space, above.
        //    If the sum of the unfrozen flex items’ flex factors is less than one,
        //    multiply the initial free space by this sum. If the magnitude of this
        //    value is less than the magnitude of the remaining free space, use this
        //    as the remaining free space.

        let used_space: f32 = total_main_axis_gap
            + line
                .items
                .iter()
                .map(|child| {
                    if child.frozen {
                        child.outer_target_size.main(constants.dir)
                    } else {
                        child.flex_basis + child.margin.main_axis_sum(constants.dir)
                    }
                })
                .sum::<f32>();

        let mut unfrozen: Vec<&mut FlexItem> = line
            .items
            .iter_mut()
            .filter(|child| !child.frozen)
            .collect();

        let (sum_flex_grow, sum_flex_shrink): (f32, f32) =
            unfrozen
                .iter()
                .fold((0.0, 0.0), |(flex_grow, flex_shrink), item| {
                    (flex_grow + item.flex_grow, flex_shrink + item.flex_shrink)
                });

        let free_space = if growing && sum_flex_grow < 1.0 {
            (initial_free_space * sum_flex_grow).maybe_min(
                constants
                    .node_inner_size
                    .main(constants.dir)
                    .maybe_sub(used_space),
            )
        } else if shrinking && sum_flex_shrink < 1.0 {
            (initial_free_space * sum_flex_shrink).maybe_max(
                constants
                    .node_inner_size
                    .main(constants.dir)
                    .maybe_sub(used_space),
            )
        } else {
            (constants
                .node_inner_size
                .main(constants.dir)
                .maybe_sub(used_space))
            .unwrap_or(used_flex_factor - used_space)
        };

        // c. Distribute free space proportional to the flex factors.
        //    - If the remaining free space is zero
        //        Do Nothing
        //    - If using the flex grow factor
        //        Find the ratio of the item’s flex grow factor to the sum of the
        //        flex grow factors of all unfrozen items on the line. Set the item’s
        //        target main size to its flex base size plus a fraction of the remaining
        //        free space proportional to the ratio.
        //    - If using the flex shrink factor
        //        For every unfrozen item on the line, multiply its flex shrink factor by
        //        its inner flex base size, and note this as its scaled flex shrink factor.
        //        Find the ratio of the item’s scaled flex shrink factor to the sum of the
        //        scaled flex shrink factors of all unfrozen items on the line. Set the item’s
        //        target main size to its flex base size minus a fraction of the absolute value
        //        of the remaining free space proportional to the ratio. Note this may result
        //        in a negative inner main size; it will be corrected in the next step.
        //    - Otherwise
        //        Do Nothing

        if free_space.is_normal() {
            if growing && sum_flex_grow > 0.0 {
                for child in &mut unfrozen {
                    child.target_size.set_main(
                        constants.dir,
                        child.flex_basis + free_space * (child.flex_grow / sum_flex_grow),
                    );
                }
            } else if shrinking && sum_flex_shrink > 0.0 {
                let sum_scaled_shrink_factor: f32 = unfrozen
                    .iter()
                    .map(|child| child.inner_flex_basis * child.flex_shrink)
                    .sum();

                if sum_scaled_shrink_factor > 0.0 {
                    for child in &mut unfrozen {
                        let scaled_shrink_factor = child.inner_flex_basis * child.flex_shrink;
                        child.target_size.set_main(
                            constants.dir,
                            child.flex_basis
                                + free_space * (scaled_shrink_factor / sum_scaled_shrink_factor),
                        )
                    }
                }
            }
        }

        // d. Fix min/max violations. Clamp each non-frozen item’s target main size by its
        //    used min and max main sizes and floor its content-box size at zero. If the
        //    item’s target main size was made smaller by this, it’s a max violation.
        //    If the item’s target main size was made larger by this, it’s a min violation.

        let total_violation = unfrozen.iter_mut().fold(0.0, |acc, child| -> f32 {
            let resolved_min_main: Option<f32> = child.resolved_minimum_main_size.into();
            let max_main = child.max_size.main(constants.dir);
            let clamped = child
                .target_size
                .main(constants.dir)
                .maybe_clamp(resolved_min_main, max_main)
                .max(0.0);
            child.violation = clamped - child.target_size.main(constants.dir);
            child.target_size.set_main(constants.dir, clamped);
            child.outer_target_size.set_main(
                constants.dir,
                child.target_size.main(constants.dir) + child.margin.main_axis_sum(constants.dir),
            );

            acc + child.violation
        });

        // e. Freeze over-flexed items. The total violation is the sum of the adjustments
        //    from the previous step ∑(clamped size - unclamped size). If the total violation is:
        //    - Zero
        //        Freeze all items.
        //    - Positive
        //        Freeze all the items with min violations.
        //    - Negative
        //        Freeze all the items with max violations.

        for child in &mut unfrozen {
            match total_violation {
                v if v > 0.0 => child.frozen = child.violation > 0.0,
                v if v < 0.0 => child.frozen = child.violation < 0.0,
                _ => child.frozen = true,
            }
        }

        // f. Return to the start of this loop.
    }
}

/// Determine the hypothetical cross size of each item.
///
/// # [9.4. Cross Size Determination](https://www.w3.org/TR/css-flexbox-1/#cross-sizing)
///
/// - [**Determine the hypothetical cross size of each item**](https://www.w3.org/TR/css-flexbox-1/#algo-cross-item)
///   by performing layout with the used main size and the available space, treating auto as fit-content.
#[inline]
fn determine_hypothetical_cross_size(
    tree: &mut impl LayoutFlexboxContainer,
    line: &mut FlexLine,
    constants: &AlgoConstants,
    available_space: Size<AvailableSpace>,
) {
    for child in line.items.iter_mut() {
        let padding_border_sum = (child.padding + child.border).cross_axis_sum(constants.dir);

        // The available space passed to the child excludes the child's margins
        let child_available_main = (constants.container_size.main(constants.dir)
            - child.margin.main_axis_sum(constants.dir))
        .max(0.0)
        .into();

        // Sizes transferred through the aspect ratio clamp the hypothetical cross size
        // https://github.com/w3c/csswg-drafts/issues/10997
        let width_is_known = constants.node_inner_size.width.is_some();
        let (transferred_min_cross, transferred_max_cross) = if constants.is_column {
            child.width_limits()
        } else {
            let transfer = |size: Size<Option<f32>>| {
                size.maybe_apply_aspect_ratio(child.aspect_ratio)
                    .cross(constants.dir)
            };
            (transfer(child.min_size), transfer(child.max_size))
        };

        let child_cross = child
            .size
            .cross(constants.dir)
            .maybe_clamp(transferred_min_cross, transferred_max_cross)
            .maybe_max(padding_border_sum);

        let child_available_cross = available_space
            .cross(constants.dir)
            .map_definite_value(|val| {
                (constants.divided_cross_space(val) - child.margin.cross_axis_sum(constants.dir))
                    .max(0.0)
            })
            .maybe_clamp(transferred_min_cross, transferred_max_cross)
            .maybe_max(padding_border_sum);

        // A cross size that is a sizing keyword (min-content, max-content, fit-content,
        // fit-content(...)) determines the available space constraint the item is measured under.
        // The `stretch` keyword is not resolved here: it stretches to the flex line, which is
        // handled in `determine_used_cross_size`
        let cross_stretch_size = constants
            .node_inner_size
            .cross(constants.dir)
            .map(|val| constants.divided_cross_space(val))
            .maybe_sub(child.margin.cross_axis_sum(constants.dir))
            .maybe_max(0.0);
        let child_available_cross = match resolve_sizing_keyword(
            child.size_style.cross(constants.dir),
            cross_stretch_size,
            constants.node_inner_size.cross(constants.dir),
            |val, basis| tree.calc(val, basis),
        ) {
            // 비율이 있으면 주축에서 정한 높이로 너비를 구하므로 키워드에 맞춰 재지 않는다.
            Some(SizingKeywordResolution::Measure(_))
                if constants.is_column && width_is_known && child.preferred_ratio.is_some() =>
            {
                child_available_cross
            }
            Some(SizingKeywordResolution::Measure(available)) => available,
            _ => child_available_cross,
        };

        // 세로 Flex가 자신의 내재 너비를 잴 때는 항목을 늘리기 전이므로 항목의 `height`를 쓴다.
        // 이미지처럼 비율이 있는 항목은 늘 정해진 높이에서 너비를 얻는다.
        let mut known_dimensions_are_definite = item_known_dimension_definiteness(constants, child);
        let measured_height = if width_is_known || child.aspect_ratio.is_some() {
            child.target_size.height.into()
        } else {
            known_dimensions_are_definite.height = true;
            child
                .size
                .height
                .maybe_clamp(child.min_size.height, child.max_size.height)
        };

        let is_compressed = child.is_compressible
            && !width_is_known
            && available_space.width == AvailableSpace::MinContent;
        let child_cross = if is_compressed {
            let min = transferred_min_cross.unwrap_or(0.0);
            Some(min.max(padding_border_sum))
        } else {
            child_cross
        };

        let child_inner_cross = child_cross.unwrap_or_else(|| {
            tree.compute_child_layout(
                child.node,
                LayoutInput {
                    run_mode: RunMode::ComputeSize,
                    sizing_mode: SizingMode::ContentSize,
                    axis: constants.dir.cross_axis().into(),
                    known_dimensions: Size {
                        width: if constants.is_row {
                            child.target_size.width.into()
                        } else {
                            child_cross
                        },
                        height: if constants.is_row {
                            child_cross
                        } else {
                            measured_height
                        },
                    },
                    known_dimensions_are_definite,
                    parent_size: child.parent_size(constants),
                    available_space: Size {
                        width: if constants.is_row {
                            child_available_main
                        } else {
                            child_available_cross
                        },
                        height: if constants.is_row {
                            child_available_cross
                        } else {
                            child_available_main
                        },
                    },
                    vertical_margins_are_collapsible: Line::FALSE,
                },
            )
            .size
            .get_abs(constants.dir.cross_axis())
            .maybe_clamp(transferred_min_cross, transferred_max_cross)
            .max(padding_border_sum)
        });
        let child_outer_cross = child_inner_cross + child.margin.cross_axis_sum(constants.dir);

        child
            .hypothetical_inner_size
            .set_cross(constants.dir, child_inner_cross);
        child
            .hypothetical_outer_size
            .set_cross(constants.dir, child_outer_cross);
    }
}

/// Calculate the base lines of the children.
#[inline]
fn calculate_children_base_lines(
    tree: &mut impl LayoutFlexboxContainer,
    node_size: Size<Option<f32>>,
    available_space: Size<AvailableSpace>,
    flex_lines: &mut [FlexLine],
    constants: &AlgoConstants,
) {
    // 세로 Flex에서는 기준선이 교차축과 수직이다. Chrome처럼 항목의 시작 여백을 기준선으로 삼아
    // 테두리의 시작 쪽을 맞춘다.
    if constants.is_column {
        let is_rtl = constants.layout_direction.is_rtl();
        for item in flex_lines.iter_mut().flat_map(|line| line.items.iter_mut()) {
            item.baseline = if is_rtl {
                item.margin.right
            } else {
                item.margin.left
            };
        }
        return;
    }

    for line in flex_lines {
        // If a flex line has one or zero items participating in baseline alignment then baseline alignment is a no-op so we skip
        let line_baseline_child_count = line
            .items
            .iter()
            .filter(|child| child.participates_in_baseline_alignment(constants.dir))
            .count();
        if line_baseline_child_count <= 1 {
            continue;
        }

        for child in line.items.iter_mut() {
            // Only calculate baselines for children participating in baseline alignment
            if !child.participates_in_baseline_alignment(constants.dir) {
                continue;
            }

            // 마지막 배치처럼 비율로 구한 높이는 항목이 직접 정하게 해서 자식 백분율의 기준을 맞춘다.
            let has_ratio_height = child.has_ratio_height(constants);
            let measured_size_and_baselines = tree.compute_child_layout(
                child.node,
                LayoutInput {
                    run_mode: RunMode::MeasureBaselines,
                    sizing_mode: if has_ratio_height {
                        SizingMode::InherentSize
                    } else {
                        SizingMode::ContentSize
                    },
                    axis: RequestedAxis::Both,
                    known_dimensions: Size {
                        width: if constants.is_row {
                            child.target_size.width.into()
                        } else {
                            child.hypothetical_inner_size.width.into()
                        },
                        height: if has_ratio_height {
                            None
                        } else if constants.is_row {
                            child.hypothetical_inner_size.height.into()
                        } else {
                            child.target_size.height.into()
                        },
                    },
                    known_dimensions_are_definite: item_known_dimension_definiteness(
                        constants, child,
                    ),
                    parent_size: child.parent_size(constants),
                    // The available space passed to the child excludes the child's margins
                    available_space: Size {
                        width: if constants.is_row {
                            constants.container_size.width.into()
                        } else {
                            available_space.width.maybe_set(node_size.width)
                        },
                        height: if constants.is_row {
                            available_space.height.maybe_set(node_size.height)
                        } else {
                            constants.container_size.height.into()
                        },
                    }
                    .maybe_sub(child.margin.sum_axes())
                    .maybe_max(Size::ZERO),
                    vertical_margins_are_collapsible: Line::FALSE,
                },
            );

            let lines = measured_size_and_baselines.baselines;
            let baseline = if child.uses_last_baseline() {
                lines.last.or(lines.first)
            } else {
                lines.first
            };
            let height = measured_size_and_baselines.size.height;

            // Scroll containers' baselines are determined from their content as if scrolled to the
            // initial position, but are additionally clamped to their border box.
            // See https://github.com/w3c/csswg-drafts/issues/7660
            let baseline = if child.overflow.y.is_scroll_container() {
                baseline.unwrap_or(height).min(height).max(0.0)
            } else {
                baseline.unwrap_or(height)
            };

            child.baseline = baseline + child.margin.top;
        }
    }
}

/// Calculate the cross size of each flex line.
///
/// # [9.4. Cross Size Determination](https://www.w3.org/TR/css-flexbox-1/#cross-sizing)
///
/// - [**Calculate the cross size of each flex line**](https://www.w3.org/TR/css-flexbox-1/#algo-cross-line).
#[inline]
fn calculate_cross_size(
    flex_lines: &mut [FlexLine],
    node_size: Size<Option<f32>>,
    constants: &AlgoConstants,
) {
    // If the flex container is single-line and has a definite cross size,
    // the cross size of the flex line is the flex container’s inner cross size.
    if !constants.is_wrap && node_size.cross(constants.dir).is_some() {
        let cross_axis_padding_border = constants.content_box_inset.cross_axis_sum(constants.dir);
        let cross_min_size = constants.min_size.cross(constants.dir);
        let cross_max_size = constants.max_size.cross(constants.dir);
        flex_lines[0].cross_size = node_size
            .cross(constants.dir)
            .maybe_clamp(cross_min_size, cross_max_size)
            .maybe_sub(cross_axis_padding_border)
            .maybe_max(0.0)
            .unwrap_or(0.0);
    } else {
        // Otherwise, for each flex line:
        //
        //    1. Collect all the flex items whose inline-axis is parallel to the main-axis, whose
        //       align-self is baseline, and whose cross-axis margins are both non-auto. Find the
        //       largest of the distances between each item’s baseline and its hypothetical outer
        //       cross-start edge, and the largest of the distances between each item’s baseline
        //       and its hypothetical outer cross-end edge, and sum these two values.

        //    2. Among all the items not collected by the previous step, find the largest
        //       outer hypothetical cross size.

        //    3. The used cross-size of the flex line is the largest of the numbers found in the
        //       previous two steps and zero.
        for line in flex_lines.iter_mut() {
            let groups = BaselineGroups::measure(line.items, constants.dir, |item| {
                item.hypothetical_outer_size.cross(constants.dir)
            });
            line.cross_size = line
                .items
                .iter()
                .map(|child| {
                    if child.participates_in_baseline_alignment(constants.dir) {
                        let group = usize::from(child.uses_last_baseline());
                        groups.above[group] + groups.below[group]
                    } else {
                        child.hypothetical_outer_size.cross(constants.dir)
                    }
                })
                .fold(0.0, |acc, x| acc.max(x));
        }

        // If the flex container is single-line, then clamp the line’s cross-size to be within the container’s computed min and max cross sizes.
        // Note that if CSS 2.1’s definition of min/max-width/height applied more generally, this behavior would fall out automatically.
        if !constants.is_wrap {
            let cross_axis_padding_border =
                constants.content_box_inset.cross_axis_sum(constants.dir);
            let cross_min_size = constants.min_size.cross(constants.dir);
            let cross_max_size = constants.max_size.cross(constants.dir);
            flex_lines[0].cross_size = flex_lines[0].cross_size.maybe_clamp(
                cross_min_size.maybe_sub(cross_axis_padding_border),
                cross_max_size.maybe_sub(cross_axis_padding_border),
            );
        }
    }
}

/// Handle 'align-content: stretch'.
///
/// # [9.4. Cross Size Determination](https://www.w3.org/TR/css-flexbox-1/#cross-sizing)
///
/// - [**Handle 'align-content: stretch'**](https://www.w3.org/TR/css-flexbox-1/#algo-line-stretch). If the flex container has a definite cross size, align-content is stretch,
///   and the sum of the flex lines' cross sizes is less than the flex container’s inner cross size,
///   increase the cross size of each flex line by equal amounts such that the sum of their cross sizes exactly equals the flex container’s inner cross size.
#[inline]
fn handle_align_content_stretch(
    flex_lines: &mut [FlexLine],
    node_size: Size<Option<f32>>,
    constants: &AlgoConstants,
) {
    if constants.align_content == AlignContent::STRETCH {
        let cross_axis_padding_border = constants.content_box_inset.cross_axis_sum(constants.dir);
        let cross_min_size = constants.min_size.cross(constants.dir);
        let cross_max_size = constants.max_size.cross(constants.dir);
        let container_min_inner_cross = node_size
            .cross(constants.dir)
            .or(cross_min_size)
            .maybe_clamp(cross_min_size, cross_max_size)
            .maybe_sub(cross_axis_padding_border)
            .maybe_max(0.0)
            .unwrap_or(0.0);

        let total_cross_axis_gap =
            sum_axis_gaps(constants.gap.cross(constants.dir), flex_lines.len());
        let lines_total_cross: f32 =
            flex_lines.iter().map(|line| line.cross_size).sum::<f32>() + total_cross_axis_gap;

        if lines_total_cross < container_min_inner_cross {
            let remaining = container_min_inner_cross - lines_total_cross;
            let addition = remaining / flex_lines.len() as f32;
            flex_lines
                .iter_mut()
                .for_each(|line| line.cross_size += addition);
        }
    }
}

/// Determine the used cross size of each flex item.
///
/// # [9.4. Cross Size Determination](https://www.w3.org/TR/css-flexbox-1/#cross-sizing)
///
/// - [**Determine the used cross size of each flex item**](https://www.w3.org/TR/css-flexbox-1/#algo-stretch). If a flex item has align-self: stretch, its computed cross size property is auto,
///   and neither of its cross-axis margins are auto, the used outer cross size is the used cross size of its flex line, clamped according to the item’s used min and max cross sizes.
///   Otherwise, the used cross size is the item’s hypothetical cross size.
///
///   If the flex item has align-self: stretch, redo layout for its contents, treating this used size as its definite cross size so that percentage-sized children can be resolved.
///
///   **Note that this step does not affect the main size of the flex item, even if it has an intrinsic aspect ratio**.
#[inline]
fn determine_used_cross_size(
    tree: &mut impl LayoutFlexboxContainer,
    flex_lines: &mut [FlexLine],
    constants: &AlgoConstants,
) {
    for line in flex_lines {
        let line_cross_size = line.cross_size;

        for child in line.items.iter_mut() {
            // A cross size of `stretch` stretches to the flex line like align-self: stretch
            // (but regardless of the alignment style)
            let cross_size = child.size_style.cross(constants.dir);
            let is_stretched = !child.margin_is_auto.cross_start(constants.dir)
                && !child.margin_is_auto.cross_end(constants.dir)
                && (cross_size.is_stretch()
                    || (child.align_self == AlignSelf::STRETCH && cross_size.is_auto()));
            // 여러 줄 세로 Flex에서는 줄이 컨테이너보다 넓을 수 있다. 너비가 내용에 맞는 항목은
            // 높이를 그대로 두고 자기 줄의 너비에 다시 맞춘다.
            let fits_line = constants.is_column
                && constants.is_wrap
                && child.size.width.is_none()
                && child.aspect_ratio.is_none()
                && keyword_width_space(tree, child).is_none();
            let available_cross =
                (line_cross_size - child.margin.cross_axis_sum(constants.dir)).max(0.0);
            let target_cross_size = if is_stretched {
                let child_style = tree.get_flexbox_child_style(child.node);
                // For some reason this particular usage of max_width is an exception to the rule that max_width's transfer
                // using the aspect_ratio (if set). Both Chrome and Firefox agree on this. And reading the spec, it seems like
                // a reasonable interpretation. Although it seems to me that the spec *should* apply aspect_ratio here.
                // Percentage padding and border resolve against the container's inline size
                // (its width) on all four sides, not against its height for the top/bottom sides
                let padding = child_style
                    .padding()
                    .resolve_or_zero(constants.node_inner_size.width, |val, basis| {
                        tree.calc(val, basis)
                    });
                let border = child_style
                    .border()
                    .resolve_or_zero(constants.node_inner_size.width, |val, basis| {
                        tree.calc(val, basis)
                    });
                let pb_sum = (padding + border).sum_axes();
                let box_sizing_adjustment = if child_style.box_sizing() == BoxSizing::ContentBox {
                    pb_sum
                } else {
                    Size::ZERO
                };

                let max_size_ignoring_aspect_ratio = child_style
                    .max_size()
                    .maybe_resolve(child.parent_size(constants), |val, basis| {
                        tree.calc(val, basis)
                    })
                    .maybe_add(box_sizing_adjustment);

                available_cross.maybe_clamp(
                    child.min_size.cross(constants.dir),
                    max_size_ignoring_aspect_ratio.cross(constants.dir),
                )
            } else if fits_line {
                measure_width(
                    tree,
                    child,
                    child.target_size.height.into(),
                    item_known_dimension_definiteness(constants, child).height,
                    child.parent_size(constants),
                    AvailableSpace::Definite(available_cross),
                )
            } else {
                child.hypothetical_inner_size.cross(constants.dir)
            };
            child
                .target_size
                .set_cross(constants.dir, target_cross_size);

            child.outer_target_size.set_cross(
                constants.dir,
                child.target_size.cross(constants.dir) + child.margin.cross_axis_sum(constants.dir),
            );
        }
    }
}

/// Distribute any remaining free space.
///
/// # [9.5. Main-Axis Alignment](https://www.w3.org/TR/css-flexbox-1/#main-alignment)
///
/// - [**Distribute any remaining free space**](https://www.w3.org/TR/css-flexbox-1/#algo-main-align). For each flex line:
///
///   1. If the remaining free space is positive and at least one main-axis margin on this line is `auto`, distribute the free space equally among these margins.
///      Otherwise, set all `auto` margins to zero.
///
///   2. Align the items along the main-axis per `justify-content`.
#[inline]
fn distribute_remaining_free_space(flex_lines: &mut [FlexLine], constants: &AlgoConstants) {
    for line in flex_lines {
        let total_main_axis_gap =
            sum_axis_gaps(constants.gap.main(constants.dir), line.items.len());
        let used_space: f32 = total_main_axis_gap
            + line
                .items
                .iter()
                .map(|child| child.outer_target_size.main(constants.dir))
                .sum::<f32>();
        let mut free_space = constants.inner_container_size.main(constants.dir) - used_space;
        let mut num_auto_margins = 0;

        for child in line.items.iter_mut() {
            if child.margin_is_auto.main_start(constants.dir) {
                num_auto_margins += 1;
            }
            if child.margin_is_auto.main_end(constants.dir) {
                num_auto_margins += 1;
            }
        }

        if free_space > 0.0 && num_auto_margins > 0 {
            let margin = free_space / num_auto_margins as f32;

            for child in line.items.iter_mut() {
                if child.margin_is_auto.main_start(constants.dir) {
                    if constants.is_row {
                        child.margin.left = margin;
                    } else {
                        child.margin.top = margin;
                    }
                }
                if child.margin_is_auto.main_end(constants.dir) {
                    if constants.is_row {
                        child.margin.right = margin;
                    } else {
                        child.margin.bottom = margin;
                    }
                }
            }

            // The auto margins have absorbed all of the free space, leaving none for `justify-content`
            free_space = 0.0;
        }

        let num_items = line.items.len();
        let layout_reverse = constants.dir.is_reverse();
        let gap = constants.gap.main(constants.dir);
        let justify_content_mode =
            apply_alignment_fallback(free_space, num_items, constants.justify_content);

        let justify_item = |(i, child): (usize, &mut FlexItem)| {
            child.offset_main = compute_alignment_offset(
                free_space,
                num_items,
                gap,
                justify_content_mode,
                layout_reverse,
                i == 0,
            );
        };

        if layout_reverse {
            line.items
                .iter_mut()
                .rev()
                .enumerate()
                .for_each(justify_item);
        } else {
            line.items.iter_mut().enumerate().for_each(justify_item);
        }
    }
}

/// Resolve cross-axis `auto` margins.
///
/// # [9.6. Cross-Axis Alignment](https://www.w3.org/TR/css-flexbox-1/#cross-alignment)
///
/// - [**Resolve cross-axis `auto` margins**](https://www.w3.org/TR/css-flexbox-1/#algo-cross-margins).
///   If a flex item has auto cross-axis margins:
///
///   - If its outer cross size (treating those auto margins as zero) is less than the cross size of its flex line,
///     distribute the difference in those sizes equally to the auto margins.
///
///   - Otherwise, if the block-start or inline-start margin (whichever is in the cross axis) is auto, set it to zero.
///     Set the opposite margin so that the outer cross size of the item equals the cross size of its flex line.
#[inline]
fn resolve_cross_axis_auto_margins(flex_lines: &mut [FlexLine], constants: &AlgoConstants) {
    for line in flex_lines {
        let line_cross_size = line.cross_size;
        // 줄 너비에 다시 맞추기 전의 크기로 묶음을 정한다. 줄의 크기를 정할 때와 같은 값이다.
        let groups = BaselineGroups::measure(line.items, constants.dir, |item| {
            item.hypothetical_outer_size.cross(constants.dir)
        });

        for child in line.items.iter_mut() {
            let free_space = line_cross_size - child.outer_target_size.cross(constants.dir);
            // 줄보다 큰 항목의 자동 여백은 0이다. 음수로 두면 부모에 넘기는 기준선이 어긋난다.
            let auto_margin = free_space.max(0.0);

            if child.margin_is_auto.cross_start(constants.dir)
                && child.margin_is_auto.cross_end(constants.dir)
            {
                if constants.is_row {
                    child.margin.top = auto_margin / 2.0;
                    child.margin.bottom = auto_margin / 2.0;
                } else {
                    child.margin.left = auto_margin / 2.0;
                    child.margin.right = auto_margin / 2.0;
                }
            } else if child.margin_is_auto.cross_start(constants.dir) {
                if constants.is_row {
                    child.margin.top = auto_margin;
                } else {
                    child.margin.left = auto_margin;
                }
            } else if child.margin_is_auto.cross_end(constants.dir) {
                if constants.is_row {
                    child.margin.bottom = auto_margin;
                } else {
                    child.margin.right = auto_margin;
                }
            } else {
                // 14. Align all flex items along the cross-axis.
                child.offset_cross =
                    align_flex_items_along_cross_axis(child, free_space, &groups, constants);
            }
        }
    }
}

/// Align all flex items along the cross-axis.
///
/// # [9.6. Cross-Axis Alignment](https://www.w3.org/TR/css-flexbox-1/#cross-alignment)
///
/// - [**Align all flex items along the cross-axis**](https://www.w3.org/TR/css-flexbox-1/#algo-cross-align) per `align-self`,
///   if neither of the item's cross-axis margins are `auto`.
#[inline]
fn align_flex_items_along_cross_axis(
    child: &FlexItem,
    free_space: f32,
    groups: &BaselineGroups,
    constants: &AlgoConstants,
) -> f32 {
    let cross_axis_should_reverse =
        constants.is_column && matches!(constants.layout_direction, Direction::Rtl);

    // If align-self uses a "safe" overflow-position keyword and the item would overflow its
    // line cross size, fall back to logical Start to avoid data loss. See CSS Box Alignment 3
    // §4.3 <https://www.w3.org/TR/css-align-3/#overflow-values>. Otherwise, drop the safety
    // field so the match below operates on a bare keyword and stays exhaustive.
    // Grid의 `last baseline`은 안전 정렬이지만 Flex에서는 넘쳐도 끝 쪽에 맞춘다.
    let is_safe = child.align_self.is_safe() && !child.uses_last_baseline();
    let align_keyword = if is_safe && free_space < 0.0 {
        AlignItemsKeyword::Start
    } else {
        child.align_self.keyword
    };

    match align_keyword {
        AlignItemsKeyword::Start => {
            if cross_axis_should_reverse {
                free_space
            } else {
                0.0
            }
        }
        AlignItemsKeyword::FlexStart => {
            if constants.is_wrap_reverse ^ cross_axis_should_reverse {
                free_space
            } else {
                0.0
            }
        }
        AlignItemsKeyword::End => {
            if cross_axis_should_reverse {
                0.0
            } else {
                free_space
            }
        }
        AlignItemsKeyword::FlexEnd => {
            if constants.is_wrap_reverse ^ cross_axis_should_reverse {
                0.0
            } else {
                free_space
            }
        }
        AlignItemsKeyword::Center => free_space / 2.0,
        AlignItemsKeyword::Baseline | AlignItemsKeyword::LastBaseline => {
            let group = usize::from(child.uses_last_baseline());
            let offset = if constants.is_wrap_reverse ^ child.uses_last_baseline() {
                let line_cross_size = free_space + child.outer_target_size.cross(constants.dir);
                line_cross_size - groups.below[group] - child.baseline
            } else {
                groups.above[group] - child.baseline
            };
            if cross_axis_should_reverse {
                free_space - offset
            } else {
                offset
            }
        }
        AlignItemsKeyword::Stretch => {
            if constants.is_wrap_reverse ^ cross_axis_should_reverse {
                free_space
            } else {
                0.0
            }
        }
        // Normal is resolved to Stretch, and SelfStart/SelfEnd are resolved to Start/End
        // against the item's own direction when flex items are generated.
        AlignItemsKeyword::Normal | AlignItemsKeyword::SelfStart | AlignItemsKeyword::SelfEnd => {
            unreachable!()
        }
    }
}

/// Determine the flex container’s used cross size.
///
/// # [9.6. Cross-Axis Alignment](https://www.w3.org/TR/css-flexbox-1/#cross-alignment)
///
/// - [**Determine the flex container’s used cross size**](https://www.w3.org/TR/css-flexbox-1/#algo-cross-container):
///
///     - If the cross size property is a definite size, use that, clamped by the used min and max cross sizes of the flex container.
///
///     - Otherwise, use the sum of the flex lines' cross sizes, clamped by the used min and max cross sizes of the flex container.
#[inline]
#[must_use]
fn determine_container_cross_size(
    flex_lines: &[FlexLine],
    node_size: Size<Option<f32>>,
    constants: &mut AlgoConstants,
) -> f32 {
    let total_cross_axis_gap = sum_axis_gaps(constants.gap.cross(constants.dir), flex_lines.len());
    let total_line_cross_size: f32 = flex_lines.iter().map(|line| line.cross_size).sum::<f32>();

    let padding_border_sum = constants.content_box_inset.cross_axis_sum(constants.dir);
    let cross_scrollbar_gutter = constants.scrollbar_gutter.cross(constants.dir);
    let min_cross_size = constants.min_size.cross(constants.dir);
    let max_cross_size = constants.max_size.cross(constants.dir);
    let outer_container_size = node_size
        .cross(constants.dir)
        .unwrap_or(total_line_cross_size + total_cross_axis_gap + padding_border_sum)
        .maybe_clamp(min_cross_size, max_cross_size)
        .max(padding_border_sum - cross_scrollbar_gutter);
    let inner_container_size = f32_max(outer_container_size - padding_border_sum, 0.0);

    constants
        .container_size
        .set_cross(constants.dir, outer_container_size);
    constants
        .inner_container_size
        .set_cross(constants.dir, inner_container_size);

    total_line_cross_size
}

/// Align all flex lines per `align-content`.
///
/// # [9.6. Cross-Axis Alignment](https://www.w3.org/TR/css-flexbox-1/#cross-alignment)
///
/// - [**Align all flex lines**](https://www.w3.org/TR/css-flexbox-1/#algo-line-align) per `align-content`.
#[inline]
fn align_flex_lines_per_align_content(
    flex_lines: &mut [FlexLine],
    constants: &AlgoConstants,
    total_cross_size: f32,
) {
    let num_lines = flex_lines.len();
    let gap = constants.gap.cross(constants.dir);
    let total_cross_axis_gap = sum_axis_gaps(gap, num_lines);
    let free_space = constants.inner_container_size.cross(constants.dir)
        - total_cross_size
        - total_cross_axis_gap;

    let align_content_mode =
        apply_alignment_fallback(free_space, num_lines, constants.align_content);

    let align_line = |(i, line): (usize, &mut FlexLine)| {
        line.offset_cross = compute_alignment_offset(
            free_space,
            num_lines,
            gap,
            align_content_mode,
            constants.is_wrap_reverse,
            i == 0,
        );
    };

    if constants.is_wrap_reverse {
        flex_lines.iter_mut().rev().enumerate().for_each(align_line);
    } else {
        flex_lines.iter_mut().enumerate().for_each(align_line);
    }
}

/// Calculates the layout for a flex-item
#[allow(clippy::too_many_arguments)]
fn calculate_flex_item(
    tree: &mut impl LayoutFlexboxContainer,
    item: &mut FlexItem,
    paint_order: &mut u32,
    total_offset_main: &mut f32,
    total_offset_cross: f32,
    line_offset_cross: f32,
    #[cfg(feature = "content_size")] total_overflow_rect: &mut Rect<f32>,
    #[cfg(feature = "content_size")] border: Rect<f32>,
    constants: &AlgoConstants,
) {
    let container_size = constants.container_size;
    let node_inner_size = item.parent_size(constants);
    let direction = constants.dir;
    let layout_direction = constants.layout_direction;
    let item_known_dimension_definiteness = item_known_dimension_definiteness(constants, item);
    let mut known_dimensions = item.target_size.map(Some);
    // Chrome은 비율이 있는 항목을 줄에 맞춰 늘여도 높이가 그대로면 자식 백분율을 비율 높이로 둔다.
    let is_stretched_to_container = constants.has_definite_cross_size
        && !constants.is_wrap
        && item.align_self == AlignSelf::STRETCH
        && !item.margin_is_auto.cross_start(direction)
        && !item.margin_is_auto.cross_end(direction);
    let has_own_height = item.has_ratio_height(constants)
        && !is_stretched_to_container
        && (item.target_size.height - item.hypothetical_inner_size.height).abs() < 1.0 / 64.0;
    let mut sizing_mode = SizingMode::ContentSize;
    if has_own_height {
        known_dimensions.height = None;
        sizing_mode = SizingMode::InherentSize;
    }
    let mut layout_output = tree.compute_child_layout(
        item.node,
        LayoutInput {
            run_mode: RunMode::PerformLayout,
            sizing_mode,
            axis: RequestedAxis::Both,
            known_dimensions,
            known_dimensions_are_definite: item_known_dimension_definiteness,
            parent_size: node_inner_size,
            // The available space passed to the child excludes the child's margins
            available_space: (container_size - item.margin.sum_axes()).map(|s| s.max(0.0).into()),
            vertical_margins_are_collapsible: Line::FALSE,
        },
    );
    let LayoutOutput {
        size,
        #[cfg(feature = "content_size")]
        scrollable_overflow_rect,
        ..
    } = layout_output;

    let is_rtl_row = direction.is_row() && layout_direction.is_rtl();
    let is_rtl_column = direction.is_column() && layout_direction.is_rtl();
    let main_relative_inset = item.relative_inset.main(direction);
    let cross_relative_inset = item.relative_inset.cross(direction);
    let effective_line_offset_cross = if is_rtl_column {
        0.0
    } else {
        line_offset_cross
    };

    let offset_main = if is_rtl_row {
        *total_offset_main
            - item.offset_main
            - item.margin.main_end(direction)
            - main_relative_inset
            - size.width
    } else {
        *total_offset_main
            + item.offset_main
            + item.margin.main_start(direction)
            + main_relative_inset
    };

    let offset_cross = total_offset_cross
        + item.offset_cross
        + effective_line_offset_cross
        + item.margin.cross_start(direction)
        + cross_relative_inset;

    let baseline_offset = if direction.is_row() {
        total_offset_cross + item.offset_cross + effective_line_offset_cross + item.margin.top
    } else {
        *total_offset_main + item.offset_main + item.margin.main_start(direction)
    };
    let baseline_at = |line: Option<f32>| {
        let offset = line.unwrap_or(size.height);
        let used = if item.overflow.y.is_scroll_container() {
            offset.min(size.height).max(0.0)
        } else {
            offset
        };
        baseline_offset + used
    };
    item.baseline = baseline_at(layout_output.baselines.first);
    item.last_baseline = baseline_at(
        layout_output
            .baselines
            .last
            .or(layout_output.baselines.first),
    );

    let location = if direction.is_row() {
        Point {
            x: offset_main,
            y: offset_cross,
        }
    } else {
        Point {
            x: offset_cross,
            y: offset_main,
        }
    };
    let scrollbar_size = Size {
        width: if item.overflow.y == Overflow::Scroll {
            item.scrollbar_width
        } else {
            0.0
        },
        height: if item.overflow.x == Overflow::Scroll {
            item.scrollbar_width
        } else {
            0.0
        },
    };

    tree.set_unrounded_layout(
        item.node,
        &Layout {
            order: *paint_order,
            size,
            #[cfg(feature = "content_size")]
            scrollable_overflow_rect,
            scrollbar_size,
            location,
            padding: item.padding,
            border: item.border,
            margin: item.margin,
        },
    );

    *paint_order += 1;

    // Keep out-of-flow candidates from the item's subtree, translating anchors from
    // item-relative to container-relative coordinates
    item.oof_candidates = layout_output.oof_candidates.take();
    if !item.oof_candidates.is_empty() {
        item.oof_candidates.translate(location);
    }

    if is_rtl_row {
        *total_offset_main -=
            item.offset_main + item.margin.main_axis_sum(direction) + size.main(direction);
    } else {
        *total_offset_main +=
            item.offset_main + item.margin.main_axis_sum(direction) + size.main(direction);
    }

    #[cfg(feature = "content_size")]
    {
        let contribution_location = if layout_direction.is_rtl() {
            Point {
                x: container_size.width - (location.x + size.width) - border.right,
                y: location.y - border.top,
            }
        } else {
            Point {
                x: location.x - border.left,
                y: location.y - border.top,
            }
        };
        *total_overflow_rect = total_overflow_rect.union(compute_scrollable_overflow_contribution(
            contribution_location,
            size,
            scrollable_overflow_rect,
            item.overflow,
            item.contain,
            constants.is_scroll_container,
        ));
    }
}

/// Calculates the layout line
#[allow(clippy::too_many_arguments)]
fn calculate_layout_line(
    tree: &mut impl LayoutFlexboxContainer,
    line: &mut FlexLine,
    paint_order: &mut u32,
    total_offset_cross: &mut f32,
    #[cfg(feature = "content_size")] overflow_rect: &mut Rect<f32>,
    #[cfg(feature = "content_size")] border: Rect<f32>,
    constants: &AlgoConstants,
) {
    let container_size = constants.container_size;
    let padding_border = constants.content_box_inset;
    let direction = constants.dir;
    let layout_direction = constants.layout_direction;
    let mut total_offset_main = if layout_direction.is_rtl() && direction.is_row() {
        container_size.width - padding_border.main_end(direction)
    } else {
        padding_border.main_start(direction)
    };
    let line_offset_cross = line.offset_cross;

    let is_rtl_column = layout_direction.is_rtl() && direction.is_column();
    if is_rtl_column {
        *total_offset_cross -= line_offset_cross + line.cross_size;
    }

    if direction.is_reverse() {
        for item in line.items.iter_mut().rev() {
            calculate_flex_item(
                tree,
                item,
                paint_order,
                &mut total_offset_main,
                *total_offset_cross,
                line_offset_cross,
                #[cfg(feature = "content_size")]
                overflow_rect,
                #[cfg(feature = "content_size")]
                border,
                constants,
            );
        }
    } else {
        for item in line.items.iter_mut() {
            calculate_flex_item(
                tree,
                item,
                paint_order,
                &mut total_offset_main,
                *total_offset_cross,
                line_offset_cross,
                #[cfg(feature = "content_size")]
                overflow_rect,
                #[cfg(feature = "content_size")]
                border,
                constants,
            );
        }
    }

    if !is_rtl_column {
        *total_offset_cross += line_offset_cross + line.cross_size;
    }
}

/// Do a final layout pass and collect the resulting layouts.
#[inline]
fn final_layout_pass(
    tree: &mut impl LayoutFlexboxContainer,
    flex_lines: &mut [FlexLine],
    constants: &AlgoConstants,
) -> Rect<f32> {
    let mut total_offset_cross = if constants.is_column && constants.layout_direction.is_rtl() {
        constants.container_size.width - constants.content_box_inset.cross_end(constants.dir)
    } else {
        constants.content_box_inset.cross_start(constants.dir)
    };

    #[cfg_attr(not(feature = "content_size"), allow(unused_mut))]
    let mut overflow_rect = Rect::ZERO;

    for (index, line) in flex_lines.iter().enumerate() {
        for item in line.items.iter() {
            tree.set_flex_line(item.node, index as u32);
        }
    }

    // Reversed lines and reversed items are painted in the order they are placed here.
    let mut paint_order = 0;
    if constants.is_wrap_reverse {
        for line in flex_lines.iter_mut().rev() {
            calculate_layout_line(
                tree,
                line,
                &mut paint_order,
                &mut total_offset_cross,
                #[cfg(feature = "content_size")]
                &mut overflow_rect,
                #[cfg(feature = "content_size")]
                constants.border,
                constants,
            );
        }
    } else {
        for line in flex_lines.iter_mut() {
            calculate_layout_line(
                tree,
                line,
                &mut paint_order,
                &mut total_offset_cross,
                #[cfg(feature = "content_size")]
                &mut overflow_rect,
                #[cfg(feature = "content_size")]
                constants.border,
                constants,
            );
        }
    }

    // A scroll container's own padding at the end of the content is part of its scrollable
    // overflow region, so it is included in the overflow rect. Boxes that are not scroll
    // containers do not extend their overflow region by their own padding.
    #[cfg(feature = "content_size")]
    if constants.is_scroll_container {
        overflow_rect.right += if constants.layout_direction.is_rtl() {
            constants.content_box_inset.left - constants.border.left - constants.scrollbar_gutter.x
        } else {
            constants.content_box_inset.right
                - constants.border.right
                - constants.scrollbar_gutter.x
        };
        overflow_rect.bottom += constants.content_box_inset.bottom
            - constants.border.bottom
            - constants.scrollbar_gutter.y;
    }

    overflow_rect
}

/// Collect out-of-flow candidates in document order: direct out-of-flow children (computing their
/// static positions per the flexbox alignment rules) interleaved with the candidates bubbled out
/// of each in-flow item's subtree. Final sizing and positioning happens in the shared
/// out-of-flow positioning pass at the containing block.
#[inline]
fn collect_oof_candidates(
    tree: &mut impl LayoutFlexboxContainer,
    node: NodeId,
    constants: &AlgoConstants,
    flex_lines: &mut [FlexLine],
    candidates: &mut OofCandidates,
) {
    // Lines are contiguous slices of the items in document order (reversal is applied to
    // positions, not storage), so walking the lines yields items sorted by `order`
    let mut items = flex_lines
        .iter_mut()
        .flat_map(|line| line.items.iter_mut())
        .filter(|item| !item.oof_candidates.is_empty())
        .peekable();

    let dir = constants.dir;
    let container_size = constants.container_size;
    let content_box_inset = constants.content_box_inset;

    let main_axis_is_horizontal = constants.is_row;
    let cross_axis_is_horizontal = !constants.is_row;
    let main_is_rtl = main_axis_is_horizontal && constants.layout_direction.is_rtl();
    let cross_is_rtl = cross_axis_is_horizontal && constants.layout_direction.is_rtl();
    let main_axis_flex_start_reversed = dir.is_reverse() ^ main_is_rtl;
    let cross_axis_flex_start_reversed = constants.is_wrap_reverse ^ cross_is_rtl;

    // The static-position area in each axis is the container's content box
    let main_area = Line {
        start: content_box_inset.main_start(dir),
        end: container_size.main(dir) - content_box_inset.main_end(dir),
    };
    let cross_area = Line {
        start: content_box_inset.cross_start(dir),
        end: container_size.cross(dir) - content_box_inset.cross_end(dir),
    };

    for order in 0..tree.child_count(node) {
        let child = tree.get_child_id(node, order);
        let child_style = tree.get_flexbox_child_style(child);
        let position = child_style.position();

        if child_style.box_generation_mode() == BoxGenerationMode::None {
            continue;
        }
        // In-flow item: merge the candidates bubbled out of its subtree
        if !position.is_out_of_flow() {
            drop(child_style);
            if let Some(item) = items.next_if(|item| item.order == order as u32) {
                candidates.append(&mut item.oof_candidates);
            }
            continue;
        }

        let align_self =
            resolve_normal_alignment(child_style.align_self().unwrap_or(constants.align_items))
                .resolve_self_relative(
                    child_style.direction(),
                    constants.layout_direction,
                    constants.is_column,
                );
        drop(child_style);

        // Main-axis static position (justify-content).
        //
        // Stretch is an invalid value for justify_content in the flexbox algorithm, so we
        // treat it as if it wasn't set (and thus we default to FlexStart behaviour).
        // Normal has already been resolved to FlexStart.
        //
        // The `safe` overflow-position keyword is intentionally NOT applied here, even when
        // the abs-positioned item would overflow the main axis: Chrome does not apply safe
        // fallback to `justify-content` on absolutely-positioned flex items (only the
        // cross-axis `align-self` does so). Matching the layout authority over a strict
        // spec read keeps gentest fixtures green; reconsider if Chromium changes behavior.
        //
        // `start`/`end` are writing-mode relative (they flip for RTL but not for
        // reversed flex-directions), whereas `flex-start`/`flex-end` and the
        // distributed keywords' fallbacks are flex-relative.
        let main_keyword = constants.justify_content.keyword();
        let main_start_position = match main_keyword {
            AlignContentKeyword::Start => !main_is_rtl,
            AlignContentKeyword::End => main_is_rtl,
            _ => true,
        };
        let main_edge = match (main_keyword, main_axis_flex_start_reversed) {
            (AlignContentKeyword::SpaceBetween, false)
            | (AlignContentKeyword::Normal | AlignContentKeyword::Stretch, false)
            | (AlignContentKeyword::FlexStart, false)
            | (AlignContentKeyword::FlexEnd, true) => AxisStaticEdge::Start,
            (AlignContentKeyword::Start | AlignContentKeyword::End, _) => {
                if main_start_position {
                    AxisStaticEdge::Start
                } else {
                    AxisStaticEdge::End
                }
            }
            (AlignContentKeyword::FlexEnd, false)
            | (AlignContentKeyword::FlexStart, true)
            | (AlignContentKeyword::Normal | AlignContentKeyword::Stretch, true)
            | (AlignContentKeyword::SpaceBetween, true) => AxisStaticEdge::End,
            (AlignContentKeyword::SpaceEvenly, _)
            | (AlignContentKeyword::SpaceAround, _)
            | (AlignContentKeyword::Center, _) => AxisStaticEdge::Center,
        };

        // Cross-axis static position (align-self).
        //
        // `start`/`end` (and `baseline`, whose static-position fallback is `start`) are
        // writing-mode relative: they flip for RTL but not for `wrap-reverse`.
        // `flex-start`/`flex-end` and the `stretch` fallback are flex-relative.
        let cross_edge_for = |keyword: AlignItemsKeyword| {
            let start_position = match keyword {
                AlignItemsKeyword::Start
                | AlignItemsKeyword::Baseline
                | AlignItemsKeyword::LastBaseline => !cross_is_rtl,
                AlignItemsKeyword::End => cross_is_rtl,
                _ => true,
            };
            match (keyword, cross_axis_flex_start_reversed) {
                // Stretch alignment does not apply to absolutely positioned items
                // See "Example 3" at https://www.w3.org/TR/css-flexbox-1/#abspos-items
                // Note: Stretch should be FlexStart not Start when we support both
                (
                    AlignItemsKeyword::Start
                    | AlignItemsKeyword::End
                    | AlignItemsKeyword::Baseline
                    | AlignItemsKeyword::LastBaseline,
                    _,
                ) => {
                    if start_position {
                        AxisStaticEdge::Start
                    } else {
                        AxisStaticEdge::End
                    }
                }
                (AlignItemsKeyword::Stretch | AlignItemsKeyword::FlexStart, false)
                | (AlignItemsKeyword::FlexEnd, true) => AxisStaticEdge::Start,
                (AlignItemsKeyword::Stretch | AlignItemsKeyword::FlexStart, true)
                | (AlignItemsKeyword::FlexEnd, false) => AxisStaticEdge::End,
                (AlignItemsKeyword::Center, _) => AxisStaticEdge::Center,
                // Normal is resolved to Stretch, and SelfStart/SelfEnd are resolved to Start/End
                // against the item's own direction where `align_self` is read above.
                (
                    AlignItemsKeyword::Normal
                    | AlignItemsKeyword::SelfStart
                    | AlignItemsKeyword::SelfEnd,
                    _,
                ) => {
                    unreachable!()
                }
            }
        };

        let cross = AxisStaticPosition {
            area: cross_area,
            align: AxisStaticAlign {
                keyword: cross_edge_for(align_self.keyword),
                safety: align_self.safety,
                fallback: cross_edge_for(resolve_self_alignment_safety(align_self, true)),
            },
        };
        let main = AxisStaticPosition {
            area: main_area,
            align: AxisStaticAlign::from_keyword(main_edge),
        };

        let static_position = if constants.is_row {
            Point { x: main, y: cross }
        } else {
            Point { x: cross, y: main }
        };
        candidates.push(OofCandidate {
            node: child,
            order: order as u32,
            position,
            static_position,
        });
    }
}

/// Computes the total space taken up by gaps in an axis given:
///   - The size of each gap
///   - The number of items (children or flex-lines) between which there are gaps
#[inline(always)]
fn sum_axis_gaps(gap: f32, num_items: usize) -> f32 {
    // Gaps only exist between items, so...
    if num_items <= 1 {
        // ...if there are less than 2 items then there are no gaps
        0.0
    } else {
        // ...otherwise there are (num_items - 1) gaps
        gap * (num_items - 1) as f32
    }
}

/// Balanced line breaking for `flex-wrap: balance`.
///
/// Implements the balancing algorithm from the CSS Flexbox Level 2 draft
/// (<https://drafts.csswg.org/css-flexbox-2/#balancing>). Items are divided into exactly
/// `line_count` contiguous sequences (lines), where `line_count` is the number of lines that
/// greedy line breaking would produce (with item sizes floored at zero), raised to the minimum
/// flex line count (`flex-line-count`, clamped to the number of items), such that:
///
/// - every line holds at least one item;
/// - no line's size exceeds the container's inner main size, unless the line holds a single
///   (overflowing) item;
/// - a zero-sized item is assigned to the end of the preceding line rather than the beginning
///   of a line, unless no valid division can glue it there: because extending the preceding
///   line through the item would make it exceed the container's inner main size (which covers
///   a preceding single overflowing item), or because gluing leaves the remaining lines
///   without a valid division of the remaining items;
/// - calling the difference between a line's size and the container's inner main size the
///   line's *error*, the sum of the squared errors of all lines is minimized;
/// - ties are broken by assigning the most items to the first line, then the most items to the
///   second line, and so on.
///
/// Because every division has the same line count, total item size, and total gap size,
/// minimizing the sum of squared errors is equivalent to minimizing the sum of squared *line
/// sizes*, which is what is actually computed: it needs no target size, so an indefinite
/// (infinite) container size needs no special handling — no line overflows, and the
/// minimization equalizes the line sizes. All arithmetic uses `f64`: finite `f32` sizes
/// convert exactly, and the squares and sums involved are far from `f64`'s limits, so
/// equally-balanced divisions compare equal and are resolved by the tie-break rather than by
/// rounding noise.
///
/// The minimization is a dynamic program over (line count, first item of suffix) accelerated
/// with the divide-and-conquer optimization, running in `O(line_count * item_count *
/// log(item_count))` time; the naive `O(line_count * item_count²)` dynamic program is kept as
/// a test oracle.
#[cfg(feature = "flexbox_balance")]
mod balance {
    use crate::util::sys::{new_vec_with_capacity, Vec};

    /// Score assigned to divisions that violate the line size constraint
    const INFEASIBLE: f64 = f64::INFINITY;

    /// Convert an item size in pixels to an `f64`, flooring negative sizes at zero. (An
    /// infinite size is clamped to the largest finite `f32` so that sums stay meaningful.)
    fn to_size(value: f32) -> f64 {
        (value as f64).clamp(0.0, f32::MAX as f64)
    }

    /// Line sizing shared by the scoring and readback phases
    struct LineSizes {
        /// Per item, the prefix sum of the item sizes through it (each item also contributes
        /// one trailing gap, so the size of the line holding items `start..=end` is
        /// `sums[end].0 - sums[start - 1].0 - gap_between_items`), paired with whether the
        /// item's (floored) size is zero
        sums: Vec<(f64, bool)>,
        /// The size of the gap between adjacent items on a line
        gap_between_items: f64,
        /// The container's inner main size, which lines may not exceed (unless they hold a
        /// single item)
        limit: f64,
    }

    impl LineSizes {
        /// The total number of items
        fn item_count(&self) -> usize {
            self.sums.len()
        }

        /// Whether the item at `index` has a (floored) size of zero
        fn is_zero_item(&self, index: usize) -> bool {
            self.sums[index].1
        }

        /// The size of the line holding items `start..=end`
        fn line_size(&self, start: usize, end: usize) -> f64 {
            let start_sum = if start == 0 {
                0.0
            } else {
                self.sums[start - 1].0
            };
            self.sums[end].0 - start_sum - self.gap_between_items
        }

        /// The squared size of the line holding items `start..=end`, or [`INFEASIBLE`] for a
        /// line of more than one item exceeding the limit
        fn line_cost(&self, start: usize, end: usize) -> f64 {
            let size = self.line_size(start, end);
            if end > start && size > self.limit {
                return INFEASIBLE;
            }
            size * size
        }

        /// For every suffix of the items, the number of lines that greedy line breaking
        /// produces for it: each line collects consecutive items until the next item no longer
        /// fits, and if even the first item of a line doesn't fit, that line takes just the one
        /// (overflowing) item. (The entry for the empty suffix is zero.)
        ///
        /// This is also the *fewest* lines each suffix can validly be divided into, and a
        /// suffix can validly be divided into any number of lines from that count up to its
        /// item count: dividing at greedy line ends never violates the zero-sized-item rule
        /// (a line that can hold no more of the following items can never glue them), and
        /// from any in-range line count the same holds with line ends capped to leave one
        /// item per remaining line.
        fn suffix_greedy_line_counts(&self) -> Vec<u32> {
            let item_count = self.item_count();
            let mut counts: Vec<u32> = new_vec_with_capacity(item_count + 1);
            counts.extend(core::iter::repeat(0).take(item_count + 1));
            // The (exclusive) end of the greedy first line of the suffix, which only moves
            // down as the suffix grows leftwards since lines starting earlier are larger
            let mut line_end = item_count;
            for start in (0..item_count).rev() {
                while line_end > start + 1 && self.line_size(start, line_end - 1) > self.limit {
                    line_end -= 1;
                }
                counts[start] = 1 + counts[line_end];
            }
            counts
        }

        /// For every `start`, the largest `end` such that the line holding items `start..=end`
        /// does not exceed the limit (or `start` itself if even that one item overflows)
        fn fit_ends(&self) -> Vec<u32> {
            let item_count = self.item_count();
            let mut fit_ends: Vec<u32> = new_vec_with_capacity(item_count);
            // Lines starting later are smaller, so the fit end only moves up
            let mut fit_end = 0;
            for start in 0..item_count {
                if fit_end < start {
                    fit_end = start;
                }
                while fit_end + 1 < item_count && self.line_size(start, fit_end + 1) <= self.limit {
                    fit_end += 1;
                }
                fit_ends.push(fit_end as u32);
            }
            fit_ends
        }
    }

    /// One row of the balancing dynamic program: divisions of item suffixes into exactly
    /// `lines` lines
    struct Row<'a> {
        /// The line sizing for the items being divided
        sizes: &'a LineSizes,
        /// See [`LineSizes::fit_ends`]
        fit_ends: &'a [u32],
        /// The previous row: `prev[start]` is the minimum score of any valid division of items
        /// `start..` into exactly `lines - 1` lines ([`INFEASIBLE`] if there is none)
        prev: &'a [f64],
        /// The line ends that precede a non-zero item, in ascending order and capped to
        /// `max_end`. Line ends preceding a *zero* item are constrained by the
        /// zero-sized-item rule and handled separately: for a first line starting at `start`,
        /// the only end preceding a zero item that can be part of a valid division is
        /// `min(fit_ends[start], max_end)` — the line extended as far as the limit and the
        /// remaining lines' one-item-each budget allow. Ending earlier is forbidden by the
        /// rule (the zero item could be glued: the extended line fits and, per
        /// [`LineSizes::suffix_greedy_line_counts`], what remains after even the longest glued
        /// line divides validly into the remaining lines whenever what remains after the
        /// shorter line does, which it must for the division to be feasible at all), and
        /// ending later exceeds the limit on a line of more than one item.
        nonzero_ends: &'a [u32],
        /// The largest possible end of the first line: the remaining `lines - 1` lines need
        /// one item each
        max_end: usize,
    }

    /// Compute `cur[start]` and `opts[start]` for `start` in `start_lo..=start_hi`, where
    /// `cur[start]` is the minimum over valid ends `end` of
    /// `row.sizes.line_cost(start, end) + row.prev[end + 1]` and `opts[start]` is the largest
    /// `end` achieving that minimum. Ends preceding a non-zero item are minimized over
    /// `row.nonzero_ends[col_lo..col_hi]`; the (at most one) end preceding a zero item allowed
    /// by the zero-sized-item rule is merged in afterwards.
    ///
    /// Uses the divide-and-conquer dynamic programming optimization: over the ends preceding
    /// non-zero items, the cost function satisfies the concave quadrangle inequality (it is
    /// the square of a quantity that increases in `end` and decreases in `start`, plus a term
    /// depending on `end` alone, with infeasibility monotone in line length), so the largest
    /// minimizing end is non-decreasing in `start`. Solving the middle `start` therefore
    /// splits the end range in two, and each recursion level scans each candidate end a
    /// bounded number of times. (The ends constrained by the zero-sized-item rule are *not*
    /// monotone this way, which is why they are excluded from the scan and merged in
    /// separately.)
    fn fill_row(
        row: &Row,
        cur: &mut [f64],
        opts: &mut [u32],
        start_lo: usize,
        start_hi: usize,
        col_lo: usize,
        col_hi: usize,
    ) {
        if start_lo > start_hi {
            return;
        }
        let start = start_lo + (start_hi - start_lo) / 2;

        // Minimize over the in-range ends preceding a non-zero item, starting from `start`
        // (the line must hold at least one item)
        let first_col = col_lo
            + row.nonzero_ends[col_lo..col_hi].partition_point(|&end| (end as usize) < start);
        let mut min_cost = INFEASIBLE;
        let mut min_col = None;
        for col in first_col..col_hi {
            let end = row.nonzero_ends[col] as usize;
            let line_cost = row.sizes.line_cost(start, end);
            if line_cost == INFEASIBLE {
                // Every longer line also exceeds the limit
                break;
            }
            let cost = line_cost + row.prev[end + 1];
            // `<=` keeps the *largest* minimizing end, assigning the most items to the
            // earliest lines as the tie-break requires
            if cost <= min_cost {
                min_cost = cost;
                min_col = Some(col);
            }
        }

        // Merge the single end preceding a zero item that the zero-sized-item rule allows
        let mut min_end = min_col.map(|col| row.nonzero_ends[col] as usize);
        let zero_end = (row.fit_ends[start] as usize).min(row.max_end);
        if row.sizes.is_zero_item(zero_end + 1) {
            let cost = row.sizes.line_cost(start, zero_end) + row.prev[zero_end + 1];
            if cost < min_cost || (cost == min_cost && min_end.map_or(true, |end| end < zero_end)) {
                min_cost = cost;
                min_end = Some(zero_end);
            }
        }

        // Infeasible states are excluded from the range by the caller, and every feasible
        // state has a valid transition (see [`LineSizes::suffix_greedy_line_counts`])
        debug_assert!(min_cost.is_finite());
        cur[start] = min_cost;
        opts[start] = min_end.unwrap_or(start) as u32;

        // The zero-rule end is excluded from the narrowing: only the non-zero ends' minima
        // are monotone
        if start > start_lo {
            let col_hi = min_col.map_or(col_hi, |col| col + 1);
            fill_row(row, cur, opts, start_lo, start - 1, col_lo, col_hi);
        }
        if start < start_hi {
            let col_lo = min_col.unwrap_or(first_col);
            fill_row(row, cur, opts, start + 1, start_hi, col_lo, col_hi);
        }
    }

    /// Determine the number of items on each line that balances items across lines, such that
    /// the largest line is as small as possible, with a minimum of `min_line_count` lines
    /// (or one line per item if there are fewer items).
    ///
    /// `item_sizes` must be non-empty. The returned line item counts are all non-zero and sum to
    /// the number of items.
    ///
    /// Runs in `O(line_count * item_count * log(item_count))` time using
    /// `O(line_count * item_count)` transient memory.
    pub(super) fn balanced_line_item_counts(
        item_sizes: impl ExactSizeIterator<Item = f32>,
        line_limit: f32,
        gap_between_items: f32,
        min_line_count: usize,
    ) -> Vec<usize> {
        let item_count = item_sizes.len();
        debug_assert!(item_count > 0);
        let gap_between_items = to_size(gap_between_items);
        let limit = line_limit as f64;

        let mut sums: Vec<(f64, bool)> = new_vec_with_capacity(item_count);
        let mut sum = 0.0;
        for size in item_sizes {
            let size = to_size(size);
            sum += size + gap_between_items;
            sums.push((sum, size == 0.0));
        }
        let sizes = LineSizes {
            sums,
            gap_between_items,
            limit,
        };

        // `suffix_greedy[start]` is the number of lines greedy line breaking produces for items
        // `start..`, which is also the *fewest* lines the suffix can validly be divided into
        let suffix_greedy = sizes.suffix_greedy_line_counts();
        let line_count = (suffix_greedy[0] as usize).max(min_line_count.clamp(1, item_count));

        let mut item_counts: Vec<usize> = new_vec_with_capacity(line_count);
        if line_count == item_count {
            // One item per line is the only division (this covers `flex-line-count` of at least
            // the item count as well as every item overflowing a line of its own)
            item_counts.extend(core::iter::repeat(1).take(item_count));
            return item_counts;
        }

        let fit_ends = sizes.fit_ends();
        let mut nonzero_ends: Vec<u32> = new_vec_with_capacity(item_count - 1);
        for end in 0..item_count - 1 {
            if !sizes.is_zero_item(end + 1) {
                nonzero_ends.push(end as u32);
            }
        }

        // `prev[start]` is the minimum total score of any valid division of items `start..`
        // into exactly `lines - 1` lines ([`INFEASIBLE`] if there is none), and `cur` is the
        // row being computed for `lines` lines: a division into `lines` lines is a first line
        // `start..=end` plus a division of `end + 1..` into `lines - 1` lines.
        // `opts[(lines - 2) * item_count + start]` records the largest `end` achieving
        // `cur[start]`, from which the chosen division is read back.
        let mut prev: Vec<f64> = new_vec_with_capacity(item_count);
        for start in 0..item_count {
            prev.push(sizes.line_cost(start, item_count - 1));
        }
        let mut cur: Vec<f64> = new_vec_with_capacity(item_count);
        cur.extend(core::iter::repeat(INFEASIBLE).take(item_count));
        let mut opts: Vec<u32> = new_vec_with_capacity((line_count - 1) * item_count);
        opts.extend(core::iter::repeat(0).take((line_count - 1) * item_count));
        for lines in 2..=line_count {
            // The remaining `lines - 1` lines need one item each, bounding this line's end
            let max_end = item_count - lines;
            // Starts whose suffix doesn't fit in `lines` lines even with greedy breaking are
            // infeasible; they form a prefix (a longer suffix never needs fewer lines), and
            // excluding them keeps every state `fill_row` solves feasible
            let mut first_start = 0;
            while first_start < max_end && suffix_greedy[first_start] as usize > lines {
                cur[first_start] = INFEASIBLE;
                first_start += 1;
            }
            let col_hi = nonzero_ends.partition_point(|&end| (end as usize) <= max_end);
            let row = Row {
                sizes: &sizes,
                fit_ends: &fit_ends,
                prev: &prev,
                nonzero_ends: &nonzero_ends,
                max_end,
            };
            let opts_row = &mut opts[(lines - 2) * item_count..(lines - 1) * item_count];
            fill_row(&row, &mut cur, opts_row, first_start, max_end, 0, col_hi);
            core::mem::swap(&mut prev, &mut cur);
        }

        // Read the division back out front to back
        debug_assert!(prev[0].is_finite());
        let mut start = 0;
        for lines in (2..=line_count).rev() {
            let end = opts[(lines - 2) * item_count + start] as usize;
            item_counts.push(end - start + 1);
            start = end + 1;
        }
        item_counts.push(item_count - start);
        item_counts
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// The number of lines that greedy line breaking produces: each line collects
        /// consecutive items until the next item no longer fits, and if even the first item of
        /// a line doesn't fit, that line takes just the one (overflowing) item
        fn greedy_line_count(sizes: &LineSizes) -> usize {
            let item_count = sizes.item_count();
            let mut line_count = 1;
            let mut index = 0;
            while index < item_count {
                let mut next = index;
                while next < item_count && sizes.line_size(index, next) <= sizes.limit {
                    next += 1;
                }
                if next == index {
                    next = index + 1;
                }
                index = next;
                if index < item_count {
                    line_count += 1;
                }
            }
            line_count
        }

        /// The zero-sized-item rule, brute force: a line `start..=end` (of a division of
        /// `start..` into `lines` lines) may only end before a zero-sized item if no division
        /// that extends the line through the item exists — every extension either exceeds the
        /// limit or leaves the remaining items without a valid division into the remaining
        /// lines. (`min_errors` rows below `lines` must already be computed.)
        fn zero_boundary_valid(
            sizes: &LineSizes,
            min_errors: &[f64],
            lines: usize,
            start: usize,
            end: usize,
        ) -> bool {
            let item_count = sizes.item_count();
            if !sizes.is_zero_item(end + 1) {
                return true;
            }
            for glued_end in end + 1..=item_count - lines {
                if sizes.line_size(start, glued_end) > sizes.limit {
                    break;
                }
                if min_errors[(lines - 2) * item_count + glued_end + 1].is_finite() {
                    return false;
                }
            }
            true
        }

        /// The naive `O(line_count * item_count²)` dynamic program from the spec, used as a
        /// test oracle for the divide-and-conquer optimized implementation
        fn naive_line_item_counts(
            item_sizes: &[f32],
            line_limit: f32,
            gap_between_items: f32,
            min_line_count: usize,
        ) -> Vec<usize> {
            let item_count = item_sizes.len();
            let gap_between_items = to_size(gap_between_items);
            let limit = line_limit as f64;

            let mut sums: Vec<(f64, bool)> = new_vec_with_capacity(item_count);
            let mut sum = 0.0;
            for size in item_sizes {
                let size = to_size(*size);
                sum += size + gap_between_items;
                sums.push((sum, size == 0.0));
            }
            let sizes = LineSizes {
                sums,
                gap_between_items,
                limit,
            };

            let line_count = greedy_line_count(&sizes).max(min_line_count.clamp(1, item_count));

            // `min_errors[(lines - 1) * item_count + start]` is the minimum total score of any
            // valid division of items `start..` into exactly `lines` lines
            let mut min_errors: Vec<f64> = new_vec_with_capacity(line_count * item_count);
            for start in 0..item_count {
                min_errors.push(sizes.line_cost(start, item_count - 1));
            }
            for lines in 2..=line_count {
                let row = (lines - 1) * item_count;
                for start in 0..item_count {
                    let mut min_error = INFEASIBLE;
                    let mut end = start;
                    while end + lines <= item_count {
                        let line_cost = sizes.line_cost(start, end);
                        if line_cost == INFEASIBLE {
                            break;
                        }
                        if zero_boundary_valid(&sizes, &min_errors, lines, start, end) {
                            let error = line_cost + min_errors[row - item_count + end + 1];
                            if error < min_error {
                                min_error = error;
                            }
                        }
                        end += 1;
                    }
                    min_errors.push(min_error);
                }
            }

            // For each line, the *largest* end whose error plus the minimum remaining error
            // adds up to the (feasible) minimum is chosen
            assert!(min_errors[(line_count - 1) * item_count].is_finite());
            let mut item_counts: Vec<usize> = new_vec_with_capacity(line_count);
            let mut start = 0;
            for lines_after in (0..line_count).rev() {
                let target = min_errors[lines_after * item_count + start];
                let mut end = item_count - 1 - lines_after;
                loop {
                    if sizes.line_cost(start, end) != INFEASIBLE
                        && (lines_after == 0
                            || zero_boundary_valid(
                                &sizes,
                                &min_errors,
                                lines_after + 1,
                                start,
                                end,
                            ))
                    {
                        let remaining_error = if lines_after == 0 {
                            0.0
                        } else {
                            min_errors[(lines_after - 1) * item_count + end + 1]
                        };
                        if sizes.line_cost(start, end) + remaining_error == target {
                            break;
                        }
                    }
                    assert!(end > start);
                    end -= 1;
                }
                item_counts.push(end - start + 1);
                start = end + 1;
            }
            assert_eq!(start, item_count);
            item_counts
        }

        #[test]
        fn zero_sized_item_rule() {
            // The zero item joins the first line even though the gap it brings makes the score
            // worse: [70, 0] / [20] has line sizes 80 / 20 (score 6800), while [70] / [0, 20]
            // would have line sizes 70 / 30 (score 5800)
            let counts =
                balanced_line_item_counts([70.0, 0.0, 20.0].iter().copied(), 100.0, 10.0, 1);
            assert_eq!(counts, [2, 1]);
            // The zero item is not glued to a single overflowing item's line
            let counts =
                balanced_line_item_counts([150.0, 0.0, 30.0].iter().copied(), 100.0, 0.0, 1);
            assert_eq!(counts, [1, 2]);
            // Zero items are glued as far as the requested line count allows
            let counts = balanced_line_item_counts([70.0, 0.0, 0.0].iter().copied(), 100.0, 0.0, 2);
            assert_eq!(counts, [2, 1]);
        }

        #[test]
        fn matches_naive_dp() {
            // A simple xorshift PRNG so the test is deterministic and dependency-free
            let mut state: u64 = 0x243F6A8885A308D3;
            let mut rand = move |bound: u32| -> u32 {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                ((state >> 32) as u32) % bound
            };

            for case in 0..5000 {
                // Mostly small item counts (quantized sizes maximize ties, exercising the
                // tie-break rules), with some larger ones exercising the recursion
                let item_count = if case % 20 == 0 {
                    (rand(60) + 1) as usize
                } else {
                    (rand(15) + 1) as usize
                };
                let mut item_sizes: Vec<f32> = new_vec_with_capacity(item_count);
                for _ in 0..item_count {
                    let size = match rand(8) {
                        // Frequent zero items exercise the zero-sized-item rule
                        0 | 1 => 0.0,
                        2 => -10.0,
                        _ => rand(8) as f32 * 25.0,
                    };
                    item_sizes.push(size);
                }
                let line_limit = match rand(5) {
                    0 => f32::INFINITY,
                    _ => rand(10) as f32 * 30.0,
                };
                let gap_between_items = rand(4) as f32 * 5.0;
                let min_line_count = rand(item_count as u32 + 2) as usize;

                let expected = naive_line_item_counts(
                    &item_sizes,
                    line_limit,
                    gap_between_items,
                    min_line_count,
                );
                let actual = balanced_line_item_counts(
                    item_sizes.iter().copied(),
                    line_limit,
                    gap_between_items,
                    min_line_count,
                );
                assert_eq!(
                    actual, expected,
                    "case {case}: item_sizes={item_sizes:?} line_limit={line_limit} \
                     gap_between_items={gap_between_items} min_line_count={min_line_count}"
                );
            }
        }
    }
}
