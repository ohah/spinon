use std::collections::{BTreeMap, BTreeSet};

use spinon_core::{HostDocumentSnapshot, HostNodeHandle, HostNodeKind, HostParent, NodeId};
use spinon_layout::LayoutSourceRevision;
#[cfg(feature = "c13-3-gesture-fixture-test")]
use spinon_render::RuntimeTouchAction;
use spinon_render::{
    CssClip, CssRect, CssSize, RuntimeBorder, RuntimeBorderSide, RuntimeRenderBox,
    RuntimeRenderKey, RuntimeRenderSnapshot, RuntimeScrollRenderMetadata,
};
use spinon_style::{
    ComputedCssPosition, ComputedCssVisibility, ComputedCssZIndex, ComputedStyleProfile,
};
use spinon_style_to_layout::StyleLayoutOutput;

use crate::StyleRenderError;
use crate::adapter::{
    CurrentLayoutInputs, indexed_styles, validate_revisions, validate_runtime_layout_nodes,
    validate_style_node_set, validate_viewport,
};

mod build;
#[cfg(test)]
mod deep_graph_tests;
mod overflow_clip;
mod reserve;
pub(crate) mod scroll;
#[cfg(feature = "c12-5-sticky-fixture-test")]
mod sticky;
#[cfg(test)]
mod tests;

mod opacity;
mod ordering;
mod tree;
mod types;

use build::build_runtime_render_snapshot_with_scroll_state_and_reserve;
use opacity::{paint_commands_for_boxes, runtime_paint};
use ordering::{
    add_context, add_node, flatten_contexts, paint_auto_positioned_subtrees,
    reverse_flow_paint_order,
};
use overflow_clip::{runtime_clips_for_node, validate_computed_overflow_values};
use reserve::{FallibleReserve, SystemReserve};
use scroll::{
    RuntimeScrollGeometryContext, RuntimeScrollOffsetRequest, reconcile_scroll_state,
    scroll_ancestors_for_node,
};
use tree::{
    child_handles, flex_direction_reverses_paint, ordered_children, root_display_is_flex,
    validate_runtime_frame,
};
use types::{PendingNode, StackingContext};

const HTML_NAMESPACE: &str = "http://www.w3.org/1999/xhtml";

pub(super) fn build_runtime_render_snapshot(
    document: &HostDocumentSnapshot,
    root: HostNodeHandle,
    output: &StyleLayoutOutput,
    current: CurrentLayoutInputs,
) -> Result<RuntimeRenderSnapshot, StyleRenderError> {
    build_runtime_render_snapshot_with_reserve(document, root, output, current, &mut SystemReserve)
}

pub(super) fn build_runtime_render_snapshot_with_scroll_state(
    document: &HostDocumentSnapshot,
    root: HostNodeHandle,
    output: &StyleLayoutOutput,
    current: CurrentLayoutInputs,
    previous: Option<&RuntimeRenderSnapshot>,
    requests: &[RuntimeScrollOffsetRequest],
) -> Result<RuntimeRenderSnapshot, StyleRenderError> {
    build_runtime_render_snapshot_with_scroll_state_and_reserve(
        document,
        root,
        output,
        current,
        previous,
        requests,
        &mut SystemReserve,
    )
}

#[cfg(feature = "c13-1-overflow-clip-worker-test")]
#[doc(hidden)]
pub fn build_runtime_render_snapshot_with_overflow_clip_ancestry_allocation_failure(
    document: &HostDocumentSnapshot,
    root: HostNodeHandle,
    output: &StyleLayoutOutput,
    current: CurrentLayoutInputs,
) -> Result<RuntimeRenderSnapshot, StyleRenderError> {
    let mut reserve =
        reserve::FaultInjectingReserve::failing_at_stage_occurrence("overflow clip ancestry", 3);
    build_runtime_render_snapshot_with_reserve(document, root, output, current, &mut reserve)
}

