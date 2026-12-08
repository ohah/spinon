use std::collections::BTreeMap;

use spinon_core::NodeId;

use crate::{LayoutDimension, LayoutDisplay, LayoutInput, LayoutOverflow, LayoutPosition};

pub(super) fn supported_item(
    input: &LayoutInput,
    index: &BTreeMap<NodeId, usize>,
    item: &crate::LayoutNode,
    grid_container: NodeId,
    intrinsic_track_sizing: bool,
    intrinsic_fit_content_calc: bool,
    intrinsic_minmax_calc_minimum: bool,
) -> bool {
    let auto_or_fixed = |dimension| match dimension {
        LayoutDimension::Auto => true,
        LayoutDimension::Fixed(value) => value.is_finite() && value >= 0.0,
        _ => false,
    };
    let has_text_content = input
        .text_paragraphs
        .get(&item.id)
        .is_some_and(crate::TextParagraphInput::has_content);
    let root_html_default_grid_text_item = intrinsic_track_sizing
        && matches!(
            input.text_paragraphs.get(&item.id),
            Some(crate::TextParagraphInput::AnonymousGridText {
                grid_container: owner,
                root_html_default: true,
                ..
            }) if *owner == grid_container
        );
    let min_constraint_is_supported = |dimension| {
        dimension == LayoutDimension::Auto
            || (intrinsic_track_sizing && dimension == LayoutDimension::Fixed(0.0))
    };
    item.style.display == LayoutDisplay::Block
        && (item.children.is_empty()
            || ((intrinsic_fit_content_calc || intrinsic_minmax_calc_minimum)
                && supported_fixed_content_child(input, index, item)))
        && !input.grid_containers.contains_key(&item.id)
        && (!has_text_content || intrinsic_track_sizing || root_html_default_grid_text_item)
        && auto_or_fixed(item.style.width)
        && auto_or_fixed(item.style.height)
        && min_constraint_is_supported(item.style.min_width)
        && item.style.max_width == LayoutDimension::Auto
        && min_constraint_is_supported(item.style.min_height)
        && item.style.max_height == LayoutDimension::Auto
        && item.style.aspect_ratio.is_none()
        && item.style.order == 0
        && item.style.align_self == crate::LayoutAlignSelf::Auto
        && item.style.justify_self == crate::LayoutAlignSelf::Auto
        && item.style.margin == crate::LayoutEdges::default()
        && item.style.padding == crate::LayoutEdges::default()
        && item.style.border == crate::LayoutBorder::default()
        && item.style.overflow_x == LayoutOverflow::Visible
        && item.style.overflow_y == LayoutOverflow::Visible
}

pub(super) fn supported_fixed_content_child(
    input: &LayoutInput,
    index: &BTreeMap<NodeId, usize>,
    item: &crate::LayoutNode,
) -> bool {
    let [child_id] = item.children.as_slice() else {
        return false;
    };
    let Some(child_index) = index.get(child_id) else {
        return false;
    };
    let child = &input.nodes[*child_index];
    let fixed_nonnegative = |dimension| matches!(dimension, LayoutDimension::Fixed(value) if value.is_finite() && value >= 0.0);
    child.style.display == LayoutDisplay::Block
        && child.children.is_empty()
        && !input.grid_containers.contains_key(child_id)
        && !input
            .text_paragraphs
            .get(child_id)
            .is_some_and(crate::TextParagraphInput::has_content)
        && fixed_nonnegative(child.style.width)
        && fixed_nonnegative(child.style.height)
        && child.style.min_width == LayoutDimension::Auto
        && child.style.max_width == LayoutDimension::Auto
        && child.style.min_height == LayoutDimension::Auto
        && child.style.max_height == LayoutDimension::Auto
        && child.style.aspect_ratio.is_none()
        && child.style.order == 0
        && child.style.align_self == crate::LayoutAlignSelf::Auto
        && child.style.justify_self == crate::LayoutAlignSelf::Auto
        && child.style.margin == crate::LayoutEdges::default()
        && child.style.padding == crate::LayoutEdges::default()
        && child.style.border == crate::LayoutBorder::default()
        && child.style.overflow_x == LayoutOverflow::Visible
        && child.style.overflow_y == LayoutOverflow::Visible
        && input
            .positioning
            .get(child_id)
            .is_none_or(|position| position.position == LayoutPosition::Static)
}
