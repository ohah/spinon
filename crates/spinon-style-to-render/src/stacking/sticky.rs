mod subtree;
pub(super) use subtree::StickySubtree;

use std::collections::BTreeMap;

use spinon_core::NodeId;
use spinon_render::{RuntimeScrollContainer, RuntimeStickyConstraint, RuntimeStickyEdge};
use spinon_style::{
    ComputedCssOverflow, ComputedCssPosition, ComputedCssSpacingValue, ComputedElementStyle,
};
use spinon_style_to_layout::{StickyInset, StyleLayoutOutput, sticky_inset};

use super::reserve::FallibleReserve;
use super::scroll::scroll_ancestors_for_node;
use crate::StyleRenderError;

pub(super) struct StickyLayoutContext<'a> {
    pub subtree: &'a StickySubtree,
    pub parent_by_node: &'a BTreeMap<NodeId, NodeId>,
    pub styles: &'a BTreeMap<NodeId, &'a ComputedElementStyle>,
    pub output: &'a StyleLayoutOutput,
    pub scroll_containers: &'a [RuntimeScrollContainer],
    pub scroll_offsets: &'a BTreeMap<NodeId, (f32, f32)>,
    pub scroll_ancestors: &'a [NodeId],
}

pub(super) fn sticky_constraint_for_node<R: FallibleReserve>(
    node: NodeId,
    style: &ComputedElementStyle,
    context: &StickyLayoutContext<'_>,
    reserve: &mut R,
) -> Result<RuntimeStickyConstraint, StyleRenderError> {
    if context.output.computed_styles.profile
        != spinon_style::ComputedStyleProfile::RuntimeBlockFlexOverflowClipV1
    {
        return Err(unsupported(
            node,
            "position",
            "sticky outside C12.5 fixture profile",
        ));
    }
    if style.layout_position != ComputedCssPosition::Sticky {
        return Err(unsupported(node, "position", "expected sticky"));
    }
    let inset = sticky_inset(style)
        .map_err(|property| unsupported(node, property, computed(style, property)))?;

    let horizontal = matches!(inset, StickyInset::Left(_) | StickyInset::Right(_));
    let margin = style.layout_spacing.margin;
    // 오른쪽에 붙을 때 일반 배치가 채운 왼쪽 자동 여백은 줄어들 수 있습니다.
    let auto_start =
        matches!(inset, StickyInset::Right(_)) && margin.left == ComputedCssSpacingValue::Auto;
    let padding = style.layout_spacing.padding;
    if !is_zero(margin.top)
        || !is_zero(margin.right)
        || !is_zero(margin.bottom)
        || !(is_zero(margin.left) || auto_start)
        || !is_zero(padding.top)
        || !is_zero(padding.right)
        || !is_zero(padding.bottom)
        || !is_zero(padding.left)
        || style.layout_border.top != 0.0
        || style.layout_border.right != 0.0
        || style.layout_border.bottom != 0.0
        || style.layout_border.left != 0.0
    {
        return Err(unsupported(
            node,
            "margin/padding/border",
            "nonzero sticky box edges",
        ));
    }
    if style
        .properties
        .get("direction")
        .is_some_and(|value| value != "ltr")
        || style
            .properties
            .get("writing-mode")
            .is_some_and(|value| value != "horizontal-tb")
    {
        return Err(unsupported(
            node,
            "writing-mode/direction",
            "non-horizontal-tb or rtl",
        ));
    }

    let parent = context
        .parent_by_node
        .get(&node)
        .copied()
        .ok_or(StyleRenderError::InvalidRoot)?;
    let parent_style = context
        .styles
        .get(&parent)
        .copied()
        .ok_or(StyleRenderError::MissingComputedStyle(parent))?;
    if !matches!(
        parent_style.layout_position,
        ComputedCssPosition::Static | ComputedCssPosition::Relative | ComputedCssPosition::Sticky
    ) || !matches!(
        parent_style.properties.get("display").map(String::as_str),
        Some("block" | "flow-root")
    ) {
        return Err(unsupported(
            node,
            "containing block",
            "부모는 static, relative 또는 sticky 블록이어야 합니다",
        ));
    }

    let mut cursor = Some(parent);
    let mut nearest_owner = None;
    let mut visited = 0_usize;
    while let Some(ancestor) = cursor {
        visited = visited
            .checked_add(1)
            .ok_or(StyleRenderError::InvalidRoot)?;
        if visited > context.parent_by_node.len().saturating_add(1) {
            return Err(StyleRenderError::InvalidRoot);
        }
        let ancestor_style = context
            .styles
            .get(&ancestor)
            .copied()
            .ok_or(StyleRenderError::MissingComputedStyle(ancestor))?;
        if !ancestor_style.fixed_containing_block_effects.is_empty() {
            return Err(unsupported(
                node,
                "ancestor containing-block effect",
                format!("ancestor {ancestor}"),
            ));
        }
        let (overflow, property) = if horizontal {
            (ancestor_style.layout_overflow_x, "overflow-x")
        } else {
            (ancestor_style.layout_overflow_y, "overflow-y")
        };
        let overflow = overflow.ok_or(StyleRenderError::MissingComputedProperty {
            node: ancestor,
            property,
        })?;
        match overflow {
            ComputedCssOverflow::Visible => {}
            // 같은 고정 하위 트리의 clip은 잘림만 만들고 스크롤 영역은 만들지 않습니다.
            ComputedCssOverflow::Clip if context.subtree.root(ancestor).is_some() => {}
            ComputedCssOverflow::Auto | ComputedCssOverflow::Scroll => {
                nearest_owner = Some(ancestor);
                break;
            }
            ComputedCssOverflow::Hidden | ComputedCssOverflow::Clip => {
                return Err(unsupported(
                    node,
                    if horizontal {
                        "nearest scroll ancestor overflow-x"
                    } else {
                        "nearest scroll ancestor overflow-y"
                    },
                    overflow_name(overflow),
                ));
            }
        }
        cursor = context.parent_by_node.get(&ancestor).copied();
    }
    let nearest_owner = nearest_owner
        .ok_or_else(|| unsupported(node, "nearest scroll owner", "no auto/scroll ancestor"))?;
    if context.subtree.root(nearest_owner).is_some() {
        return Err(unsupported(
            node,
            "nearest scroll owner",
            "안쪽 스크롤 영역에 다시 고정할 수 없습니다",
        ));
    }
    if context.scroll_ancestors.first().copied() != Some(nearest_owner) {
        return Err(unsupported(
            node,
            "nearest scroll owner",
            "scroll ancestry identity mismatch",
        ));
    }
    let owner = context
        .scroll_containers
        .iter()
        .find(|container| container.owner() == nearest_owner)
        .ok_or_else(|| unsupported(node, "nearest scroll owner", "snapshot owner missing"))?;
    let range = if horizontal {
        owner.max_offset_x_css_px()
    } else {
        owner.max_offset_y_css_px()
    };
    if range <= 0.0 {
        return Err(unsupported(
            node,
            "nearest scroll owner range",
            range.to_string(),
        ));
    }
    let used_edges = context
        .output
        .layout
        .used_box_edges
        .get(&nearest_owner)
        .copied()
        .ok_or(StyleRenderError::MissingComputedProperty {
            node: nearest_owner,
            property: "used padding and border edges",
        })?;
    let (edge, padding, distance, property) = match inset {
        StickyInset::Top(value) => (
            RuntimeStickyEdge::Top,
            used_edges.padding.top,
            value,
            "scrollport padding-top",
        ),
        StickyInset::Bottom(value) => (
            RuntimeStickyEdge::Bottom,
            used_edges.padding.bottom,
            value,
            "scrollport padding-bottom",
        ),
        StickyInset::Left(value) => (
            RuntimeStickyEdge::Left,
            used_edges.padding.left,
            value,
            "scrollport padding-left",
        ),
        StickyInset::Right(value) => (
            RuntimeStickyEdge::Right,
            used_edges.padding.right,
            value,
            "scrollport padding-right",
        ),
    };
    if !padding.is_finite() || padding < 0.0 {
        return Err(unsupported(node, property, padding.to_string()));
    }

    let sticky_frame = context
        .output
        .layout
        .frames
        .get(&node)
        .copied()
        .ok_or(StyleRenderError::MissingLayoutFrame(node))?;
    let containing_block_frame = context
        .output
        .layout
        .frames
        .get(&parent)
        .copied()
        .ok_or(StyleRenderError::MissingLayoutFrame(parent))?;
    let containing_block_edges = context
        .output
        .layout
        .used_box_edges
        .get(&parent)
        .copied()
        .ok_or(StyleRenderError::MissingComputedProperty {
            node: parent,
            property: "used padding and border edges",
        })?;
    let border = containing_block_edges.border;
    let inner = containing_block_edges.padding;
    let (start, end, extent, size, viewport, dimension) = if horizontal {
        (
            content_edge_inset(
                node,
                "containing block left content edge",
                border.left,
                inner.left,
            )?,
            content_edge_inset(
                node,
                "containing block right content edge",
                border.right,
                inner.right,
            )?,
            containing_block_frame.width,
            sticky_frame.width,
            owner.scrollport_css_px().width(),
            "containing block content width",
        )
    } else {
        (
            content_edge_inset(
                node,
                "containing block top content edge",
                border.top,
                inner.top,
            )?,
            content_edge_inset(
                node,
                "containing block bottom content edge",
                border.bottom,
                inner.bottom,
            )?,
            containing_block_frame.height,
            sticky_frame.height,
            owner.scrollport_css_px().height(),
            "containing block content height",
        )
    };
    let content_size = extent - start - end;
    if !content_size.is_finite() || content_size <= 0.0 {
        return Err(unsupported(node, dimension, content_size.to_string()));
    }
    if size > content_size || size > viewport {
        return Err(unsupported(
            node,
            "sticky box size",
            "box does not fit scrollport and containing block",
        ));
    }
    let containing_block_scroll_ancestors = scroll_ancestors_for_node(
        parent,
        parent_style,
        context.parent_by_node,
        context.scroll_offsets,
        reserve,
    )?;
    let constraint = RuntimeStickyConstraint::for_edge(
        nearest_owner,
        spinon_render::CssRect::new(
            containing_block_frame.x,
            containing_block_frame.y,
            containing_block_frame.width,
            containing_block_frame.height,
        )
        .map_err(|_| StyleRenderError::InvalidFrame(parent))?,
        containing_block_scroll_ancestors,
        edge,
        [start, end],
        padding,
        distance,
    )?;
    Ok(constraint)
}

