use std::collections::BTreeMap;

use spinon_core::NodeId;
use taffy::geometry::Point;
use taffy::prelude::{
    Dimension, Display, FlexDirection as TaffyFlexDirection, FlexWrap as TaffyFlexWrap,
    LengthPercentage, LengthPercentageAuto, Rect, Size, Style,
};
use taffy::style::{
    AlignContent, AlignContentKeyword, AlignItems, AlignItemsKeyword, AlignSelf,
    AlignmentSafety as TaffyAlignmentSafety, BoxSizing, Direction as TaffyDirection,
    JustifyContent, Overflow, Position as TaffyPosition, PreferredRatio,
};

use crate::{
    AlignmentSafety, ContentAlignmentPosition, FlexDirection, FlexWrap, GridContainerInput,
    GridItemInput, GridTrackSize, ItemAlignmentPosition, JustifyContentPosition,
    LayoutAlignContent, LayoutAlignItems, LayoutAlignSelf, LayoutBoxSizing, LayoutCalcId,
    LayoutCssMathProperty, LayoutDimension, LayoutDisplay, LayoutEdges, LayoutError,
    LayoutJustifyContent, LayoutLengthPercentage, LayoutOverflow, LayoutPosition,
    LayoutPositioning, LayoutStyle, TextDirection, compact_taffy_style::CompactTaffyStyle,
};

#[path = "taffy_style/grid.rs"]
mod grid;
#[cfg(test)]
#[path = "taffy_style/tests.rs"]
mod tests;

pub(super) struct GridTaffyStyleInput<'a> {
    pub(super) container: Option<&'a GridContainerInput>,
    pub(super) expanded_rows: Option<&'a [GridTrackSize]>,
    pub(super) expanded_columns: Option<&'a [GridTrackSize]>,
    pub(super) item: Option<&'a GridItemInput>,
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    pub(super) fixture_cyclic_percentage_auto_repeat: bool,
}

/// 위치를 Taffy에 넘기는 방법입니다.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum PositionMode {
    /// 절대 위치 상자도 흐름에 넣어 정적 위치를 구합니다.
    Flow,
    /// 절대 위치 상자는 이미 기준 상자의 자식으로 옮겼습니다.
    Reparented,
    /// 기준 상자와 정적 위치를 Taffy가 찾습니다. 기본 HTML에서 씁니다.
    Native,
}

impl PositionMode {
    pub(super) fn new(is_native: bool, flow_only: bool) -> Self {
        match (is_native, flow_only) {
            (true, _) => Self::Native,
            (false, true) => Self::Flow,
            (false, false) => Self::Reparented,
        }
    }

    fn position(self, position: LayoutPosition) -> TaffyPosition {
        match (self, position) {
            (Self::Native, LayoutPosition::Static) => TaffyPosition::Static,
            (Self::Native, LayoutPosition::Fixed) => TaffyPosition::Fixed,
            (Self::Reparented | Self::Native, LayoutPosition::Absolute)
            | (Self::Reparented | Self::Flow, LayoutPosition::Fixed) => TaffyPosition::Absolute,
            _ => TaffyPosition::Relative,
        }
    }
}

