use std::collections::BTreeMap;

use spinon_core::NodeId;
use spinon_layout::PositionedContainingBlockOwner;
use spinon_render::{CssAxisClip, CssClip, RuntimeScrollClipLayer};
use spinon_style::{
    ComputedCssOverflow, ComputedCssOverflowClipMargin, ComputedCssOverflowVisualBox,
    ComputedCssPosition,
};
use spinon_style_to_layout::StyleLayoutOutput;

use super::reserve::FallibleReserve;
use crate::StyleRenderError;

pub(super) fn validate_computed_overflow_values(
    styles: &BTreeMap<NodeId, &spinon_style::ComputedElementStyle>,
) -> Result<(), StyleRenderError> {
    for (node, style) in styles {
        if style.layout_overflow_x.is_none() {
            return Err(StyleRenderError::MissingComputedProperty {
                node: *node,
                property: "overflow-x",
            });
        }
        if style.layout_overflow_y.is_none() {
            return Err(StyleRenderError::MissingComputedProperty {
                node: *node,
                property: "overflow-y",
            });
        }
        let margin =
            style
                .overflow_clip_margin
                .ok_or(StyleRenderError::MissingComputedProperty {
                    node: *node,
                    property: "overflow-clip-margin",
                })?;
        if !margin.offset_css_px.is_finite() || margin.offset_css_px < 0.0 {
            return Err(StyleRenderError::UnsupportedComputedValue {
                node: *node,
                property: "overflow-clip-margin",
                value: margin.offset_css_px.to_string(),
            });
        }
    }
    Ok(())
}

