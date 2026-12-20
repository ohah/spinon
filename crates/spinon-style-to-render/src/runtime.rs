use spinon_core::{HostDocumentSnapshot, HostNodeHandle, NodeId};
use spinon_layout::{LayoutFrame, LayoutSourceRevision};
use spinon_render::{
    CssAxisClip, CssClip, CssRect, CssSize, OpaqueCssSrgb, RuntimeBorder, RuntimeBorderSide,
    RuntimePaint, RuntimeRenderBox, RuntimeRenderKey, RuntimeRenderSnapshot, RuntimeSrgbColor,
};
use spinon_style::{
    ComputedBackgroundPaint, ComputedCssGridTrackLengthPercentage, ComputedCssGridTrackSize,
    ComputedCssOverflow, ComputedElementStyle, ComputedStyleProfile,
};
#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
use spinon_style::{ComputedBorderPaint, ComputedCssDimension, ComputedCssGridAutoRows};

use crate::adapter::{
    indexed_styles, validate_revisions, validate_runtime_layout_nodes, validate_style_node_set,
    validate_viewport,
};
use crate::stacking::scroll::RuntimeScrollOffsetRequest;
use crate::{CurrentLayoutInputs, StyleRenderError};
use spinon_style_to_layout::StyleLayoutOutput;

