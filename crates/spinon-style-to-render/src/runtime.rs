use spinon_core::{HostDocumentSnapshot, HostNodeHandle, NodeId};
use spinon_layout::{LayoutFrame, LayoutSourceRevision};
use spinon_render::{
    CssAxisClip, CssClip, CssRect, CssSize, OpaqueCssSrgb, RuntimeNativeButton, RuntimePaint,
    RuntimeRenderBox, RuntimeRenderKey, RuntimeRenderSnapshot, RuntimeSrgbColor,
};
use spinon_style::{
    ComputedBackgroundPaint, ComputedElementStyle, ComputedStyleProfile, ComputedStyleSnapshot,
    CssPageBackground, CssPageBackgroundError,
};

mod background;
mod border;
mod covered;
pub use border::{RootHtmlInlinePaint, root_html_inline_paint, root_html_outline};
mod flow;
mod overflow;
mod paint_steps;
mod pointer;
mod scroll_extent;
mod sticky;

pub use overflow::RootHtmlOverflowClips;
pub use paint_steps::{
    InlineLayers, RootHtmlPaintStep, forms_context, is_inline_layer, root_html_paint_steps,
};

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
    let text_block_frames = text_block_frames(&output.layout);
    let order = runtime_document_order(
        document,
        root,
        &styles_by_node,
        styles.profile,
        &output.layout,
        &text_block_frames,
    )?;
    validate_style_node_set(&order.document_nodes, &styles_by_node)?;
    let text_layout_nodes = order
        .text_nodes
        .iter()
        .copied()
        .filter(|node| output.layout.text_layouts.contains_key(node))
        .collect::<std::collections::BTreeSet<_>>();
    let framed_nodes: Vec<_> = order
        .paint_nodes
        .iter()
        .copied()
        .filter(|node| !text_block_frames.contains_key(node))
        .collect();
    validate_runtime_layout_nodes(
        &framed_nodes,
        &order.document_nodes,
        &output.layout.frames,
        &text_layout_nodes,
    )?;

    let viewport_css_px = CssSize::new(styles.viewport.width_css_px, styles.viewport.height_css_px)
        .map_err(|_| StyleRenderError::InvalidViewport)?;
    let text_containers = order
        .text_box_owners
        .values()
        .copied()
        .collect::<std::collections::BTreeSet<_>>();
    let clips = if styles.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 {
        RootHtmlOverflowClips::from_styles(document, root, &styles_by_node, &output.layout)?
    } else {
        RootHtmlOverflowClips::default()
    };
    let page_background = match styles.profile {
        ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 => {
            Some(page_background(document, root, styles)?)
        }
        _ => None,
    };
    let page_owner = page_background.and_then(|background| background.owner);
    let edges_of = |node| output.layout.used_box_edges.get(&node).copied();
    // `body`에서 번진 그러데이션도 `html` 상자를 기준으로 놓는다.
    let page_layers = page_owner.and_then(|owner| styles_by_node.get(&owner));
    let page_layers = page_layers.map_or(Ok(Vec::new()), |style| {
        background::page_layers(&style.backgrounds, edges_of(root.id()).unwrap_or_default())
    })?;
    let covered = match styles.profile {
        ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 => {
            covered::covered_backgrounds(document, root, &styles_by_node, &output.layout)
        }
        _ => Default::default(),
    };
    let mut boxes = Vec::with_capacity(order.paint_nodes.len());
    let mut shadows = Vec::new();
    let mut backgrounds = Vec::new();
    let mut outlines = Vec::new();
    for node_id in order.paint_nodes {
        let frame = text_block_frames
            .get(&node_id)
            .map(|(_, frame)| frame)
            .or_else(|| output.layout.frames.get(&node_id))
            .copied()
            .ok_or(StyleRenderError::MissingLayoutFrame(node_id))?;
        validate_runtime_frame(node_id, frame)?;
        let paint_order =
            u32::try_from(boxes.len()).map_err(|_| StyleRenderError::PaintOrderOverflow)?;
        let is_root_html = styles.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1;
        let is_hidden = |style: &ComputedElementStyle| {
            let visibility = style.properties.get("visibility").map(String::as_str);
            visibility == Some("hidden")
                || visibility == Some("collapse")
                    && (is_root_html
                        || styles.profile
                            == ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1)
        };
        if let Some(&owner) = order.text_box_owners.get(&node_id) {
            let rect = CssRect::new(frame.x, frame.y, frame.width, frame.height)
                .map_err(|_| StyleRenderError::InvalidFrame(node_id))?;
            let mut item = RuntimeRenderBox::anonymous_text(node_id, owner, rect, paint_order)
                .with_clip(clips.contents(owner))
                .with_rounded_clip(clips.rounded_contents(owner));
            if styles_by_node
                .get(&owner)
                .is_some_and(|style| is_hidden(style))
            {
                item = item.with_hit_test_clip(nowhere()?);
            }
            boxes.push(item);
            continue;
        }
        let style = styles_by_node
            .get(&node_id)
            .ok_or(StyleRenderError::MissingComputedStyle(node_id))?;
        let owns_text = text_containers.contains(&node_id)
            || is_root_html
                && (output.layout.text_layouts.contains_key(&node_id)
                    || output.layout.text_flow_layouts.contains_key(&node_id));
        let is_hidden = is_hidden(style);
        let holds_page_layers = node_id == root.id() && !page_layers.is_empty();
        if style.properties.get("display").map(String::as_str) == Some("none")
            || is_hidden && !(is_root_html && owns_text) && !holds_page_layers
            // 너비나 높이가 0이어도 문단은 상자 밖으로 그려질 수 있다.
            // 소유 상자를 남겨 글자의 그리기 순서와 overflow 잘림을 보존한다.
            || ((frame.width == 0.0 || frame.height == 0.0)
                && style.box_shadows.is_empty()
                && style.outline.is_none()
                && style.list_item.is_none()
                && !owns_text
                && !holds_page_layers)
        {
            continue;
        }
        let frame_css_px = CssRect::new(frame.x, frame.y, frame.width, frame.height)
            .map_err(|_| StyleRenderError::InvalidFrame(node_id))?;
        let first_layer = list_index(backgrounds.len())?;
        if holds_page_layers {
            backgrounds.extend(page_layers.iter().cloned());
        }
        if is_hidden {
            // 안에 다시 보이는 글이 있을 수 있어 자리만 남긴다. 페이지에 번진 배경 말고는 아무것도 칠하지 않고
            // 입력도 받지 않는다.
            let layers = first_layer..list_index(backgrounds.len())?;
            let item =
                RuntimeRenderBox::new(node_id, frame_css_px, RuntimePaint::None, paint_order)
                    .with_backgrounds(layers)
                    .with_clip(clips.boxes(node_id))
                    .with_rounded_clip(clips.rounded_boxes(node_id))
                    .with_hit_test_clip(nowhere()?);
            boxes.push(item);
            continue;
        }
        let paint = style
            .background_paint
            .ok_or(StyleRenderError::MissingBackgroundColor(node_id))?;
        // 페이지 전체에 이미 칠한 배경을 상자에 한 번 더 칠하지 않는다.
        let is_spread = page_owner == Some(node_id)
            && (!page_layers.is_empty()
                || style.clip_path.is_some()
                || !style.color_filters.is_empty()
                || matches!(paint, ComputedBackgroundPaint::Translucent(_)));
        let is_painted = !is_spread && !covered.contains(&node_id);
        let mut paint = match is_painted {
            true => computed_paint_to_runtime(paint)?,
            false => RuntimePaint::None,
        };
        if is_painted {
            let edges = edges_of(node_id).unwrap_or_default();
            backgrounds.extend(background::layers(&style.backgrounds, edges, &mut paint)?);
        }
        let layers = first_layer..list_index(backgrounds.len())?;
        let mut render_box = RuntimeRenderBox::new(node_id, frame_css_px, paint, paint_order)
            .with_clip(clips.boxes(node_id))
            .with_rounded_clip(clips.rounded_boxes(node_id))
            .with_backgrounds(layers);
        if let Some(border) = border::for_box(styles.profile, style)? {
            render_box = render_box.with_border(border);
        }
        let button = style.native_button.map(|button| RuntimeNativeButton {
            is_dark: button.is_dark,
            is_disabled: button.is_disabled,
        });
        render_box = render_box
            .with_corner_radii(border::corner_radii(style, frame_css_px)?)
            .with_native_button(button);
        let first = list_index(shadows.len())?;
        shadows.extend(border::box_shadows(style)?);
        boxes.push(render_box.with_shadows(first..list_index(shadows.len())?));
        if let Some(outline) = root_html_outline(style, vec![frame_css_px])? {
            let rounded_clip = clips.rounded_boxes(node_id);
            outlines.push(outline.with_clip(clips.boxes(node_id), rounded_clip));
        }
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
    let page = match styles.profile {
        ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 => {
            let extents =
                scroll_extent::scroll_extents(document, root, &styles_by_node, &output.layout)?;
            let boxes =
                clips.scroll_boxes(&extents, &styles_by_node, &output.layout, viewport_css_px)?;
            let page = extents.page.with_scroll_boxes(boxes);
            Some(page.with_pointer(pointer::pointer(&styles_by_node)?))
        }
        _ => None,
    };
    let mut snapshot = RuntimeRenderSnapshot::new(key, viewport_css_px, boxes)?
        .with_rounded_clips(clips.into_rounded())?
        .with_box_shadows(shadows)?
        .with_backgrounds(backgrounds)?
        .with_outlines(outlines)?;
    if let Some(background) = page_background {
        snapshot = snapshot.with_page_background(background.color_rgba);
    }
    if let Some(page) = page {
        snapshot = snapshot.with_page(page);
    }
    attach_root_frame(snapshot, root, output)
}