pub(super) fn to_taffy_style(
    node: NodeId,
    style: LayoutStyle,
    item_is_replaced: bool,
    positioning: LayoutPositioning,
    position_mode: PositionMode,
    calc_handles: &BTreeMap<LayoutCalcId, *const ()>,
    grid_input: GridTaffyStyleInput<'_>,
) -> Result<CompactTaffyStyle, LayoutError> {
    let grid_columns = match grid_input.expanded_columns {
        Some(columns) => {
            grid::to_taffy_grid_tracks(node, "grid-template-columns", columns, calc_handles)?
        }
        None => grid_input
            .container
            .map(|container| {
                grid::to_taffy_grid_tracks_with_auto_repeat(
                    node,
                    "grid-template-columns",
                    &container.columns,
                    container.columns_auto_repeat.as_ref(),
                    calc_handles,
                )
            })
            .transpose()?
            .unwrap_or_default(),
    };
    let grid_rows = match grid_input.expanded_rows {
        Some(rows) => grid::to_taffy_grid_tracks(node, "grid-template-rows", rows, calc_handles)?,
        None => grid_input
            .container
            .map(|container| {
                grid::to_taffy_grid_tracks_with_auto_repeat(
                    node,
                    "grid-template-rows",
                    &container.rows,
                    container.rows_auto_repeat.as_ref(),
                    calc_handles,
                )
            })
            .transpose()?
            .unwrap_or_default(),
    };
    let intrinsic_grid_normal_justification = grid_input.container.is_some_and(|container| {
        style.justify_content == LayoutJustifyContent::Normal
            && container.placement_mode == crate::GridPlacementMode::Css
    });
    let (grid_auto_rows, grid_auto_columns) = match grid_input.container {
        Some(container) => (
            grid::to_taffy_grid_auto_tracks(
                node,
                "grid-auto-rows",
                &container.auto_rows,
                calc_handles,
            )?,
            grid::to_taffy_grid_auto_tracks(
                node,
                "grid-auto-columns",
                &container.auto_columns,
                calc_handles,
            )?,
        ),
        None => (Vec::new(), Vec::new()),
    };
    let grid_auto_flow = grid::to_taffy_grid_auto_flow(grid_input.container);
    let grid_template_areas = grid_input
        .container
        .and_then(|container| container.template_areas.as_ref())
        .map(|areas| grid::to_taffy_grid_template_areas(node, areas))
        .transpose()?;
    let grid_template_column_names = grid_input
        .container
        .filter(|container| {
            container.columns_auto_repeat.is_some()
                || container.placement_mode == crate::GridPlacementMode::Css
        })
        .map(|container| {
            grid::copy_grid_line_names(node, "grid-template-columns", &container.columns_line_names)
        })
        .transpose()?
        .unwrap_or_default();
    let grid_template_row_names = grid_input
        .container
        .filter(|container| {
            container.rows_auto_repeat.is_some()
                || container.placement_mode == crate::GridPlacementMode::Css
        })
        .map(|container| {
            grid::copy_grid_line_names(node, "grid-template-rows", &container.rows_line_names)
        })
        .transpose()?
        .unwrap_or_default();
    let inset =
        if position_mode != PositionMode::Flow && positioning.position != LayoutPosition::Static {
            positioning.inset
        } else {
            LayoutEdges::auto()
        };
    let align_items = to_taffy_align_items(style.align_items);
    let align_self = to_taffy_align_self(style.align_self);
    let block_kind = style.block_kind;
    let style_ratio = style.preferred_ratio.map(|ratio| PreferredRatio {
        width: ratio.width,
        height: ratio.height,
        is_content_box: ratio.is_content_box,
    });
    let style = Style {
        display: match style.display {
            LayoutDisplay::Inline => {
                return Err(LayoutError::InvalidStyle {
                    node,
                    field: "display:inline",
                });
            }
            LayoutDisplay::Flex => Display::Flex,
            LayoutDisplay::Block => Display::Block,
            LayoutDisplay::Grid => Display::Grid,
            LayoutDisplay::FlowRoot => Display::FlowRoot,
            LayoutDisplay::None => Display::None,
        },
        item_is_replaced,
        box_sizing: match style.box_sizing {
            LayoutBoxSizing::BorderBox => BoxSizing::BorderBox,
            LayoutBoxSizing::ContentBox => BoxSizing::ContentBox,
        },
        direction: match style.direction {
            TextDirection::Ltr => TaffyDirection::Ltr,
            TextDirection::Rtl => TaffyDirection::Rtl,
        },
        overflow: Point {
            x: to_taffy_overflow(style.overflow_x),
            y: to_taffy_overflow(style.overflow_y),
        },
        position: position_mode.position(positioning.position),
        inset: Rect {
            top: to_taffy_length_percentage_auto(
                node,
                LayoutCssMathProperty::Top,
                inset.top,
                calc_handles,
            )?,
            right: to_taffy_length_percentage_auto(
                node,
                LayoutCssMathProperty::Right,
                inset.right,
                calc_handles,
            )?,
            bottom: to_taffy_length_percentage_auto(
                node,
                LayoutCssMathProperty::Bottom,
                inset.bottom,
                calc_handles,
            )?,
            left: to_taffy_length_percentage_auto(
                node,
                LayoutCssMathProperty::Left,
                inset.left,
                calc_handles,
            )?,
        },
        size: Size {
            width: to_taffy_dimension(
                node,
                LayoutCssMathProperty::Width,
                style.width,
                calc_handles,
            )?,
            height: to_taffy_dimension(
                node,
                LayoutCssMathProperty::Height,
                style.height,
                calc_handles,
            )?,
        },
        min_size: Size {
            width: to_taffy_size_constraint(
                node,
                LayoutCssMathProperty::MinWidth,
                style.min_width,
                calc_handles,
            )?,
            height: to_taffy_size_constraint(
                node,
                LayoutCssMathProperty::MinHeight,
                style.min_height,
                calc_handles,
            )?,
        },
        max_size: Size {
            width: to_taffy_size_constraint(
                node,
                LayoutCssMathProperty::MaxWidth,
                style.max_width,
                calc_handles,
            )?,
            height: to_taffy_size_constraint(
                node,
                LayoutCssMathProperty::MaxHeight,
                style.max_height,
                calc_handles,
            )?,
        },
        aspect_ratio: style.aspect_ratio,
        padding: Rect {
            top: to_taffy_length_percentage(
                node,
                LayoutCssMathProperty::PaddingTop,
                style.padding.top,
                calc_handles,
            )?,
            right: to_taffy_length_percentage(
                node,
                LayoutCssMathProperty::PaddingRight,
                style.padding.right,
                calc_handles,
            )?,
            bottom: to_taffy_length_percentage(
                node,
                LayoutCssMathProperty::PaddingBottom,
                style.padding.bottom,
                calc_handles,
            )?,
            left: to_taffy_length_percentage(
                node,
                LayoutCssMathProperty::PaddingLeft,
                style.padding.left,
                calc_handles,
            )?,
        },
        border: Rect {
            top: LengthPercentage::length(style.border.top),
            right: LengthPercentage::length(style.border.right),
            bottom: LengthPercentage::length(style.border.bottom),
            left: LengthPercentage::length(style.border.left),
        },
        gap: Size {
            width: to_taffy_length_percentage(
                node,
                LayoutCssMathProperty::ColumnGap,
                style.gap.column,
                calc_handles,
            )?,
            height: to_taffy_length_percentage(
                node,
                LayoutCssMathProperty::RowGap,
                style.gap.row,
                calc_handles,
            )?,
        },
        align_items,
        align_self,
        align_content: style
            .align_content
            .map(to_taffy_align_content)
            .unwrap_or(AlignContent::NORMAL),
        justify_items: grid_input
            .container
            .map(|container| match container.justify_items {
                // 인라인 축 Grid 정렬은 기존 매핑을 유지합니다.
                LayoutAlignItems::LastBaseline => AlignItems::BASELINE,
                value => to_taffy_align_items(value),
            })
            .unwrap_or(AlignItems::NORMAL),
        justify_self: to_taffy_align_self(style.justify_self),
        justify_content: if intrinsic_grid_normal_justification {
            // Grid의 normal 정렬은 남은 공간을 auto 열에 분배합니다.
            JustifyContent::STRETCH
        } else {
            // Grid의 가로 정렬은 `flex-direction`과 상관없다.
            let main_axis = if grid_input.container.is_some() {
                FlexDirection::Row
            } else {
                style.flex_direction
            };
            to_taffy_justify_content(style.justify_content, main_axis, style.direction)
        },
        margin: Rect {
            top: to_taffy_length_percentage_auto(
                node,
                LayoutCssMathProperty::MarginTop,
                style.margin.top,
                calc_handles,
            )?,
            right: to_taffy_length_percentage_auto(
                node,
                LayoutCssMathProperty::MarginRight,
                style.margin.right,
                calc_handles,
            )?,
            bottom: to_taffy_length_percentage_auto(
                node,
                LayoutCssMathProperty::MarginBottom,
                style.margin.bottom,
                calc_handles,
            )?,
            left: to_taffy_length_percentage_auto(
                node,
                LayoutCssMathProperty::MarginLeft,
                style.margin.left,
                calc_handles,
            )?,
        },
        flex_basis: to_taffy_dimension(
            node,
            LayoutCssMathProperty::FlexBasis,
            style.flex_basis,
            calc_handles,
        )?,
        flex_direction: match style.flex_direction {
            FlexDirection::Row => TaffyFlexDirection::Row,
            FlexDirection::Column => TaffyFlexDirection::Column,
            FlexDirection::RowReverse => TaffyFlexDirection::RowReverse,
            FlexDirection::ColumnReverse => TaffyFlexDirection::ColumnReverse,
        },
        flex_wrap: match style.flex_wrap {
            FlexWrap::NoWrap => TaffyFlexWrap::NoWrap,
            FlexWrap::Wrap => TaffyFlexWrap::Wrap,
            FlexWrap::WrapReverse => TaffyFlexWrap::WrapReverse,
        },
        flex_grow: style.flex_grow,
        flex_shrink: style.flex_shrink,
        grid_template_columns: grid_columns,
        grid_template_rows: grid_rows,
        grid_template_column_names,
        grid_template_row_names,
        grid_auto_rows,
        grid_auto_columns,
        grid_auto_flow,
        ..Default::default()
    };
    let mut compact = CompactTaffyStyle::from(style);
    compact.block_kind = block_kind;
    if let Some(ratio) = style_ratio {
        compact.set_preferred_ratio(ratio);
    }
    compact.set_grid_template_areas(node, grid_template_areas)?;
    // The auxiliary normal-flow pass is not returned as final layout diagnostics.
    let trace_enabled = position_mode != PositionMode::Flow
        && grid_input.container.is_some_and(|container| {
            container.placement_mode == crate::GridPlacementMode::TrackSizing
                || container.track_sizing_trace_enabled
        });
    compact.set_track_sizing_trace_enabled(trace_enabled);
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    compact.set_fixture_cyclic_percentage_auto_repeat_enabled(
        grid_input.fixture_cyclic_percentage_auto_repeat,
    );
    if let Some(item) = grid_input.item {
        compact.set_grid_item_placement(
            grid::taffy_grid_placement_line(node, "grid-row-start", &item.row_start)?,
            grid::taffy_grid_placement_line(node, "grid-row-end", &item.row_end)?,
            grid::taffy_grid_placement_line(node, "grid-column-start", &item.column_start)?,
            grid::taffy_grid_placement_line(node, "grid-column-end", &item.column_end)?,
        );
    }
    Ok(compact)
}