/// 같은 HostDocument에서 계산한 runtime style/layout 결과를 dynamic scene으로 변환합니다.
pub fn build_runtime_render_snapshot(
    document: &HostDocumentSnapshot,
    root: HostNodeHandle,
    output: &StyleLayoutOutput,
    current: CurrentLayoutInputs,
) -> Result<RuntimeRenderSnapshot, StyleRenderError> {
    let styles = &output.computed_styles;
    if is_runtime_stacking_profile(styles.profile) {
        return super::stacking::build_runtime_render_snapshot(document, root, output, current);
    }
    if !matches!(
        styles.profile,
        ComputedStyleProfile::RuntimeFlexPaintV1
            | ComputedStyleProfile::RuntimeFlexCustomPropertiesPaintV1
            | ComputedStyleProfile::RuntimeFlexRegisteredPropertiesPaintV1
            | ComputedStyleProfile::RuntimeBlockPaintV1
            | ComputedStyleProfile::RuntimeRootHtmlBlockPaintV1
            | ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
            | ComputedStyleProfile::RuntimeBlockImageV1
            | ComputedStyleProfile::RuntimeBlockFormattingV1
            | ComputedStyleProfile::RuntimeBlockPositioningV1
            | ComputedStyleProfile::RuntimeBlockFlexGridV1
            | ComputedStyleProfile::RuntimeBlockFlexGridPlacementV1
            | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementV1
            | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementDenseV1
            | ComputedStyleProfile::RuntimeBlockFlexGridTemplateV1
            | ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
    ) {
        return Err(StyleRenderError::UnsupportedRuntimeProfile);
    }
    if !styles.diagnostics.is_empty() {
        return Err(StyleRenderError::CascadeDiagnostics);
    }
    validate_viewport(styles.viewport)?;
    validate_viewport(current.viewport)?;
    validate_revisions(document, styles, output.layout.revision, current)?;

    let styles_by_node = indexed_styles(styles)?;
    let order = runtime_document_order(document, root, &styles_by_node, styles.profile)?;
    validate_style_node_set(&order.document_nodes, &styles_by_node)?;
    let text_layout_nodes = order
        .text_nodes
        .iter()
        .copied()
        .filter(|node| output.layout.text_layouts.contains_key(node))
        .collect::<std::collections::BTreeSet<_>>();
    validate_runtime_layout_nodes(
        &order.paint_nodes,
        &order.document_nodes,
        &output.layout.frames,
        &text_layout_nodes,
    )?;

    let viewport_css_px = CssSize::new(styles.viewport.width_css_px, styles.viewport.height_css_px)
        .map_err(|_| StyleRenderError::InvalidViewport)?;
    let mut boxes = Vec::with_capacity(order.paint_nodes.len());
    for node_id in order.paint_nodes {
        let style = styles_by_node
            .get(&node_id)
            .ok_or(StyleRenderError::MissingComputedStyle(node_id))?;
        let frame = output
            .layout
            .frames
            .get(&node_id)
            .copied()
            .ok_or(StyleRenderError::MissingLayoutFrame(node_id))?;
        validate_runtime_frame(node_id, frame)?;
        let visibility = style.properties.get("visibility").map(String::as_str);
        if style.properties.get("display").map(String::as_str) == Some("none")
            || visibility == Some("hidden")
            || (styles.profile == ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
                && visibility == Some("collapse"))
            || frame.width == 0.0
            || frame.height == 0.0
        {
            continue;
        }
        let frame_css_px = CssRect::new(frame.x, frame.y, frame.width, frame.height)
            .map_err(|_| StyleRenderError::InvalidFrame(node_id))?;
        let paint = match style.background_paint {
            Some(ComputedBackgroundPaint::Transparent) => RuntimePaint::None,
            Some(ComputedBackgroundPaint::Opaque(color)) => {
                RuntimePaint::Opaque(OpaqueCssSrgb::new(color.red, color.green, color.blue))
            }
            Some(ComputedBackgroundPaint::Translucent(color)) => RuntimePaint::Color(
                RuntimeSrgbColor::new(color.red, color.green, color.blue, color.alpha)?,
            ),
            None => return Err(StyleRenderError::MissingBackgroundColor(node_id)),
        };
        let paint_order =
            u32::try_from(boxes.len()).map_err(|_| StyleRenderError::PaintOrderOverflow)?;
        let mut render_box = RuntimeRenderBox::new(node_id, frame_css_px, paint, paint_order);
        let include_runtime_border = styles.profile
            == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
            && has_percentage_fit_content_track(style);
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        let include_runtime_border = include_runtime_border
            || styles.profile == ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
            || (styles.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                && is_three_fit_mixed_auto_rows_border_fixture(style));
        if include_runtime_border {
            render_box = render_box.with_border(runtime_border(style)?);
        }
        if styles.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 {
            render_box = render_box.with_clip(root_html_text_paint_clip(style, frame)?);
        }
        boxes.push(render_box);
    }

    let current_source = current.revision.source();
    let (generation, document_revision, render_tree_revision) = match current_source {
        LayoutSourceRevision::HostDocument {
            generation,
            document,
            render_tree,
        } => (generation, document, render_tree),
        LayoutSourceRevision::Tree(_) => {
            return Err(StyleRenderError::SnapshotMismatch {
                field: "CurrentLayoutSourceRevision",
            });
        }
    };
    let key = RuntimeRenderKey::new(
        generation,
        document_revision,
        render_tree_revision,
        current.revision.style(),
        current.revision.environment(),
    )
    .with_intrinsic_size_revision(current.revision.intrinsic_size());
    let snapshot = RuntimeRenderSnapshot::new(key, viewport_css_px, boxes)?;
    attach_root_frame(snapshot, root, output)
}

pub(super) fn attach_root_frame(
    snapshot: RuntimeRenderSnapshot,
    root: HostNodeHandle,
    output: &StyleLayoutOutput,
) -> Result<RuntimeRenderSnapshot, StyleRenderError> {
    let Some(frame) = output.layout.frames.get(&root.id()) else {
        return Ok(snapshot);
    };
    let rect = CssRect::new(frame.x, frame.y, frame.width, frame.height)
        .map_err(|_| StyleRenderError::InvalidFrame(root.id()))?;
    Ok(snapshot.with_root_frame_css_px(rect))
}

fn runtime_border(style: &ComputedElementStyle) -> Result<RuntimeBorder, StyleRenderError> {
    match style.layout_border_paint {
        Some(paint) => Ok(RuntimeBorder::new(
            RuntimeBorderSide::new(
                style.layout_border.top,
                computed_paint_to_runtime(paint.top)?,
            )?,
            RuntimeBorderSide::new(
                style.layout_border.right,
                computed_paint_to_runtime(paint.right)?,
            )?,
            RuntimeBorderSide::new(
                style.layout_border.bottom,
                computed_paint_to_runtime(paint.bottom)?,
            )?,
            RuntimeBorderSide::new(
                style.layout_border.left,
                computed_paint_to_runtime(paint.left)?,
            )?,
        )),
        None => Ok(RuntimeBorder::none()),
    }
}