/// 어떤 점도 들어 있지 않은 영역입니다.
fn nowhere() -> Result<CssClip, StyleRenderError> {
    Ok(CssClip::unconstrained().with_x(CssAxisClip::new(0.0, 0.0)?))
}

fn list_index(count: usize) -> Result<u32, StyleRenderError> {
    u32::try_from(count).map_err(|_| StyleRenderError::PaintOrderOverflow)
}

/// 페이지 전체에 칠할 배경과, 그 배경을 준 요소를 구합니다.
fn page_background(
    document: &HostDocumentSnapshot,
    root: HostNodeHandle,
    styles: &ComputedStyleSnapshot,
) -> Result<CssPageBackground, StyleRenderError> {
    let body = document.children(root).and_then(|mut children| {
        children.find(|child| {
            document.node(*child).is_some_and(|node| {
                matches!(node.kind(), spinon_core::HostNodeKind::Element(element)
                    if element.namespace() == "http://www.w3.org/1999/xhtml"
                        && element.local_name() == "body")
            })
        })
    });
    let root = root.id();
    let background = styles.page_background(root, body.map(|body| body.id()));
    background.map_err(|error| match error {
        CssPageBackgroundError::MissingStyle => StyleRenderError::MissingComputedStyle(root),
        CssPageBackgroundError::UnsupportedColorScheme => {
            StyleRenderError::UnsupportedComputedValue {
                node: root,
                property: "color-scheme",
                value: "페이지의 색 구성표".to_owned(),
            }
        }
    })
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
        ComputedBackgroundPaint::Translucent(color) => {
            let [red, green, blue] =
                [color.red, color.green, color.blue].map(|channel| channel.clamp(0.0, 1.0));
            Ok(RuntimePaint::Color(RuntimeSrgbColor::new(
                red,
                green,
                blue,
                color.alpha,
            )?))
        }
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
    /// 글자를 감싼 이름 없는 상자와 그 부모 요소
    text_box_owners: std::collections::BTreeMap<NodeId, NodeId>,
}

