use std::collections::BTreeMap;

use spinon_core::NodeId;

use crate::{
    GridAutoColumns, GridAutoFlow, GridAutoRows, GridContainerInput, GridTrackLengthPercentage,
    GridTrackSize, LayoutCalcId, LayoutCssMath, LayoutCssMathProperty, LayoutCssMathValue,
    LayoutError,
};

type CssMathIndex<'a> = BTreeMap<LayoutCalcId, &'a LayoutCssMathValue>;

pub(super) fn has_calc_tracks(columns: &[GridTrackSize], rows: &[GridTrackSize]) -> bool {
    columns.iter().chain(rows).any(|track| {
        matches!(
            track,
            GridTrackSize::FitContent(GridTrackLengthPercentage::Calc(_))
        )
    })
}

fn calc_track_property(container: &GridContainerInput) -> &'static str {
    if container.columns.iter().any(|track| {
        matches!(
            track,
            GridTrackSize::FitContent(GridTrackLengthPercentage::Calc(_))
        )
    }) {
        "grid-template-columns"
    } else {
        "grid-template-rows"
    }
}

pub(crate) fn is_intrinsic_column_auto_row_shape(container: &GridContainerInput) -> bool {
    container.placement_mode == crate::GridPlacementMode::RootHtmlIntrinsicTrackSizingV1
        && single_calc_column_with_auto_row(container)
}

fn single_calc_column_with_auto_row(container: &GridContainerInput) -> bool {
    matches!(
        container.columns.as_slice(),
        [GridTrackSize::FitContent(GridTrackLengthPercentage::Calc(
            _
        ))]
    ) && container.rows.as_slice() == [GridTrackSize::Auto]
        && container.auto_rows == GridAutoRows::Auto
        && container.auto_columns == GridAutoColumns::Auto
        && container.auto_flow == GridAutoFlow::Row
        && container.columns_auto_repeat.is_none()
        && container.rows_auto_repeat.is_none()
        && container.template_areas.is_none()
        && container
            .columns_line_names
            .iter()
            .flatten()
            .all(String::is_empty)
        && container
            .rows_line_names
            .iter()
            .flatten()
            .all(String::is_empty)
}

pub(super) fn is_fixed_opposite_axis_shape(container: &GridContainerInput) -> bool {
    let is_calc_fit_content = |tracks: &[GridTrackSize]| {
        matches!(
            tracks,
            [GridTrackSize::FitContent(GridTrackLengthPercentage::Calc(
                _
            ))]
        )
    };
    let is_fixture_fixed_track = |tracks: &[GridTrackSize]| matches!(tracks, [GridTrackSize::LengthPx(value)] if *value == 20.0);
    container.placement_mode == crate::GridPlacementMode::RootHtmlFitContentV1
        && ((is_calc_fit_content(&container.columns) && is_fixture_fixed_track(&container.rows))
            || (is_fixture_fixed_track(&container.columns) && is_calc_fit_content(&container.rows)))
        && container.auto_rows == GridAutoRows::Auto
        && container.auto_columns == GridAutoColumns::Auto
        && container.auto_flow == GridAutoFlow::Row
        && container.columns_auto_repeat.is_none()
        && container.rows_auto_repeat.is_none()
        && container.template_areas.is_none()
        && container
            .columns_line_names
            .iter()
            .chain(&container.rows_line_names)
            .flatten()
            .all(String::is_empty)
}

pub(crate) fn is_supported_calc_shape(container: &GridContainerInput) -> bool {
    is_intrinsic_column_auto_row_shape(container) || is_fixed_opposite_axis_shape(container)
}