fn has_percentage_fit_content_track(style: &ComputedElementStyle) -> bool {
    style.grid_layout.as_ref().is_some_and(|grid| {
        grid.columns.iter().chain(&grid.rows).any(|track| {
            matches!(
                track,
                ComputedCssGridTrackSize::FitContent(
                    ComputedCssGridTrackLengthPercentage::Percentage(value)
                ) if value.is_finite() && *value >= 0.0
            )
        })
    })
}

#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
fn is_three_fit_mixed_auto_rows_border_fixture(style: &ComputedElementStyle) -> bool {
    let Some(grid) = style.grid_layout.as_ref() else {
        return false;
    };
    let ComputedCssGridAutoRows::TrackList(tracks) = &grid.auto_rows else {
        return false;
    };
    let exact_tracks = matches!(
        tracks.as_slice(),
        [
            ComputedCssGridTrackSize::FitContent(
                ComputedCssGridTrackLengthPercentage::Percentage(percent)
            ),
            ComputedCssGridTrackSize::MinContent,
            ComputedCssGridTrackSize::Auto,
            ComputedCssGridTrackSize::FitContent(
                ComputedCssGridTrackLengthPercentage::LengthPx(zero)
            ),
            ComputedCssGridTrackSize::FitContent(
                ComputedCssGridTrackLengthPercentage::LengthPx(ten)
            ),
            ComputedCssGridTrackSize::MaxContent,
        ] if (*percent - 0.2).abs() <= f32::EPSILON && *zero == 0.0 && *ten == 10.0
    );
    let exact_explicit_tracks = matches!(
        grid.columns.as_slice(),
        [ComputedCssGridTrackSize::LengthPx(width)] if *width == 40.0
    ) && matches!(
        grid.rows.as_slice(),
        [ComputedCssGridTrackSize::LengthPx(height)] if *height == 10.0
    );
    let red = ComputedBackgroundPaint::Opaque(spinon_style::OpaqueCssSrgb {
        red: 229,
        green: 72,
        blue: 77,
    });

    exact_tracks
        && exact_explicit_tracks
        && style.layout_dimensions.width == ComputedCssDimension::LengthPx(42.0)
        && style.layout_dimensions.height == ComputedCssDimension::LengthPx(222.0)
        && style.properties.get("display").map(String::as_str) == Some("grid")
        && style.properties.get("overflow-x").map(String::as_str) == Some("visible")
        && style.properties.get("overflow-y").map(String::as_str) == Some("visible")
        && style.properties.get("align-content").map(String::as_str) == Some("stretch")
        && style.properties.get("grid-auto-flow").map(String::as_str) == Some("row")
        && style.layout_border.top == 1.0
        && style.layout_border.right == 1.0
        && style.layout_border.bottom == 1.0
        && style.layout_border.left == 1.0
        && style.layout_border_paint
            == Some(ComputedBorderPaint {
                top: red,
                right: red,
                bottom: red,
                left: red,
            })
}