fn to_taffy_overflow(value: LayoutOverflow) -> Overflow {
    match value {
        LayoutOverflow::Visible => Overflow::Visible,
        LayoutOverflow::Clip => Overflow::Clip,
        LayoutOverflow::Hidden => Overflow::Hidden,
        // C13.4가 gutter geometry를 정할 때까지 Taffy의 scrollbar width는 0으로 둡니다.
        LayoutOverflow::Scroll => Overflow::Scroll,
        // `auto`는 현재 layout profile에서 hidden과 같은 automatic minimum size를 사용합니다.
        LayoutOverflow::Auto => Overflow::Hidden,
    }
}

fn to_taffy_alignment_safety(safety: Option<AlignmentSafety>) -> TaffyAlignmentSafety {
    match safety {
        Some(AlignmentSafety::Safe) => TaffyAlignmentSafety::Safe,
        Some(AlignmentSafety::Unsafe) | None => TaffyAlignmentSafety::Unsafe,
    }
}

fn to_taffy_item_alignment_keyword(position: ItemAlignmentPosition) -> AlignItemsKeyword {
    match position {
        ItemAlignmentPosition::Start => AlignItemsKeyword::Start,
        ItemAlignmentPosition::End => AlignItemsKeyword::End,
        ItemAlignmentPosition::FlexStart => AlignItemsKeyword::FlexStart,
        ItemAlignmentPosition::FlexEnd => AlignItemsKeyword::FlexEnd,
        ItemAlignmentPosition::SelfStart => AlignItemsKeyword::SelfStart,
        ItemAlignmentPosition::SelfEnd => AlignItemsKeyword::SelfEnd,
        ItemAlignmentPosition::Center => AlignItemsKeyword::Center,
    }
}