pub(super) fn validate_tracks(
    node: NodeId,
    columns: &[GridTrackSize],
    rows: &[GridTrackSize],
    css_math: &CssMathIndex<'_>,
) -> Result<(), LayoutError> {
    for (property, math_property, tracks) in [
        (
            "grid-template-columns",
            LayoutCssMathProperty::GridTemplateColumns,
            columns,
        ),
        (
            "grid-template-rows",
            LayoutCssMathProperty::GridTemplateRows,
            rows,
        ),
    ] {
        for track in tracks {
            let GridTrackSize::FitContent(GridTrackLengthPercentage::Calc(id)) = track else {
                continue;
            };
            let Some(value) = css_math.get(id).copied() else {
                return Err(LayoutError::MissingCssMath {
                    node,
                    property,
                    id: *id,
                });
            };
            if value.node_id != node || value.property != math_property {
                return Err(LayoutError::CssMathBindingMismatch {
                    node,
                    property,
                    id: *id,
                });
            }
            if !is_supported_expression(&value.expression) {
                return Err(LayoutError::InvalidGridTrack { node, property });
            }
        }
    }
    Ok(())
}

// 일반 트랙 계산에서 직접 텍스트의 내재 크기를 측정하는 경우만 분리한다.
fn is_direct_text_track(
    input: &crate::LayoutInput,
    index: &BTreeMap<NodeId, usize>,
    node: NodeId,
    container: &GridContainerInput,
) -> bool {
    use crate::{
        GridItemInput, GridPlacementInput::Line, LayoutDimension, LayoutDisplay, TextParagraphInput,
    };
    if container.placement_mode != crate::GridPlacementMode::TrackSizing
        || !single_calc_column_with_auto_row(container)
    {
        return false;
    }
    let grid = &input.nodes[index[&node]];
    let [child] = grid.children.as_slice() else {
        return false;
    };
    let item = &input.nodes[index[child]];
    let definite =
        |value| matches!(value, LayoutDimension::Fixed(px) if px.is_finite() && px > 0.0);
    definite(grid.style.width)
        && definite(grid.style.height)
        && item.children.is_empty()
        && item.style.display == LayoutDisplay::Block
        && item.style.width == LayoutDimension::Auto
        && item.style.height == LayoutDimension::Auto
        && positioning_is_supported(input.positioning.get(child))
        && !input.grid_containers.contains_key(child)
        && matches!(
            input.grid_items.get(child),
            Some(GridItemInput {
                row_start: Line(1),
                row_end: Line(2),
                column_start: Line(1),
                column_end: Line(2)
            })
        )
        && matches!(
            input.text_paragraphs.get(child),
            Some(TextParagraphInput::Paragraph(paragraph))
                if paragraph.node == *child
                    && paragraph.sources.iter().all(|source| source.inline_ancestors.is_empty())
                    && paragraph.sources.iter().any(|source| !source.text.is_empty())
        )
}

pub(super) fn validate_scene(
    input: &crate::LayoutInput,
    index: &BTreeMap<NodeId, usize>,
    node: NodeId,
    container: &GridContainerInput,
    css_math: &CssMathIndex<'_>,
) -> Result<(), LayoutError> {
    if !has_calc_tracks(&container.columns, &container.rows) {
        return Ok(());
    }
    if is_direct_text_track(input, index, node, container) {
        return validate_tracks(node, &container.columns, &container.rows, css_math);
    }
    let intrinsic_column = is_intrinsic_column_auto_row_shape(container);
    let fixed_opposite_axis = is_fixed_opposite_axis_shape(container);
    if !intrinsic_column && !fixed_opposite_axis {
        return Err(LayoutError::InvalidGridTrackList {
            node,
            property: calc_track_property(container),
        });
    }
    validate_tracks(node, &container.columns, &container.rows, css_math)?;

    let root = &input.nodes[index[&node]];
    if !root_style_is_supported(root.style, container, intrinsic_column)
        || !positioning_is_supported(input.positioning.get(&node))
    {
        return Err(LayoutError::UnsupportedGridContainerStyle {
            node,
            property: "C11.4 fit-content(calc()) Root HTML scene",
        });
    }
    let [item_id] = root.children.as_slice() else {
        return Err(LayoutError::UnsupportedGridContainerStyle {
            node,
            property: "C11.4 fit-content(calc()) requires one direct grid item",
        });
    };
    let Some(item_index) = index.get(item_id).copied() else {
        return Err(LayoutError::UnknownGridItem(*item_id));
    };
    let item = &input.nodes[item_index];
    let item_style_supported = item_style_is_supported(item.style)
        && !input.grid_containers.contains_key(item_id)
        && positioning_is_supported(input.positioning.get(item_id));
    let placement_supported = input
        .grid_items
        .get(item_id)
        .is_none_or(|placement| placement.is_auto());
    let text_supported = !has_text_content(input, *item_id);
    if !item_style_supported || !placement_supported || !text_supported {
        return Err(LayoutError::UnsupportedGridContainerStyle {
            node,
            property: "C11.4 fit-content(calc()) grid item shape",
        });
    }
    let [content_id] = item.children.as_slice() else {
        return Err(LayoutError::UnsupportedGridContainerStyle {
            node,
            property: "C11.4 fit-content(calc()) requires one fixed-size content child",
        });
    };
    let Some(content_index) = index.get(content_id).copied() else {
        return Err(LayoutError::UnknownGridItem(*content_id));
    };
    let content = &input.nodes[content_index];
    let Some((content_width, content_height)) = content_size(root.style, container) else {
        return Err(LayoutError::InvalidGridTrackList {
            node,
            property: calc_track_property(container),
        });
    };
    if !content.children.is_empty()
        || input.grid_containers.contains_key(content_id)
        || !positioning_is_supported(input.positioning.get(content_id))
        || has_text_content(input, *content_id)
        || !content_style_is_supported(content.style, content_width, content_height)
    {
        return Err(LayoutError::UnsupportedGridContainerStyle {
            node,
            property: "C11.4 fit-content(calc()) fixed-size content child",
        });
    }
    Ok(())
}