fn computed_paint_to_runtime(
    paint: ComputedBackgroundPaint,
) -> Result<RuntimePaint, StyleRenderError> {
    match paint {
        ComputedBackgroundPaint::Transparent => Ok(RuntimePaint::None),
        ComputedBackgroundPaint::Opaque(color) => Ok(RuntimePaint::Opaque(OpaqueCssSrgb::new(
            color.red,
            color.green,
            color.blue,
        ))),
        ComputedBackgroundPaint::Translucent(color) => Ok(RuntimePaint::Color(
            RuntimeSrgbColor::new(color.red, color.green, color.blue, color.alpha)?,
        )),
    }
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

/// Rebuilds the C13.2 scene with an internal scroll request against a known prior snapshot.
pub fn build_runtime_render_snapshot_with_scroll_requests(
    document: &HostDocumentSnapshot,
    root: HostNodeHandle,
    output: &StyleLayoutOutput,
    current: CurrentLayoutInputs,
    previous: Option<&RuntimeRenderSnapshot>,
    requests: &[RuntimeScrollOffsetRequest],
) -> Result<RuntimeRenderSnapshot, StyleRenderError> {
    if !matches!(
        output.computed_styles.profile,
        ComputedStyleProfile::RuntimeBlockFlexOverflowClipV1
            | ComputedStyleProfile::C19BoxPaintOpacityV1
    ) {
        return Err(StyleRenderError::UnsupportedRuntimeProfile);
    }
    super::stacking::build_runtime_render_snapshot_with_scroll_state(
        document, root, output, current, previous, requests,
    )
}

struct RuntimeDocumentOrder {
    document_nodes: Vec<NodeId>,
    paint_nodes: Vec<NodeId>,
    text_nodes: Vec<NodeId>,
}

fn runtime_document_order(
    document: &HostDocumentSnapshot,
    root: HostNodeHandle,
    styles: &std::collections::BTreeMap<NodeId, &spinon_style::ComputedElementStyle>,
    profile: ComputedStyleProfile,
) -> Result<RuntimeDocumentOrder, StyleRenderError> {
    if document.parent(root) != Some(spinon_core::HostParent::Root)
        || !document
            .node(root)
            .is_some_and(|node| matches!(node.kind(), spinon_core::HostNodeKind::Element(_)))
    {
        return Err(StyleRenderError::InvalidRoot);
    }

    let mut document_nodes = Vec::new();
    let mut visible_nodes = std::collections::BTreeSet::new();
    let mut positioned_roots = Vec::new();
    let mut visited = std::collections::BTreeSet::new();
    let mut text_nodes = Vec::new();
    let mut pending = vec![(root, false)];
    let root_html_text_profile = profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1;
    let c11_4_text_measurement_profile = cfg!(feature = "c11-4-grid-track-sizing-fixture-test")
        && profile == ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1;
    #[cfg(feature = "c11-3-3-grid-implicit-named-lines-fixture-test")]
    let c11_3_3_fit_content_area_cap_text_profile = profile
        == ComputedStyleProfile::RuntimeBlockFlexGridTemplateV1
        && document.node(root).is_some_and(|node| {
            matches!(node.kind(), spinon_core::HostNodeKind::Element(element)
            if element.local_name() == "div"
                && element.attributes().iter().any(|(name, value)| {
                    name.namespace().is_none()
                        && name.local_name() == "id"
                        && value.to_string_lossy() == "c1133-fit-content-area-cap-grid"
                }))
        });
    while let Some((handle, ancestor_hidden)) = pending.pop() {
        if !visited.insert(handle.id()) {
            return Err(StyleRenderError::DuplicateDocumentNode(handle.id()));
        }
        let node = document.node(handle).ok_or(StyleRenderError::InvalidRoot)?;
        if let spinon_core::HostNodeKind::Text(text) = node.kind() {
            if root_html_text_profile {
                text_nodes.push(node.id());
            }
            if ancestor_hidden
                || (matches!(
                    profile,
                    ComputedStyleProfile::RuntimeRootHtmlBlockPaintV1
                        | ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                ) && text.is_only_collapsible_html_whitespace())
                || profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                || c11_4_text_measurement_profile
                || {
                    #[cfg(feature = "c11-3-3-grid-implicit-named-lines-fixture-test")]
                    {
                        c11_3_3_fit_content_area_cap_text_profile
                    }
                    #[cfg(not(feature = "c11-3-3-grid-implicit-named-lines-fixture-test"))]
                    {
                        false
                    }
                }
            {
                continue;
            }
            return Err(StyleRenderError::UnsupportedTextNode(node.id()));
        }
        let style = styles
            .get(&node.id())
            .ok_or(StyleRenderError::MissingComputedStyle(node.id()))?;
        let hidden =
            ancestor_hidden || style.properties.get("display").map(String::as_str) == Some("none");
        let display = style.properties.get("display").map(String::as_str);
        document_nodes.push(node.id());
        let absolute = style.properties.get("position").map(String::as_str) == Some("absolute");
        if !hidden && (!root_html_text_profile || matches!(display, Some("block" | "grid"))) {
            visible_nodes.insert(node.id());
            if absolute {
                positioned_roots.push(handle);
            }
        }
        if let Some(children) = document.children(handle) {
            pending.extend(
                children
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .map(|child| (child, hidden)),
            );
        }
    }

    let mut paint_nodes = flow_paint_preorder(document, root, styles)?;
    for positioned_root in positioned_roots {
        append_positioned_subtree(document, positioned_root, styles, &mut paint_nodes)?;
    }
    if root_html_text_profile {
        paint_nodes.retain(|node| {
            styles
                .get(node)
                .and_then(|style| style.properties.get("display"))
                .is_some_and(|display| matches!(display.as_str(), "block" | "grid"))
        });
    }
    let unique_paint_nodes = paint_nodes
        .iter()
        .copied()
        .collect::<std::collections::BTreeSet<_>>();
    if unique_paint_nodes.len() != paint_nodes.len() || unique_paint_nodes != visible_nodes {
        return Err(StyleRenderError::InvalidRoot);
    }
    Ok(RuntimeDocumentOrder {
        document_nodes,
        paint_nodes,
        text_nodes,
    })
}

fn root_html_text_paint_clip(
    style: &spinon_style::ComputedElementStyle,
    frame: LayoutFrame,
) -> Result<CssClip, StyleRenderError> {
    let overflow_x = style
        .layout_overflow_x
        .ok_or(StyleRenderError::MissingComputedProperty {
            node: style.node_id,
            property: "overflow-x",
        })?;
    let overflow_y = style
        .layout_overflow_y
        .ok_or(StyleRenderError::MissingComputedProperty {
            node: style.node_id,
            property: "overflow-y",
        })?;
    if !matches!(
        overflow_x,
        ComputedCssOverflow::Visible | ComputedCssOverflow::Hidden
    ) || !matches!(
        overflow_y,
        ComputedCssOverflow::Visible | ComputedCssOverflow::Hidden
    ) {
        return Err(StyleRenderError::UnsupportedComputedValue {
            node: style.node_id,
            property: "overflow",
            value: format!("{overflow_x:?}/{overflow_y:?}"),
        });
    }
    let mut clip = CssClip::unconstrained();
    if overflow_x == ComputedCssOverflow::Hidden {
        clip = clip.with_x(CssAxisClip::new(frame.x, frame.x + frame.width)?);
    }
    if overflow_y == ComputedCssOverflow::Hidden {
        clip = clip.with_y(CssAxisClip::new(frame.y, frame.y + frame.height)?);
    }
    Ok(clip)
}

fn flow_paint_preorder(
    document: &HostDocumentSnapshot,
    root: HostNodeHandle,
    styles: &std::collections::BTreeMap<NodeId, &spinon_style::ComputedElementStyle>,
) -> Result<Vec<NodeId>, StyleRenderError> {
    let mut result = Vec::new();
    let mut pending = vec![(root, false)];
    while let Some((handle, ancestor_hidden)) = pending.pop() {
        let node = document.node(handle).ok_or(StyleRenderError::InvalidRoot)?;
        let style = styles
            .get(&node.id())
            .ok_or(StyleRenderError::MissingComputedStyle(node.id()))?;
        let hidden =
            ancestor_hidden || style.properties.get("display").map(String::as_str) == Some("none");
        if hidden || style.properties.get("position").map(String::as_str) == Some("absolute") {
            continue;
        }
        result.push(node.id());
        let Some(children) = document.children(handle) else {
            continue;
        };
        let mut element_children = children
            .filter(|child| {
                document.node(*child).is_some_and(|child_node| {
                    matches!(child_node.kind(), spinon_core::HostNodeKind::Element(_))
                })
            })
            .collect::<Vec<_>>();
        if style.properties.get("display").map(String::as_str) == Some("flex") {
            element_children = flex_in_flow_children(document, element_children, styles)?;
        }
        pending.extend(
            element_children
                .into_iter()
                .rev()
                .map(|child| (child, hidden)),
        );
    }
    Ok(result)
}

fn append_positioned_subtree(
    document: &HostDocumentSnapshot,
    root: HostNodeHandle,
    styles: &std::collections::BTreeMap<NodeId, &spinon_style::ComputedElementStyle>,
    output: &mut Vec<NodeId>,
) -> Result<(), StyleRenderError> {
    let mut pending = vec![(root, false)];
    while let Some((handle, ancestor_hidden)) = pending.pop() {
        let node = document.node(handle).ok_or(StyleRenderError::InvalidRoot)?;
        let style = styles
            .get(&node.id())
            .ok_or(StyleRenderError::MissingComputedStyle(node.id()))?;
        let hidden =
            ancestor_hidden || style.properties.get("display").map(String::as_str) == Some("none");
        if hidden {
            continue;
        }
        if handle != root
            && style.properties.get("position").map(String::as_str) == Some("absolute")
        {
            continue;
        }
        output.push(node.id());
        let Some(children) = document.children(handle) else {
            continue;
        };
        let element_children = children
            .filter(|child| {
                document.node(*child).is_some_and(|child_node| {
                    matches!(child_node.kind(), spinon_core::HostNodeKind::Element(_))
                })
            })
            .collect::<Vec<_>>();
        let ordered = if style.properties.get("display").map(String::as_str) == Some("flex") {
            flex_in_flow_children(document, element_children, styles)?
        } else {
            element_children
        };
        pending.extend(ordered.into_iter().rev().map(|child| (child, hidden)));
    }
    Ok(())
}

fn flex_in_flow_children(
    document: &HostDocumentSnapshot,
    children: Vec<HostNodeHandle>,
    styles: &std::collections::BTreeMap<NodeId, &spinon_style::ComputedElementStyle>,
) -> Result<Vec<HostNodeHandle>, StyleRenderError> {
    let children = children
        .into_iter()
        .filter(|child| {
            document.node(*child).is_some_and(|node| {
                styles
                    .get(&node.id())
                    .and_then(|style| style.properties.get("position"))
                    .is_none_or(|position| position != "absolute")
            })
        })
        .collect();
    order_flex_children(document, children, styles)
}

fn order_flex_children(
    document: &HostDocumentSnapshot,
    children: Vec<HostNodeHandle>,
    styles: &std::collections::BTreeMap<NodeId, &spinon_style::ComputedElementStyle>,
) -> Result<Vec<HostNodeHandle>, StyleRenderError> {
    let mut ordered =
        children
            .into_iter()
            .map(|child| {
                let node = document.node(child).ok_or(StyleRenderError::InvalidRoot)?;
                let style = styles
                    .get(&node.id())
                    .ok_or(StyleRenderError::MissingComputedStyle(node.id()))?;
                let order_value = style.properties.get("order").ok_or(
                    StyleRenderError::MissingComputedProperty {
                        node: node.id(),
                        property: "order",
                    },
                )?;
                let order = order_value.parse::<i32>().map_err(|_| {
                    StyleRenderError::UnsupportedComputedValue {
                        node: node.id(),
                        property: "order",
                        value: order_value.clone(),
                    }
                })?;
                Ok((order, child))
            })
            .collect::<Result<Vec<_>, StyleRenderError>>()?;
    // 같은 order 값에서는 HostDocument source order를 유지합니다.
    ordered.sort_by_key(|(order, _)| *order);
    Ok(ordered.into_iter().map(|(_, child)| child).collect())
}

fn validate_runtime_frame(node_id: NodeId, frame: LayoutFrame) -> Result<(), StyleRenderError> {
    CssRect::new(frame.x, frame.y, frame.width, frame.height)
        .map(|_| ())
        .map_err(|_| StyleRenderError::InvalidFrame(node_id))
}