fn build_runtime_render_snapshot_with_reserve<R: FallibleReserve>(
    document: &HostDocumentSnapshot,
    root: HostNodeHandle,
    output: &StyleLayoutOutput,
    current: CurrentLayoutInputs,
    reserve: &mut R,
) -> Result<RuntimeRenderSnapshot, StyleRenderError> {
    build_runtime_render_snapshot_with_scroll_state_and_reserve(
        document,
        root,
        output,
        current,
        None,
        &[],
        reserve,
    )
}

fn uses_overflow_clip_profile(profile: ComputedStyleProfile) -> bool {
    match profile {
        ComputedStyleProfile::RuntimeBlockFlexOverflowClipV1
        | ComputedStyleProfile::C19BoxPaintOpacityV1 => true,
        #[cfg(feature = "c13-3-gesture-fixture-test")]
        ComputedStyleProfile::RuntimeBlockFlexScrollGestureV1 => true,
        _ => false,
    }
}

#[cfg(feature = "c13-3-gesture-fixture-test")]
fn touch_action_chain_for_node<R: FallibleReserve>(
    node: NodeId,
    parent_by_node: &BTreeMap<NodeId, NodeId>,
    styles: &BTreeMap<NodeId, &spinon_style::ComputedElementStyle>,
    scroll_owners: &BTreeMap<NodeId, (f32, f32)>,
    reserve: &mut R,
) -> Result<Vec<RuntimeTouchAction>, StyleRenderError> {
    let mut actions = Vec::new();
    let mut cursor = Some(node);
    let mut visited = 0_usize;
    while let Some(current) = cursor {
        visited = visited
            .checked_add(1)
            .ok_or(StyleRenderError::InvalidRoot)?;
        if visited > parent_by_node.len().saturating_add(1) {
            return Err(StyleRenderError::InvalidRoot);
        }
        reserve.reserve(&mut actions, 1, "touch-action style ancestry")?;
        let style = styles
            .get(&current)
            .copied()
            .ok_or(StyleRenderError::MissingComputedStyle(current))?;
        let action = style
            .input_touch_action
            .ok_or(StyleRenderError::MissingComputedProperty {
                node: current,
                property: "computed touch-action",
            })?;
        actions.push(match action {
            spinon_style::ComputedCssTouchAction::Auto => RuntimeTouchAction::Auto,
            spinon_style::ComputedCssTouchAction::None => RuntimeTouchAction::None,
            spinon_style::ComputedCssTouchAction::PanX => RuntimeTouchAction::PanX,
            spinon_style::ComputedCssTouchAction::PanY => RuntimeTouchAction::PanY,
            spinon_style::ComputedCssTouchAction::Unsupported => RuntimeTouchAction::Unsupported,
        });
        if scroll_owners.contains_key(&current) {
            break;
        }
        cursor = parent_by_node.get(&current).copied();
    }
    Ok(actions)
}

fn is_runtime_stacking_profile(profile: ComputedStyleProfile) -> bool {
    match profile {
        ComputedStyleProfile::RuntimeBlockFlexStackingV1
        | ComputedStyleProfile::RuntimeBlockFlexOverflowClipV1
        | ComputedStyleProfile::C19BoxPaintOpacityV1 => true,
        #[cfg(feature = "c13-3-gesture-fixture-test")]
        ComputedStyleProfile::RuntimeBlockFlexScrollGestureV1 => true,
        _ => false,
    }
}

