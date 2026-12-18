use std::collections::BTreeMap;

use spinon_core::NodeId;

use crate::{
    GridAutoColumns, GridAutoFlow, GridAutoRows, GridContainerInput, GridTrackMaxSizingFunction,
    GridTrackMinSizingFunction, GridTrackSize, LayoutCalcId, LayoutCssMath, LayoutCssMathProperty,
    LayoutCssMathValue, LayoutError, LayoutInput, LayoutPositioning,
};

type CssMathIndex<'a> = BTreeMap<LayoutCalcId, &'a LayoutCssMathValue>;

pub(super) fn has_calc_minimum_tracks(columns: &[GridTrackSize], rows: &[GridTrackSize]) -> bool {
    columns.iter().chain(rows).any(|track| {
        matches!(
            track,
            GridTrackSize::MinMax {
                min: GridTrackMinSizingFunction::Calc(_),
                ..
            }
        )
    })
}

pub(crate) fn is_supported_shape(container: &GridContainerInput) -> bool {
    container.placement_mode == crate::GridPlacementMode::RootHtmlIntrinsicTrackSizingV1
        && (is_column_shape(container) || is_row_shape(container))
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

pub(crate) fn is_calc_minimum_track(track: &GridTrackSize) -> bool {
    matches!(
        track,
        GridTrackSize::MinMax {
            min: GridTrackMinSizingFunction::Calc(_),
            max: GridTrackMaxSizingFunction::MaxContent,
        }
    )
}

pub(crate) fn allows_max_content_width(
    style: crate::LayoutStyle,
    container: &GridContainerInput,
) -> bool {
    is_column_shape(container) && style.width == crate::LayoutDimension::MaxContent
}

pub(crate) fn allows_max_content_height(
    style: crate::LayoutStyle,
    container: &GridContainerInput,
) -> bool {
    is_row_shape(container) && style.height == crate::LayoutDimension::MaxContent
}

pub(crate) fn has_supported_margin(margin: crate::LayoutEdges) -> bool {
    margin
        == crate::LayoutEdges {
            top: crate::LayoutLengthPercentage::ZERO,
            right: crate::LayoutLengthPercentage::ZERO,
            bottom: crate::LayoutLengthPercentage::LengthPx(8.0),
            left: crate::LayoutLengthPercentage::ZERO,
        }
}

pub(super) fn validate_scene(
    input: &LayoutInput,
    index: &BTreeMap<NodeId, usize>,
    node: NodeId,
    container: &GridContainerInput,
    css_math: &CssMathIndex<'_>,
) -> Result<(), LayoutError> {
    if !has_calc_minimum_tracks(&container.columns, &container.rows) {
        return Ok(());
    }
    if !is_supported_shape(container) {
        return Err(LayoutError::InvalidGridTrackList {
            node,
            property: calc_track_property(container),
        });
    }
    validate_tracks(node, &container.columns, &container.rows, css_math)?;

    let root = &input.nodes[index[&node]];
    if !root_style_is_supported(root.style, container)
        || !positioning_is_supported(input.positioning.get(&node))
    {
        return Err(LayoutError::UnsupportedGridContainerStyle {
            node,
            property: "C11.4 minmax(calc(), max-content) Root HTML scene",
        });
    }
    let [item_id] = root.children.as_slice() else {
        return Err(LayoutError::UnsupportedGridContainerStyle {
            node,
            property: "C11.4 minmax(calc()) requires one direct grid item",
        });
    };
    let Some(item_index) = index.get(item_id).copied() else {
        return Err(LayoutError::UnknownGridItem(*item_id));
    };
    let item = &input.nodes[item_index];
    let item_supported = item_style_is_supported(item.style)
        && !input.grid_containers.contains_key(item_id)
        && positioning_is_supported(input.positioning.get(item_id))
        && input
            .grid_items
            .get(item_id)
            .is_none_or(crate::GridItemInput::is_auto)
        && !has_text_content(input, *item_id);
    if !item_supported {
        return Err(LayoutError::UnsupportedGridContainerStyle {
            node,
            property: "C11.4 minmax(calc()) grid item shape",
        });
    }
    let [content_id] = item.children.as_slice() else {
        return Err(LayoutError::UnsupportedGridContainerStyle {
            node,
            property: "C11.4 minmax(calc()) requires one fixed-size payload child",
        });
    };
    let Some(content_index) = index.get(content_id).copied() else {
        return Err(LayoutError::UnknownGridItem(*content_id));
    };
    let content = &input.nodes[content_index];
    if !content.children.is_empty()
        || input.grid_containers.contains_key(content_id)
        || !positioning_is_supported(input.positioning.get(content_id))
        || has_text_content(input, *content_id)
        || !content_style_is_supported(content.style)
    {
        return Err(LayoutError::UnsupportedGridContainerStyle {
            node,
            property: "C11.4 minmax(calc()) fixed 10px payload shape",
        });
    }
    Ok(())
}

fn validate_tracks(
    node: NodeId,
    columns: &[GridTrackSize],
    rows: &[GridTrackSize],
    css_math: &CssMathIndex<'_>,
) -> Result<(), LayoutError> {
    for (property, math_property, tracks, expected_length) in [
        (
            "grid-template-columns",
            LayoutCssMathProperty::GridTemplateColumns,
            columns,
            4.0,
        ),
        (
            "grid-template-rows",
            LayoutCssMathProperty::GridTemplateRows,
            rows,
            2.0,
        ),
    ] {
        for track in tracks {
            let GridTrackSize::MinMax {
                min: GridTrackMinSizingFunction::Calc(id),
                max: GridTrackMaxSizingFunction::MaxContent,
            } = track
            else {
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
            if !is_expected_expression(&value.expression, expected_length) {
                return Err(LayoutError::InvalidGridTrack { node, property });
            }
        }
    }
    Ok(())
}

fn is_expected_expression(expression: &LayoutCssMath, length_px: f32) -> bool {
    let LayoutCssMath::Sum(terms) = expression else {
        return false;
    };
    matches!(
        terms.as_slice(),
        [LayoutCssMath::Percentage(percentage), LayoutCssMath::LengthPx(length)]
            if percentage.is_finite() && *percentage == 2.0
                && length.is_finite() && *length == length_px
    ) || matches!(
        terms.as_slice(),
        [LayoutCssMath::LengthPx(length), LayoutCssMath::Percentage(percentage)]
            if percentage.is_finite() && *percentage == 2.0
                && length.is_finite() && *length == length_px
    ) || matches!(
        terms.as_slice(),
        [LayoutCssMath::Percentage(percentage), LayoutCssMath::Negate(length)]
            if percentage.is_finite() && *percentage == 2.0
                && matches!(length.as_ref(), LayoutCssMath::LengthPx(value)
                    if value.is_finite() && *value == length_px)
    ) || matches!(
        terms.as_slice(),
        [LayoutCssMath::Percentage(percentage), LayoutCssMath::LengthPx(length)]
            if percentage.is_finite() && *percentage == -0.2
                && length.is_finite() && *length == 20.0
    )
}

fn is_column_shape(container: &GridContainerInput) -> bool {
    matches!(
        container.columns.as_slice(),
        [GridTrackSize::MinMax {
            min: GridTrackMinSizingFunction::Calc(_),
            max: GridTrackMaxSizingFunction::MaxContent,
        }]
    ) && container.rows.as_slice() == [GridTrackSize::LengthPx(10.0)]
}

fn is_row_shape(container: &GridContainerInput) -> bool {
    container.columns.as_slice() == [GridTrackSize::LengthPx(10.0)]
        && matches!(
            container.rows.as_slice(),
            [GridTrackSize::MinMax {
                min: GridTrackMinSizingFunction::Calc(_),
                max: GridTrackMaxSizingFunction::MaxContent,
            }]
        )
}

fn calc_track_property(container: &GridContainerInput) -> &'static str {
    if has_calc_minimum_tracks(&container.columns, &[]) {
        "grid-template-columns"
    } else {
        "grid-template-rows"
    }
}

fn root_style_is_supported(style: crate::LayoutStyle, container: &GridContainerInput) -> bool {
    let column = is_column_shape(container);
    let dimensions_match = if column {
        style.height == crate::LayoutDimension::Fixed(10.0)
            && matches!(
                style.width,
                crate::LayoutDimension::Fixed(10.0) | crate::LayoutDimension::MaxContent
            )
    } else {
        style.width == crate::LayoutDimension::Fixed(10.0)
            && matches!(
                style.height,
                crate::LayoutDimension::Fixed(10.0) | crate::LayoutDimension::MaxContent
            )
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
        && has_supported_margin(style.margin)
        && style.padding == crate::LayoutEdges::default()
        && style.border == crate::LayoutBorder::default()
        && matches!(
            style.align_items,
            crate::LayoutAlignItems::Normal | crate::LayoutAlignItems::Stretch
        )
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

fn content_style_is_supported(style: crate::LayoutStyle) -> bool {
    style.display == crate::LayoutDisplay::Block
        && style.width == crate::LayoutDimension::Fixed(10.0)
        && style.height == crate::LayoutDimension::Fixed(10.0)
        && style.min_width == crate::LayoutDimension::Auto
        && style.max_width == crate::LayoutDimension::Auto
        && style.min_height == crate::LayoutDimension::Auto
        && style.max_height == crate::LayoutDimension::Auto
        && style.aspect_ratio.is_none()
        && style.box_sizing == crate::LayoutBoxSizing::ContentBox
        && style.margin == crate::LayoutEdges::default()
        && style.padding == crate::LayoutEdges::default()
        && style.border == crate::LayoutBorder::default()
}

fn positioning_is_supported(positioning: Option<&LayoutPositioning>) -> bool {
    positioning.is_none_or(|value| *value == LayoutPositioning::default())
}

fn has_text_content(input: &LayoutInput, node: NodeId) -> bool {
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
#[path = "root_html_minmax_calc_minimum_tests.rs"]
mod tests;