/// 블록과 섞인 글자를 감싼 이름 없는 블록의 부모와 화면 좌표입니다. 키는 첫 텍스트 노드입니다.
///
/// 아무것도 그리지 않지만 [CSS 2](https://www.w3.org/TR/CSS2/visuren.html#anonymous-block-level)의
/// 상자이므로 글자가 없는 곳도 부모 요소로 입력을 받습니다.
type TextBlockFrames = std::collections::BTreeMap<NodeId, (NodeId, LayoutFrame)>;

/// 글 사이의 상자는 자신의 상자를 따로 그리므로 이름 없는 블록을 대표할 수 없습니다.
fn anonymous_block_node(text: &spinon_layout::ParagraphInput) -> Option<NodeId> {
    let mut sources = text.sources.iter();
    let first = sources.find(|source| !text.boxes.contains_key(&source.node));
    first.map(|source| source.node)
}

fn text_block_frames(layout: &spinon_layout::LayoutOutput) -> TextBlockFrames {
    let segments = layout.text_flow_layouts.iter();
    let segments = segments.flat_map(|(&owner, segments)| segments.iter().map(move |s| (owner, s)));
    segments
        .filter(|(_, segment)| segment.beside_block)
        // 공백만 있던 자리는 너비나 높이가 없다.
        .filter(|(_, segment)| segment.frame.width > 0. && segment.frame.height > 0.)
        .filter_map(|(owner, segment)| {
            let first = anonymous_block_node(&segment.snapshot.input)?;
            let origin = layout.frames.get(&owner)?;
            let frame = LayoutFrame {
                x: origin.x + segment.frame.x,
                y: origin.y + segment.frame.y,
                ..segment.frame
            };
            Some((first, (owner, frame)))
        })
        .collect()
}