fn to_taffy_align_items(value: LayoutAlignItems) -> AlignItems {
    match value {
        LayoutAlignItems::Normal => AlignItems::NORMAL,
        LayoutAlignItems::Stretch => AlignItems::STRETCH,
        LayoutAlignItems::FlexStart => AlignItems::FLEX_START,
        LayoutAlignItems::FlexEnd => AlignItems::FLEX_END,
        LayoutAlignItems::Center => AlignItems::CENTER,
        LayoutAlignItems::FirstBaseline => AlignItems::BASELINE,
        LayoutAlignItems::LastBaseline => AlignItems::LAST_BASELINE,
        LayoutAlignItems::Position { position, safety } => AlignItems {
            keyword: to_taffy_item_alignment_keyword(position),
            safety: to_taffy_alignment_safety(safety),
        },
    }
}

fn to_taffy_align_self(value: LayoutAlignSelf) -> Option<AlignSelf> {
    match value {
        LayoutAlignSelf::Auto => None,
        LayoutAlignSelf::Normal => Some(AlignSelf::NORMAL),
        LayoutAlignSelf::Stretch => Some(AlignSelf::STRETCH),
        LayoutAlignSelf::FlexStart => Some(AlignSelf::FLEX_START),
        LayoutAlignSelf::FlexEnd => Some(AlignSelf::FLEX_END),
        LayoutAlignSelf::Center => Some(AlignSelf::CENTER),
        LayoutAlignSelf::FirstBaseline => Some(AlignSelf::BASELINE),
        LayoutAlignSelf::LastBaseline => Some(AlignSelf::LAST_BASELINE),
        LayoutAlignSelf::Position { position, safety } => Some(AlignSelf {
            keyword: to_taffy_item_alignment_keyword(position),
            safety: to_taffy_alignment_safety(safety),
        }),
    }
}