fn validate_computed_stacking_values(
    styles: &BTreeMap<NodeId, &spinon_style::ComputedElementStyle>,
    profile: ComputedStyleProfile,
) -> Result<(), StyleRenderError> {
    for (node, style) in styles {
        match style.stacking_z_index {
            Some(_) => {}
            None => {
                return Err(StyleRenderError::MissingComputedProperty {
                    node: *node,
                    property: "z-index",
                });
            }
        }
        match style.stacking_visibility {
            Some(ComputedCssVisibility::Visible) => {}
            Some(ComputedCssVisibility::Hidden)
                if profile == ComputedStyleProfile::RuntimeBlockFlexStackingV1 => {}
            Some(ComputedCssVisibility::Hidden) => {
                return Err(StyleRenderError::UnsupportedComputedValue {
                    node: *node,
                    property: "visibility",
                    value: "hidden".to_owned(),
                });
            }
            Some(ComputedCssVisibility::Collapse) => {
                return Err(StyleRenderError::UnsupportedComputedValue {
                    node: *node,
                    property: "visibility",
                    value: "collapse".to_owned(),
                });
            }
            None => {
                return Err(StyleRenderError::MissingComputedProperty {
                    node: *node,
                    property: "visibility",
                });
            }
        }
        let opacity = style
            .stacking_opacity
            .ok_or(StyleRenderError::MissingComputedProperty {
                node: *node,
                property: "opacity",
            })?;
        if profile == ComputedStyleProfile::RuntimeBlockFlexStackingV1 && opacity.value() < 1.0 {
            return Err(StyleRenderError::UnsupportedComputedValue {
                node: *node,
                property: "opacity",
                value: opacity.value().to_string(),
            });
        }
    }
    Ok(())
}

fn validate_hidden_visibility(
    document: &HostDocumentSnapshot,
    node: NodeId,
    handle: HostNodeHandle,
    style: &spinon_style::ComputedElementStyle,
    validation: HiddenVisibilityValidation<'_>,
) -> Result<(), StyleRenderError> {
    let is_html_element = document.node(handle).is_some_and(|document_node| {
        document_node.id() == node
            && matches!(
                document_node.kind(),
                HostNodeKind::Element(element)
                    if element.namespace() == HTML_NAMESPACE
                        && matches!(
                            element.local_name(),
                            "div" | "main" | "section" | "article" | "aside" | "nav" | "header" | "footer"
                        )
            )
    });
    let has_only_elements = document.children(handle).is_some_and(|mut children| {
        children.all(|child| {
            document
                .node(child)
                .is_some_and(|n| matches!(n.kind(), HostNodeKind::Element(_)))
        })
    });
    if validation.profile != ComputedStyleProfile::RuntimeBlockFlexStackingV1
        || !is_html_element
        || !has_only_elements
    {
        return Err(StyleRenderError::UnsupportedComputedValue {
            node,
            property: "visibility",
            value: "RuntimeBlockFlexStackingV1의 숨김은 요소 자식만 가진 HTML div, main, section, article, aside, nav, header, footer에 한정합니다"
                .to_owned(),
        });
    }
    if style.layout_position == ComputedCssPosition::Sticky {
        return Err(StyleRenderError::UnsupportedComputedValue {
            node,
            property: "position",
            value: "sticky".to_owned(),
        });
    }
    let frame = validation
        .frames
        .get(&node)
        .copied()
        .ok_or(StyleRenderError::MissingLayoutFrame(node))?;
    validate_runtime_frame(node, frame)
}

struct HiddenVisibilityValidation<'a> {
    profile: ComputedStyleProfile,
    frames: &'a BTreeMap<NodeId, spinon_layout::LayoutFrame>,
}

fn stacking_context_level(
    position: ComputedCssPosition,
    z_index: Option<ComputedCssZIndex>,
    is_flex_item: bool,
) -> Result<Option<i32>, StyleRenderError> {
    let z_index = z_index.ok_or(StyleRenderError::UnsupportedRuntimeProfile)?;
    let integer = match z_index {
        ComputedCssZIndex::Auto => None,
        ComputedCssZIndex::Integer(value) => Some(value),
    };
    match position {
        ComputedCssPosition::Fixed => Ok(Some(integer.unwrap_or(0))),
        ComputedCssPosition::Relative | ComputedCssPosition::Absolute => Ok(integer),
        ComputedCssPosition::Static if is_flex_item => Ok(integer),
        ComputedCssPosition::Sticky => Ok(Some(integer.unwrap_or(0))),
        ComputedCssPosition::Static => Ok(None),
    }
}