pub(super) fn runtime_clips_for_node<R: FallibleReserve>(
    node: NodeId,
    #[cfg(feature = "c12-5-sticky-fixture-test")] sticky_subtree: &super::sticky::StickySubtree,
    parent_by_node: &BTreeMap<NodeId, NodeId>,
    styles: &BTreeMap<NodeId, &spinon_style::ComputedElementStyle>,
    output: &StyleLayoutOutput,
    scroll_offsets: &BTreeMap<NodeId, (f32, f32)>,
    reserve: &mut R,
) -> Result<(CssClip, CssClip, Vec<RuntimeScrollClipLayer>), StyleRenderError> {
    let mut lineage = Vec::new();
    let mut cursor = Some(node);
    while let Some(current) = cursor {
        reserve.reserve(&mut lineage, 1, "overflow clip ancestry")?;
        lineage.push(current);
        cursor = parent_by_node.get(&current).copied();
    }

    let mut paint_clip = CssClip::unconstrained();
    let mut hit_test_clip = CssClip::unconstrained();
    let mut clip_layers = Vec::new();
    for (clip_index, clip_node) in lineage.iter().copied().enumerate().skip(1) {
        let mut excluded_by_positioned_descendant = false;
        let mut has_contained_absolute_descendant = false;
        let mut has_positioned_descendant = false;
        for descendant in lineage[..clip_index].iter().copied() {
            let style = styles
                .get(&descendant)
                .copied()
                .ok_or(StyleRenderError::MissingComputedStyle(descendant))?;
            has_positioned_descendant |= style.layout_position != ComputedCssPosition::Static;
            match style.layout_position {
                ComputedCssPosition::Absolute => {
                    let owner = output.layout.positioned_owners.get(&descendant);
                    let owner_inside_clip = match owner {
                        Some(PositionedContainingBlockOwner::Node(owner)) => {
                            lineage[..=clip_index].contains(owner)
                        }
                        Some(
                            PositionedContainingBlockOwner::Viewport
                            | PositionedContainingBlockOwner::NoBox,
                        )
                        | None => false,
                    };
                    if !owner_inside_clip {
                        excluded_by_positioned_descendant = true;
                        break;
                    }
                    has_contained_absolute_descendant = true;
                }
                ComputedCssPosition::Fixed => {
                    // C12 fixed containing blocks are viewport-only, so no element clip owns it.
                    excluded_by_positioned_descendant = true;
                    break;
                }
                _ => {}
            }
        }
        if excluded_by_positioned_descendant {
            continue;
        }
        let clip_style = styles
            .get(&clip_node)
            .copied()
            .ok_or(StyleRenderError::MissingComputedStyle(clip_node))?;
        let (ancestor_scroll_x, ancestor_scroll_y) = lineage[clip_index + 1..]
            .iter()
            .filter_map(|ancestor| scroll_offsets.get(ancestor).copied())
            .fold((0.0_f32, 0.0_f32), |(x, y), (scroll_x, scroll_y)| {
                (x + scroll_x, y + scroll_y)
            });
        if !ancestor_scroll_x.is_finite() || !ancestor_scroll_y.is_finite() {
            return Err(StyleRenderError::InvalidFrame(clip_node));
        }
        let overflow_x =
            clip_style
                .layout_overflow_x
                .ok_or(StyleRenderError::MissingComputedProperty {
                    node: clip_node,
                    property: "overflow-x",
                })?;
        let overflow_y =
            clip_style
                .layout_overflow_y
                .ok_or(StyleRenderError::MissingComputedProperty {
                    node: clip_node,
                    property: "overflow-y",
                })?;
        if overflow_x == ComputedCssOverflow::Visible && overflow_y == ComputedCssOverflow::Visible
        {
            continue;
        }
        // 고정 블록 내부의 스크롤 테두리는 일반 자손도 입력 대상으로 삼지 않습니다.
        #[cfg(feature = "c12-5-sticky-fixture-test")]
        let clip_hits_to_padding = has_positioned_descendant
            || (sticky_subtree.root(clip_node).is_some()
                && scroll_offsets.contains_key(&clip_node));
        #[cfg(not(feature = "c12-5-sticky-fixture-test"))]
        let clip_hits_to_padding = has_positioned_descendant;
        let frame = output
            .layout
            .frames
            .get(&clip_node)
            .copied()
            .ok_or(StyleRenderError::MissingLayoutFrame(clip_node))?;
        let edges = output
            .layout
            .used_box_edges
            .get(&clip_node)
            .copied()
            .ok_or(StyleRenderError::MissingComputedProperty {
                node: clip_node,
                property: "used padding and border edges",
            })?;
        let margin =
            clip_style
                .overflow_clip_margin
                .ok_or(StyleRenderError::MissingComputedProperty {
                    node: clip_node,
                    property: "overflow-clip-margin",
                })?;
        let border_box = [
            frame.x,
            frame.y,
            frame.x + frame.width,
            frame.y + frame.height,
        ];
        let padding_box = [
            frame.x + edges.border.left,
            frame.y + edges.border.top,
            frame.x + frame.width - edges.border.right,
            frame.y + frame.height - edges.border.bottom,
        ];
        let content_box = [
            padding_box[0] + edges.padding.left,
            padding_box[1] + edges.padding.top,
            padding_box[2] - edges.padding.right,
            padding_box[3] - edges.padding.bottom,
        ];
        for value in border_box.into_iter().chain(padding_box).chain(content_box) {
            if !value.is_finite() {
                return Err(StyleRenderError::InvalidFrame(clip_node));
            }
        }
        let mut layer_paint_clip = CssClip::unconstrained();
        let mut layer_hit_test_clip = CssClip::unconstrained();
        if overflow_x != ComputedCssOverflow::Visible {
            let (paint_min, paint_max) = clip_axis_bounds(
                overflow_x,
                margin,
                frame.x,
                frame.x + frame.width,
                padding_box[0],
                padding_box[2],
                content_box[0],
                content_box[2],
            );
            let (hit_min, hit_max) = hit_test_clip_axis_bounds(
                overflow_x,
                clip_style.layout_position,
                has_contained_absolute_descendant,
                clip_hits_to_padding,
                border_box[0],
                border_box[2],
                paint_min,
                paint_max,
            );
            paint_clip = paint_clip.with_x(CssAxisClip::new(
                paint_min - ancestor_scroll_x,
                paint_max - ancestor_scroll_x,
            )?);
            hit_test_clip = hit_test_clip.with_x(CssAxisClip::new(
                hit_min - ancestor_scroll_x,
                hit_max - ancestor_scroll_x,
            )?);
            layer_paint_clip = layer_paint_clip.with_x(CssAxisClip::new(paint_min, paint_max)?);
            layer_hit_test_clip = layer_hit_test_clip.with_x(CssAxisClip::new(hit_min, hit_max)?);
        }
        if overflow_y != ComputedCssOverflow::Visible {
            let (paint_min, paint_max) = clip_axis_bounds(
                overflow_y,
                margin,
                frame.y,
                frame.y + frame.height,
                padding_box[1],
                padding_box[3],
                content_box[1],
                content_box[3],
            );
            let (hit_min, hit_max) = hit_test_clip_axis_bounds(
                overflow_y,
                clip_style.layout_position,
                has_contained_absolute_descendant,
                clip_hits_to_padding,
                border_box[1],
                border_box[3],
                paint_min,
                paint_max,
            );
            paint_clip = paint_clip.with_y(CssAxisClip::new(
                paint_min - ancestor_scroll_y,
                paint_max - ancestor_scroll_y,
            )?);
            hit_test_clip = hit_test_clip.with_y(CssAxisClip::new(
                hit_min - ancestor_scroll_y,
                hit_max - ancestor_scroll_y,
            )?);
            layer_paint_clip = layer_paint_clip.with_y(CssAxisClip::new(paint_min, paint_max)?);
            layer_hit_test_clip = layer_hit_test_clip.with_y(CssAxisClip::new(hit_min, hit_max)?);
        }
        let mut scroll_ancestors = Vec::new();
        reserve.reserve(
            &mut scroll_ancestors,
            lineage.len().saturating_sub(clip_index + 1),
            "scroll clip ancestry",
        )?;
        scroll_ancestors.extend(
            lineage[clip_index + 1..]
                .iter()
                .copied()
                .filter(|ancestor| scroll_offsets.contains_key(ancestor)),
        );
        reserve.reserve(&mut clip_layers, 1, "scroll clip layers")?;
        let layer =
            RuntimeScrollClipLayer::new(layer_paint_clip, layer_hit_test_clip, scroll_ancestors);
        #[cfg(feature = "c12-5-sticky-fixture-test")]
        let layer = if let Some(root) = sticky_subtree.root(clip_node) {
            let layer = layer.with_sticky_motion(root);
            if scroll_offsets.contains_key(&clip_node) {
                layer.with_sticky_scrollport(clip_node)
            } else {
                layer
            }
        } else {
            layer
        };
        clip_layers.push(layer);
    }
    Ok((paint_clip, hit_test_clip, clip_layers))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn clip_axis_bounds(
    overflow: ComputedCssOverflow,
    margin: ComputedCssOverflowClipMargin,
    border_min: f32,
    border_max: f32,
    padding_min: f32,
    padding_max: f32,
    content_min: f32,
    content_max: f32,
) -> (f32, f32) {
    if overflow != ComputedCssOverflow::Clip {
        return (padding_min, padding_max);
    }
    let (mut min, mut max) = match margin.visual_box {
        ComputedCssOverflowVisualBox::BorderBox => (border_min, border_max),
        ComputedCssOverflowVisualBox::PaddingBox => (padding_min, padding_max),
        ComputedCssOverflowVisualBox::ContentBox => (content_min, content_max),
    };
    min -= margin.offset_css_px;
    max += margin.offset_css_px;
    (min, max)
}

#[allow(clippy::too_many_arguments)]
fn hit_test_clip_axis_bounds(
    overflow: ComputedCssOverflow,
    position: ComputedCssPosition,
    has_contained_absolute_descendant: bool,
    clip_hits_to_padding: bool,
    border_min: f32,
    border_max: f32,
    paint_min: f32,
    paint_max: f32,
) -> (f32, f32) {
    if overflow == ComputedCssOverflow::Clip {
        if position == ComputedCssPosition::Static || has_contained_absolute_descendant {
            // Chrome uses the visual clip edge for static descendants and for
            // contained absolute descendants. The clip element's own border
            // remains independently hit-testable in the runtime hit order.
            (paint_min, paint_max)
        } else {
            // A positioned clip with only in-flow descendants also admits the
            // border strip, extending it when overflow-clip-margin reaches out.
            (border_min.min(paint_min), border_max.max(paint_max))
        }
    } else if clip_hits_to_padding {
        // 테두리에서는 스크롤 상자 자체가 입력을 받습니다.
        (paint_min, paint_max)
    } else {
        (border_min, border_max)
    }
}