fn to_taffy_content_alignment_keyword(position: ContentAlignmentPosition) -> AlignContentKeyword {
    match position {
        ContentAlignmentPosition::Start => AlignContentKeyword::Start,
        ContentAlignmentPosition::End => AlignContentKeyword::End,
        ContentAlignmentPosition::FlexStart => AlignContentKeyword::FlexStart,
        ContentAlignmentPosition::FlexEnd => AlignContentKeyword::FlexEnd,
        ContentAlignmentPosition::Center => AlignContentKeyword::Center,
    }
}

fn to_taffy_align_content(value: LayoutAlignContent) -> AlignContent {
    match value {
        LayoutAlignContent::Normal | LayoutAlignContent::Stretch => AlignContent::STRETCH,
        LayoutAlignContent::FlexStart => AlignContent::FLEX_START,
        LayoutAlignContent::FlexEnd => AlignContent::FLEX_END,
        LayoutAlignContent::Center => AlignContent::CENTER,
        LayoutAlignContent::SpaceBetween => AlignContent::SPACE_BETWEEN,
        LayoutAlignContent::SpaceAround => AlignContent::SPACE_AROUND,
        LayoutAlignContent::SpaceEvenly => AlignContent::SPACE_EVENLY,
        LayoutAlignContent::FirstBaseline => AlignContent::FLEX_START,
        LayoutAlignContent::Position { position, safety } => AlignContent {
            keyword: to_taffy_content_alignment_keyword(position),
            safety: to_taffy_alignment_safety(safety),
        },
    }
}

fn to_taffy_justify_content_keyword(
    position: JustifyContentPosition,
    direction: TextDirection,
    flex_direction: FlexDirection,
) -> AlignContentKeyword {
    match position {
        JustifyContentPosition::Start => AlignContentKeyword::Start,
        JustifyContentPosition::End => AlignContentKeyword::End,
        JustifyContentPosition::FlexStart => AlignContentKeyword::FlexStart,
        JustifyContentPosition::FlexEnd => AlignContentKeyword::FlexEnd,
        JustifyContentPosition::Center => AlignContentKeyword::Center,
        JustifyContentPosition::Left | JustifyContentPosition::Right
            if matches!(
                flex_direction,
                FlexDirection::Row | FlexDirection::RowReverse
            ) =>
        {
            let logical_start_is_left = direction == TextDirection::Ltr;
            let aligns_to_start = match position {
                JustifyContentPosition::Left => logical_start_is_left,
                JustifyContentPosition::Right => !logical_start_is_left,
                _ => unreachable!(),
            };
            if aligns_to_start {
                AlignContentKeyword::Start
            } else {
                AlignContentKeyword::End
            }
        }
        JustifyContentPosition::Left | JustifyContentPosition::Right => AlignContentKeyword::Start,
    }
}

fn to_taffy_justify_content(
    value: LayoutJustifyContent,
    flex_direction: FlexDirection,
    direction: TextDirection,
) -> JustifyContent {
    match value {
        LayoutJustifyContent::Normal | LayoutJustifyContent::FlexStart => {
            JustifyContent::FLEX_START
        }
        LayoutJustifyContent::Stretch => JustifyContent::STRETCH,
        LayoutJustifyContent::FlexEnd => JustifyContent::FLEX_END,
        LayoutJustifyContent::Center => JustifyContent::CENTER,
        LayoutJustifyContent::SpaceBetween => JustifyContent::SPACE_BETWEEN,
        LayoutJustifyContent::SpaceAround => JustifyContent::SPACE_AROUND,
        LayoutJustifyContent::SpaceEvenly => JustifyContent::SPACE_EVENLY,
        LayoutJustifyContent::Position { position, safety } => JustifyContent {
            keyword: to_taffy_justify_content_keyword(position, direction, flex_direction),
            safety: to_taffy_alignment_safety(safety),
        },
    }
}

