mod subtree;
pub(super) use subtree::StickySubtree;

use std::collections::BTreeMap;

use spinon_core::NodeId;
use spinon_render::{RuntimeScrollContainer, RuntimeStickyConstraint, RuntimeStickyEdge};
use spinon_style::{
    ComputedCssOverflow, ComputedCssPosition, ComputedCssSpacingValue, ComputedElementStyle,
};
use spinon_style_to_layout::{StickyDistance, StickyInset, StyleLayoutOutput, sticky_insets};

use super::reserve::FallibleReserve;
use super::scroll::scroll_ancestors_for_node;
use crate::StyleRenderError;

#[derive(Clone, Copy, PartialEq)]
enum Axis {
    Horizontal,
    Vertical,
}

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
    let insets = sticky_insets(style)
        .map_err(|property| unsupported(node, property, computed(style, property)))?;

    let margin = style.layout_spacing.margin;
    // 좌우 고정은 가운데 정렬에 사용한 두 자동 여백을 줄일 수 있습니다.
    let centered = insets[2].is_some()
        && insets[3].is_some()
        && margin.left == ComputedCssSpacingValue::Auto
        && margin.right == ComputedCssSpacingValue::Auto;
    let auto_start = insets[3].is_some() && margin.left == ComputedCssSpacingValue::Auto;
    let padding = style.layout_spacing.padding;
    if !is_zero(margin.top)
        || !(is_zero(margin.right) || centered)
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

    let horizontal = insets[2].is_some() || insets[3].is_some();
    let vertical = insets[0].is_some() || insets[1].is_some();
    let axes: &[Axis] = match (horizontal, vertical) {
        (true, true) => &[Axis::Vertical, Axis::Horizontal],
        (true, false) => &[Axis::Horizontal],
        (false, true) => &[Axis::Vertical],
        (false, false) => return Err(unsupported(node, "top", "auto")),
    };
    let owner = nearest_scrollport(node, parent, context, axes)?;
    let nearest_owner = owner.owner();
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
    let containing_block_scroll_ancestors = scroll_ancestors_for_node(
        parent,
        parent_style,
        context.parent_by_node,
        context.scroll_offsets,
        reserve,
    )?;
    let parent_frame = spinon_render::CssRect::new(
        containing_block_frame.x,
        containing_block_frame.y,
        containing_block_frame.width,
        containing_block_frame.height,
    )
    .map_err(|_| StyleRenderError::InvalidFrame(parent))?;
    let mut lineage = containing_block_scroll_ancestors;
    let mut constraint: Option<RuntimeStickyConstraint> = None;
    for &axis in axes {
        let (start, end, extent, size, viewport, dimension) = if axis == Axis::Horizontal {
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
        let sides = if axis == Axis::Horizontal {
            &insets[2..]
        } else {
            &insets[..2]
        };
        for &inset in sides.iter().flatten() {
            let p = used_edges.padding;
            let (edge, padding, far, distance, property) = match inset {
                StickyInset::Top(value) => (RuntimeStickyEdge::Top, p.top, p.bottom, value, "top"),
                StickyInset::Bottom(value) => {
                    (RuntimeStickyEdge::Bottom, p.bottom, p.top, value, "bottom")
                }
                StickyInset::Left(value) => {
                    (RuntimeStickyEdge::Left, p.left, p.right, value, "left")
                }
                StickyInset::Right(value) => {
                    (RuntimeStickyEdge::Right, p.right, p.left, value, "right")
                }
            };
            let distance = resolve_distance(node, property, distance, viewport, padding, far)?;
            let content = [start, end];
            constraint = Some(match constraint {
                Some(c) => c.with_edge(edge, content, padding, distance)?,
                None => RuntimeStickyConstraint::for_edge(
                    nearest_owner,
                    parent_frame,
                    std::mem::take(&mut lineage),
                    edge,
                    content,
                    padding,
                    distance,
                )?,
            });
        }
    }
    constraint.ok_or(StyleRenderError::InvalidRoot)
}

fn resolve_distance(
    node: NodeId,
    property: &'static str,
    distance: StickyDistance,
    viewport: f32,
    near: f32,
    far: f32,
) -> Result<f32, StyleRenderError> {
    if !near.is_finite() || near < 0.0 {
        return Err(unsupported(node, property, format!("padding={near}")));
    }
    let px = match distance {
        StickyDistance::LengthPx(px) => px,
        StickyDistance::Percentage(ratio) => {
            // 테두리 안쪽 크기에서 양쪽 패딩을 한 번만 제외합니다.
            let basis = viewport - (near + far);
            let px = basis * ratio;
            if !far.is_finite() || far < 0.0 || basis < 0.0 || !px.is_finite() {
                return Err(unsupported(
                    node,
                    property,
                    format!("ratio={ratio}, basis={basis}"),
                ));
            }
            px
        }
    };
    // Chrome은 고정 거리를 1/64 CSS px 단위에서 0 방향으로 자릅니다.
    // f32의 유한한 큰 길이에 64를 곱해도 넘치지 않도록 변환 뒤 계산합니다.
    Ok(((f64::from(px) * 64.).trunc() / 64.) as f32)
}

fn nearest_scrollport<'a>(
    node: NodeId,
    parent: NodeId,
    context: &StickyLayoutContext<'a>,
    axes: &[Axis],
) -> Result<&'a RuntimeScrollContainer, StyleRenderError> {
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
        let mut scrolls = false;
        let mut passes = false;
        for &axis in axes {
            let (overflow, property) = if axis == Axis::Horizontal {
                (ancestor_style.layout_overflow_x, "overflow-x")
            } else {
                (ancestor_style.layout_overflow_y, "overflow-y")
            };
            let overflow = overflow.ok_or(StyleRenderError::MissingComputedProperty {
                node: ancestor,
                property,
            })?;
            match overflow {
                ComputedCssOverflow::Visible => passes = true,
                // 같은 고정 하위 트리의 clip은 잘림만 만들고 스크롤 영역은 만들지 않습니다.
                ComputedCssOverflow::Clip if context.subtree.root(ancestor).is_some() => {
                    passes = true
                }
                ComputedCssOverflow::Auto | ComputedCssOverflow::Scroll => {
                    scrolls = true;
                }
                ComputedCssOverflow::Hidden | ComputedCssOverflow::Clip => {
                    return Err(unsupported(
                        node,
                        if axis == Axis::Horizontal {
                            "nearest scroll ancestor overflow-x"
                        } else {
                            "nearest scroll ancestor overflow-y"
                        },
                        overflow_name(overflow),
                    ));
                }
            }
        }
        if scrolls && passes {
            return Err(unsupported(
                node,
                "nearest scroll owner",
                "두 축의 스크롤 조상이 다릅니다",
            ));
        }
        if scrolls {
            nearest_owner = Some(ancestor);
            break;
        }
        cursor = context.parent_by_node.get(&ancestor).copied();
    }
    let nearest_owner = nearest_owner
        .ok_or_else(|| unsupported(node, "nearest scroll owner", "no auto/scroll ancestor"))?;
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
    for &axis in axes {
        let range = if axis == Axis::Horizontal {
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
    }
    Ok(owner)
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