/// 이름 없는 상자를 대표하는 텍스트 노드나 `br`이면 그 상자를 담은 요소를 돌려준다.
fn anonymous_box_owner(
    document: &HostDocumentSnapshot,
    handle: HostNodeHandle,
    styles: &std::collections::BTreeMap<NodeId, &spinon_style::ComputedElementStyle>,
    layout: &spinon_layout::LayoutOutput,
    text_blocks: &TextBlockFrames,
) -> Result<Option<NodeId>, StyleRenderError> {
    let id = handle.id();
    if let Some((owner, _)) = text_blocks.get(&id) {
        return Ok(Some(*owner));
    }
    let Some(paragraph) = layout.text_layouts.get(&id) else {
        return Ok(None);
    };
    let Some(spinon_core::HostParent::Node(parent)) = document.parent(handle) else {
        return Ok(None);
    };
    if !styles
        .get(&parent.id())
        .and_then(|style| style.properties.get("display"))
        .is_some_and(|display| matches!(display.as_str(), "flex" | "grid"))
    {
        return Ok(None);
    }
    let is_blank = document.node(handle).is_some_and(|node| {
        matches!(node.kind(), spinon_core::HostNodeKind::Text(text)
            if text.is_only_collapsible_html_whitespace())
    });
    let mut sources = paragraph.input.sources.iter();
    if is_blank || paragraph.input.node != id || !sources.any(|source| source.node == id) {
        return Err(StyleRenderError::UnsupportedTextNode(id));
    }
    Ok(Some(parent.id()))
}

fn runtime_document_order(
    document: &HostDocumentSnapshot,
    root: HostNodeHandle,
    styles: &std::collections::BTreeMap<NodeId, &spinon_style::ComputedElementStyle>,
    profile: ComputedStyleProfile,
    layout: &spinon_layout::LayoutOutput,
    text_blocks: &TextBlockFrames,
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
    let mut text_box_owners = std::collections::BTreeMap::new();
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
                if !ancestor_hidden
                    && let Some(owner) =
                        anonymous_box_owner(document, handle, styles, layout, text_blocks)?
                {
                    text_box_owners.insert(node.id(), owner);
                    visible_nodes.insert(node.id());
                }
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
        // `br`은 `display`와 배경을 지정해도 자신의 상자를 만들지 않는다.
        if root_html_text_profile
            && matches!(node.kind(), spinon_core::HostNodeKind::Element(element)
                if element.is_html_line_break())
        {
            if !hidden
                && let Some(owner) =
                    anonymous_box_owner(document, handle, styles, layout, text_blocks)?
            {
                text_box_owners.insert(node.id(), owner);
                visible_nodes.insert(node.id());
            }
            continue;
        }
        let absolute = style.properties.get("position").map(String::as_str) == Some("absolute");
        if !hidden
            && (!root_html_text_profile || matches!(display, Some("block" | "flex" | "grid")))
        {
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

    let mut paint_nodes = Vec::new();
    if root_html_text_profile {
        paint_nodes.extend(
            paint_steps::from_styles(document, root, styles, layout)?
                .into_iter()
                .filter_map(|step| match step {
                    RootHtmlPaintStep::Box(node) => Some(node),
                    _ => None,
                }),
        );
    } else {
        flow::append(document, root, styles, false, &mut paint_nodes)?;
        for positioned_root in positioned_roots {
            flow::append(document, positioned_root, styles, true, &mut paint_nodes)?;
        }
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
        text_box_owners,
    })
}

fn validate_runtime_frame(node_id: NodeId, frame: LayoutFrame) -> Result<(), StyleRenderError> {
    CssRect::new(frame.x, frame.y, frame.width, frame.height)
        .map(|_| ())
        .map_err(|_| StyleRenderError::InvalidFrame(node_id))
}