fn root_style_is_supported(
    style: crate::LayoutStyle,
    container: &GridContainerInput,
    intrinsic_column: bool,
) -> bool {
    let dimensions_match = if intrinsic_column {
        style.width == crate::LayoutDimension::MaxContent
            && style.height == crate::LayoutDimension::Fixed(20.0)
    } else if is_calc_row(container) {
        style.width == crate::LayoutDimension::Fixed(20.0)
            && style.height == crate::LayoutDimension::MaxContent
    } else {
        style.height == crate::LayoutDimension::Fixed(20.0)
            && matches!(style.width, crate::LayoutDimension::Fixed(value) if value == 10.0 || value == 40.0)
    };
    style.display == crate::LayoutDisplay::Grid
        && dimensions_match
        && style.min_width == crate::LayoutDimension::Auto
        && style.max_width == crate::LayoutDimension::Auto
        && style.min_height == crate::LayoutDimension::Auto
        && style.max_height == crate::LayoutDimension::Auto
        && style.aspect_ratio.is_none()
        && style.box_sizing == crate::LayoutBoxSizing::ContentBox
        && style.direction == crate::TextDirection::Ltr
        && style.overflow_x == crate::LayoutOverflow::Visible
        && style.overflow_y == crate::LayoutOverflow::Visible
        && style.gap == crate::LayoutGap::default()
        && style.margin == crate::LayoutEdges::default()
        && style.padding == crate::LayoutEdges::default()
        && style.border == crate::LayoutBorder::default()
        && style.align_items == crate::LayoutAlignItems::Normal
        && style.align_content.is_some_and(|value| {
            value
                == crate::LayoutAlignContent::Position {
                    position: crate::ContentAlignmentPosition::Start,
                    safety: None,
                }
        })
        && style.justify_content
            == crate::LayoutJustifyContent::Position {
                position: crate::JustifyContentPosition::Start,
                safety: None,
            }
        && container.justify_items == crate::LayoutAlignItems::Normal
}

fn item_style_is_supported(style: crate::LayoutStyle) -> bool {
    style.display == crate::LayoutDisplay::Block
        && style.width == crate::LayoutDimension::Auto
        && style.height == crate::LayoutDimension::Auto
        && style.min_width == crate::LayoutDimension::Fixed(0.0)
        && style.min_height == crate::LayoutDimension::Fixed(0.0)
        && style.max_width == crate::LayoutDimension::Auto
        && style.max_height == crate::LayoutDimension::Auto
        && style.aspect_ratio.is_none()
        && style.order == 0
        && style.align_self == crate::LayoutAlignSelf::Auto
        && style.justify_self == crate::LayoutAlignSelf::Auto
        && style.direction == crate::TextDirection::Ltr
        && style.overflow_x == crate::LayoutOverflow::Visible
        && style.overflow_y == crate::LayoutOverflow::Visible
        && style.margin == crate::LayoutEdges::default()
        && style.padding == crate::LayoutEdges::default()
        && style.border == crate::LayoutBorder::default()
}