fn is_zero(value: ComputedCssSpacingValue) -> bool {
    matches!(value, ComputedCssSpacingValue::LengthPx(value) if value == 0.0)
}

fn content_edge_inset(
    node: NodeId,
    property: &'static str,
    border: f32,
    padding: f32,
) -> Result<f32, StyleRenderError> {
    if !border.is_finite() || border < 0.0 || !padding.is_finite() || padding < 0.0 {
        return Err(unsupported(
            node,
            property,
            format!("border={border}, padding={padding}"),
        ));
    }
    let inset = border + padding;
    if !inset.is_finite() {
        return Err(unsupported(node, property, inset.to_string()));
    }
    Ok(inset)
}

fn computed(style: &ComputedElementStyle, property: &'static str) -> String {
    style
        .properties
        .get(property)
        .cloned()
        .unwrap_or_else(|| "<missing computed value>".to_owned())
}

fn overflow_name(value: ComputedCssOverflow) -> &'static str {
    match value {
        ComputedCssOverflow::Visible => "visible",
        ComputedCssOverflow::Clip => "clip",
        ComputedCssOverflow::Hidden => "hidden",
        ComputedCssOverflow::Scroll => "scroll",
        ComputedCssOverflow::Auto => "auto",
    }
}

fn unsupported(node: NodeId, property: &'static str, value: impl Into<String>) -> StyleRenderError {
    StyleRenderError::UnsupportedComputedValue {
        node,
        property,
        value: value.into(),
    }
}