pub(super) fn viewport_block_containing_style(viewport: crate::Viewport) -> CompactTaffyStyle {
    CompactTaffyStyle::from(Style {
        display: Display::Block,
        size: Size {
            width: Dimension::length(viewport.width),
            height: Dimension::length(viewport.height),
        },
        overflow: Point {
            x: Overflow::Hidden,
            y: Overflow::Hidden,
        },
        ..Default::default()
    })
}

fn calc_handle(
    node: NodeId,
    property: LayoutCssMathProperty,
    id: LayoutCalcId,
    handles: &BTreeMap<LayoutCalcId, *const ()>,
) -> Result<*const (), LayoutError> {
    handles
        .get(&id)
        .copied()
        .ok_or(LayoutError::MissingCssMath {
            node,
            property: property.name(),
            id,
        })
}

fn to_taffy_length_percentage(
    node: NodeId,
    property: LayoutCssMathProperty,
    value: LayoutLengthPercentage,
    handles: &BTreeMap<LayoutCalcId, *const ()>,
) -> Result<LengthPercentage, LayoutError> {
    match value {
        LayoutLengthPercentage::Auto => Err(LayoutError::InvalidStyle {
            node,
            field: property.name(),
        }),
        LayoutLengthPercentage::LengthPx(value) => Ok(LengthPercentage::length(value)),
        LayoutLengthPercentage::Percentage(value) => Ok(LengthPercentage::percent(value)),
        LayoutLengthPercentage::Calc(id) => Ok(LengthPercentage::calc(calc_handle(
            node, property, id, handles,
        )?)),
    }
}

fn to_taffy_length_percentage_auto(
    node: NodeId,
    property: LayoutCssMathProperty,
    value: LayoutLengthPercentage,
    handles: &BTreeMap<LayoutCalcId, *const ()>,
) -> Result<LengthPercentageAuto, LayoutError> {
    match value {
        LayoutLengthPercentage::Auto => Ok(LengthPercentageAuto::auto()),
        LayoutLengthPercentage::LengthPx(value) => Ok(LengthPercentageAuto::length(value)),
        LayoutLengthPercentage::Percentage(value) => Ok(LengthPercentageAuto::percent(value)),
        LayoutLengthPercentage::Calc(id) => Ok(LengthPercentageAuto::calc(calc_handle(
            node, property, id, handles,
        )?)),
    }
}

fn to_taffy_dimension(
    node: NodeId,
    property: LayoutCssMathProperty,
    dimension: LayoutDimension,
    handles: &BTreeMap<LayoutCalcId, *const ()>,
) -> Result<Dimension, LayoutError> {
    match dimension {
        LayoutDimension::Auto => Ok(Dimension::auto()),
        LayoutDimension::Fixed(value) => Ok(Dimension::length(value)),
        LayoutDimension::Percent(value) => Ok(Dimension::percent(value)),
        LayoutDimension::CyclicMinContentPercent(value) => Ok(Dimension::percent(value)),
        LayoutDimension::MinContent => Ok(Dimension::min_content()),
        LayoutDimension::MaxContent => Ok(Dimension::max_content()),
        LayoutDimension::FitContent => Ok(Dimension::fit_content()),
        LayoutDimension::Calc(id) => Ok(Dimension::calc(calc_handle(node, property, id, handles)?)),
    }
}

fn to_taffy_size_constraint(
    node: NodeId,
    property: LayoutCssMathProperty,
    dimension: LayoutDimension,
    handles: &BTreeMap<LayoutCalcId, *const ()>,
) -> Result<LengthPercentageAuto, LayoutError> {
    match dimension {
        LayoutDimension::Auto => Ok(LengthPercentageAuto::auto()),
        LayoutDimension::Fixed(value) => Ok(LengthPercentageAuto::length(value)),
        LayoutDimension::Percent(value) => Ok(LengthPercentageAuto::percent(value)),
        LayoutDimension::CyclicMinContentPercent(_) => {
            Err(LayoutError::UnsupportedIntrinsicSizing {
                node,
                reason: "cyclic min-content percentage는 size constraint에서 지원하지 않습니다",
            })
        }
        LayoutDimension::MinContent | LayoutDimension::MaxContent | LayoutDimension::FitContent => {
            Err(LayoutError::UnsupportedIntrinsicSizing {
                node,
                reason: "min/max-content와 fit-content는 size constraint에서 지원하지 않습니다",
            })
        }
        LayoutDimension::Calc(id) => Ok(LengthPercentageAuto::calc(calc_handle(
            node, property, id, handles,
        )?)),
    }
}
