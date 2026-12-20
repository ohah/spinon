use std::collections::BTreeMap;

use spinon_core::NodeId;
use spinon_style::{ComputedCssOverflow, ComputedElementStyle};
use spinon_style_to_layout::StyleLayoutOutput;

use super::super::super::overflow_clip::clip_axis_bounds;
use super::{StyleRenderError, overflow_pair};

pub(super) fn clip_descendant_frame(
    frame: spinon_layout::LayoutFrame,
    lineage: &[NodeId],
    styles: &BTreeMap<NodeId, &ComputedElementStyle>,
    output: &StyleLayoutOutput,
    skipped_clip: Option<NodeId>,
) -> Result<(f32, f32, f32, f32), StyleRenderError> {
    let mut left = frame.x;
    let mut top = frame.y;
    let mut right = frame.x + frame.width;
    let mut bottom = frame.y + frame.height;
    for clip_node in lineage.iter().copied().skip(1) {
        if skipped_clip == Some(clip_node) {
            continue;
        }
        let style = styles
            .get(&clip_node)
            .copied()
            .ok_or(StyleRenderError::MissingComputedStyle(clip_node))?;
        let (overflow_x, overflow_y) = overflow_pair(clip_node, style)?;
        if overflow_x != ComputedCssOverflow::Visible {
            let (min, max) = ancestor_clip_bounds(clip_node, true, overflow_x, style, output)?;
            left = left.max(min);
            right = right.min(max);
        }
        if overflow_y != ComputedCssOverflow::Visible {
            let (min, max) = ancestor_clip_bounds(clip_node, false, overflow_y, style, output)?;
            top = top.max(min);
            bottom = bottom.min(max);
        }
    }
    Ok((left, top, right, bottom))
}

fn ancestor_clip_bounds(
    node: NodeId,
    horizontal: bool,
    overflow: ComputedCssOverflow,
    style: &ComputedElementStyle,
    output: &StyleLayoutOutput,
) -> Result<(f32, f32), StyleRenderError> {
    let frame = output
        .layout
        .frames
        .get(&node)
        .copied()
        .ok_or(StyleRenderError::MissingLayoutFrame(node))?;
    let edges = output.layout.used_box_edges.get(&node).copied().ok_or(
        StyleRenderError::MissingComputedProperty {
            node,
            property: "used padding and border edges",
        },
    )?;
    let margin = style
        .overflow_clip_margin
        .ok_or(StyleRenderError::MissingComputedProperty {
            node,
            property: "overflow-clip-margin",
        })?;
    if horizontal {
        Ok(clip_axis_bounds(
            overflow,
            margin,
            frame.x,
            frame.x + frame.width,
            frame.x + edges.border.left,
            frame.x + frame.width - edges.border.right,
            frame.x + edges.border.left + edges.padding.left,
            frame.x + frame.width - edges.border.right - edges.padding.right,
        ))
    } else {
        Ok(clip_axis_bounds(
            overflow,
            margin,
            frame.y,
            frame.y + frame.height,
            frame.y + edges.border.top,
            frame.y + frame.height - edges.border.bottom,
            frame.y + edges.border.top + edges.padding.top,
            frame.y + frame.height - edges.border.bottom - edges.padding.bottom,
        ))
    }
}