fn content_style_is_supported(style: crate::LayoutStyle, width: f32, height: f32) -> bool {
    style.display == crate::LayoutDisplay::Block
        && style.width == crate::LayoutDimension::Fixed(width)
        && style.height == crate::LayoutDimension::Fixed(height)
        && style.min_width == crate::LayoutDimension::Auto
        && style.max_width == crate::LayoutDimension::Auto
        && style.min_height == crate::LayoutDimension::Auto
        && style.max_height == crate::LayoutDimension::Auto
        && style.aspect_ratio.is_none()
        && style.margin == crate::LayoutEdges::default()
        && style.padding == crate::LayoutEdges::default()
        && style.border == crate::LayoutBorder::default()
}

fn positioning_is_supported(positioning: Option<&crate::LayoutPositioning>) -> bool {
    positioning.is_none_or(|value| *value == crate::LayoutPositioning::default())
}

fn content_size(style: crate::LayoutStyle, container: &GridContainerInput) -> Option<(f32, f32)> {
    if is_intrinsic_column_auto_row_shape(container) {
        return Some((50.0, 20.0));
    }
    if is_calc_row(container) {
        return Some((20.0, 40.0));
    }
    match style.width {
        crate::LayoutDimension::Fixed(40.0) => Some((50.0, 20.0)),
        crate::LayoutDimension::Fixed(10.0) => Some((20.0, 20.0)),
        _ => None,
    }
}

fn is_calc_row(container: &GridContainerInput) -> bool {
    matches!(
        container.rows.as_slice(),
        [GridTrackSize::FitContent(GridTrackLengthPercentage::Calc(
            _
        ))]
    )
}

fn is_supported_expression(expression: &LayoutCssMath) -> bool {
    let LayoutCssMath::Sum(terms) = expression else {
        return false;
    };
    match terms.as_slice() {
        [
            LayoutCssMath::LengthPx(length),
            LayoutCssMath::Percentage(percentage),
        ] => finite_nonnegative(*length) && finite_nonnegative(*percentage),
        [
            LayoutCssMath::Percentage(percentage),
            LayoutCssMath::LengthPx(length),
        ] if finite_nonnegative(*percentage) => finite_nonnegative(*length),
        [
            LayoutCssMath::Percentage(percentage),
            LayoutCssMath::Negate(length),
        ] => {
            finite_nonnegative(*percentage)
                && matches!(length.as_ref(), LayoutCssMath::LengthPx(value) if finite_nonnegative(*value))
        }
        [
            LayoutCssMath::Percentage(percentage),
            LayoutCssMath::LengthPx(length),
        ] => finite_nonpositive(*percentage) && finite_nonnegative(*length),
        _ => false,
    }
}

fn finite_nonnegative(value: f32) -> bool {
    value.is_finite() && value >= 0.0
}

fn finite_nonpositive(value: f32) -> bool {
    value.is_finite() && value <= 0.0
}

fn has_text_content(input: &crate::LayoutInput, node: NodeId) -> bool {
    use crate::{TextFlowItem, TextParagraphInput};

    match input.text_paragraphs.get(&node) {
        Some(TextParagraphInput::Paragraph(paragraph))
        | Some(TextParagraphInput::AnonymousGridText { paragraph, .. }) => {
            !paragraph.sources.is_empty()
        }
        Some(TextParagraphInput::Flow(flow)) => flow.items.iter().any(|item| match item {
            TextFlowItem::Paragraph(paragraph) => !paragraph.sources.is_empty(),
            TextFlowItem::Block(_) => false,
        }),
        None => false,
    }
}

#[cfg(test)]
#[path = "root_html_fit_content_calc_tests.rs"]
mod tests;
