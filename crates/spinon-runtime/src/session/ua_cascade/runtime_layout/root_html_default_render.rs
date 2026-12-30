use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use spinon_core::{HostDocumentSnapshot, HostNodeHandle, HostNodeKind, NodeId};
use spinon_layout::{
    GlyphBitmapContent, InlineRunStyle, LayoutFrame, LayoutTextSnapshot, ParagraphDecorations,
    ParagraphStyle, TextGlyph, TextGlyphRasterSnapshot, TextLayoutEngine, TextLayoutSnapshot,
    TextSourceRange,
};
use spinon_render::{
    CssClip, CssRect, RuntimeGlyphBitmap, RuntimePixelMap, RuntimeRenderSnapshot,
    RuntimeRenderText, RuntimeSrgbColor, RuntimeSubpixel, snap_text_origin,
};
use spinon_style::{ComputedCornerRadii, ComputedCssVerticalAlign, ComputedStyleSnapshot};
use spinon_style_to_render::InlineLayers;

use super::{
    RuntimeLayoutFailure, layout_failure,
    root_html_contents::{self, TextPart},
};

#[path = "root_html_default_render/clip_text.rs"]
mod clip_text;
#[path = "root_html_default_render/counters.rs"]
mod counters;
#[path = "root_html_default_render/decorations.rs"]
mod decorations;
#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
#[path = "root_html_default_render/fixture.rs"]
mod fixture;
#[cfg(test)]
#[path = "root_html_default_render/flex_tests.rs"]
mod flex_tests;
#[path = "root_html_default_render/generated.rs"]
pub(in crate::session::ua_cascade) mod generated;
#[path = "root_html_default_render/hit_areas.rs"]
mod hit_areas;
#[path = "root_html_default_render/images.rs"]
mod images;
#[path = "root_html_default_render/inline_paint.rs"]
mod inline_paint;
#[path = "root_html_default_render/layers.rs"]
mod layers;
#[path = "root_html_default_render/markers.rs"]
mod markers;
#[path = "root_html_default_render/outlines.rs"]
mod outlines;
#[path = "root_html_default_render/style.rs"]
mod style;
#[path = "root_html_default_render/text_map.rs"]
mod text_map;
#[path = "root_html_default_render/text_overflow.rs"]
mod text_overflow;
#[path = "root_html_default_render/tree.rs"]
mod tree;
#[path = "root_html_default_render/webkit_box.rs"]
mod webkit_box;

#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
pub(super) use self::fixture::{
    prepare_text_owner as prepare_fixture_text_owner,
    prepare_text_owners as prepare_fixture_text_owners,
};

use self::inline_paint::Fill;
use self::style::{
    inline_run_style, paragraph_style, property, require_property, runtime_text_color,
    unsupported_style, validate_frame,
};
use self::text_map::TextMap;
use self::tree::{collect_handles, validate_root, validate_visible_tree};

/// 요소마다 직접 가진 글자의 색입니다. `visibility`로 숨긴 요소에는 색이 없습니다.
type StyleColors = BTreeMap<NodeId, Option<RuntimeSrgbColor>>;

pub(super) struct Input {
    images: Option<images::InlineImages>,
    background_images: BTreeMap<String, spinon_render::RuntimeBackgroundBitmap>,
    pub(super) paragraph_styles: BTreeMap<NodeId, ParagraphStyle>,
    pub(super) inline_run_styles: BTreeMap<NodeId, InlineRunStyle>,
    inline_paints: BTreeMap<NodeId, inline_paint::InlinePaint>,
    decorations: BTreeMap<NodeId, decorations::Decoration>,
    /// 바깥 요소의 밑줄이 안쪽 글자에 이어지지 않는 상자. 글 사이에 놓였거나 흐름을 벗어났다.
    isolated: BTreeSet<NodeId>,
    /// 밑줄이 획을 피하지 않는 글을 가진 요소
    crossed: BTreeSet<NodeId>,
    /// 배경을 글자로 오려 내는 요소
    clip_text: clip_text::ClipText,
    /// 줄에서 자신의 상자를 만드는 인라인 요소. 글자를 세로로 픽셀에 맞추는 기준이 된다.
    boxed_inlines: BTreeSet<NodeId>,
    /// 아우트라인을 그릴 인라인 요소
    outlined_inlines: BTreeSet<NodeId>,
    /// 쌓임 맥락을 만든 요소
    contexts: BTreeSet<NodeId>,
    /// 옮기거나 반투명해서 따로 그리는 인라인 요소
    inline_layers: BTreeSet<NodeId>,
    pub(super) engine: TextLayoutEngine,
    style_colors: StyleColors,
    /// 글을 담은 상자의 둥근 모서리
    corner_radii: BTreeMap<NodeId, ComputedCornerRadii>,
    marker_sources: BTreeMap<NodeId, markers::Source>,
    markers: BTreeMap<NodeId, markers::Marker>,
    line_struts: BTreeMap<NodeId, f32>,
    /// 블록마다 줄의 끝에 놓을 글과, 그 글꼴로 조판한 것
    line_endings: BTreeMap<NodeId, text_overflow::Endings<String>>,
    ellipses: BTreeMap<NodeId, text_overflow::Endings<TextLayoutSnapshot>>,
    node_handles: BTreeMap<NodeId, HostNodeHandle>,
    device_scale_factor: f32,
}

impl Input {
    /// 목록의 표시와 줄의 끝에 놓을 `…`를 조판합니다. 글꼴과 문단의 스타일을 정한 뒤 배치하기 전에 불러야 합니다.
    pub(super) fn layout_markers(&mut self) -> Result<(), RuntimeLayoutFailure> {
        self.markers = markers::layout(
            &self.marker_sources,
            &self.paragraph_styles,
            &mut self.engine,
        )?;
        self.line_struts = markers::line_struts(&self.markers);
        self.ellipses =
            text_overflow::layout(&self.line_endings, &self.paragraph_styles, &mut self.engine)?;
        Ok(())
    }

    pub(super) fn image_natural_sizes(&self) -> BTreeMap<NodeId, [u32; 2]> {
        self.images
            .iter()
            .flat_map(|images| images.resources.images())
            .map(|(&id, decoded)| {
                let size = decoded.dimensions();
                (id, [size.width(), size.height()])
            })
            .collect()
    }

    pub(super) fn resources(
        &self,
    ) -> Result<
        spinon_style_to_layout::RootHtmlLayoutResources<'_>,
        spinon_style_to_layout::StyleLayoutError,
    > {
        let intrinsic_sizes = self
            .images
            .as_ref()
            .map(|images| images.resources.to_layout_intrinsic_size_snapshot())
            .transpose()?;
        Ok(spinon_style_to_layout::RootHtmlLayoutResources {
            paragraph_styles: &self.paragraph_styles,
            inline_run_styles: &self.inline_run_styles,
            boxed_inlines: &self.boxed_inlines,
            text_engine: &self.engine,
            line_struts: &self.line_struts,
            intrinsic_sizes,
        })
    }
}

/// 한 번에 그리는 문단입니다. 블록과 섞인 글자는 블록 앞뒤가 서로 다른 문단입니다.
#[derive(Clone, Copy)]
struct Paragraph<'a> {
    /// 그리기 순서에서 문단의 자리를 가리키는 노드
    step: NodeId,
    owner: NodeId,
    origin: [f32; 2],
    offset: [f32; 2],
    /// 줄을 담은 상자. 블록과 섞인 글자는 글자를 담으려고 만든 상자이다.
    frame: LayoutFrame,
    /// `frame`의 모서리
    corner_radii: Option<&'a ComputedCornerRadii>,
    text: &'a LayoutTextSnapshot,
    /// 상자나 층이 있으면 나눠 그리는, 블록 안에서 흐르는 문단인지 여부
    is_flow: bool,
    /// 형제 블록이 있어 이름 없는 블록으로 감싼 문단인지 여부
    is_beside_block: bool,
}

pub(super) fn prepare(
    snapshot: &HostDocumentSnapshot,
    root: HostNodeHandle,
    styles: &ComputedStyleSnapshot,
    resources: &mut super::super::RenderResources,
) -> Result<Input, RuntimeLayoutFailure> {
    if styles.profile != spinon_style::ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
        || !styles.viewport.device_scale_factor.is_finite()
        || styles.viewport.device_scale_factor <= 0.0
    {
        return Err(layout_failure(
            "invalid_root_html_default_render_environment",
            None,
            None,
        ));
    }
    if root.generation() != snapshot.generation() {
        return Err(layout_failure(
            "root_html_default_render_revision_mismatch",
            Some(root.id().get()),
            None,
        ));
    }

    let style_by_node = styles
        .elements
        .iter()
        .map(|style| (style.node_id, style))
        .collect::<BTreeMap<_, _>>();
    if style_by_node.len() != styles.elements.len() {
        return Err(layout_failure(
            "duplicate_root_html_computed_style",
            None,
            None,
        ));
    }
    validate_root(snapshot, root)?;
    let node_handles = collect_handles(snapshot, root)?;
    let visible_elements = validate_visible_tree(snapshot, root, &style_by_node)?;

    let images = images::InlineImages::prepare(
        snapshot,
        &node_handles,
        &visible_elements,
        &style_by_node,
        &mut resources.images,
    )?;
    let background_images = images::backgrounds(
        &visible_elements,
        &style_by_node,
        images.as_ref(),
        &mut resources.images,
    )?;
    let mut paragraph_styles = BTreeMap::new();
    let mut inline_run_styles = BTreeMap::new();
    let mut inline_paints = BTreeMap::new();
    let mut decorations = BTreeMap::new();
    let mut style_colors = BTreeMap::new();
    let mut isolated = BTreeSet::new();
    let mut crossed = BTreeSet::new();
    let mut line_endings = BTreeMap::new();
    let mut outlined_inlines = BTreeSet::new();
    let mut inline_layers = BTreeSet::new();
    let mut contexts = BTreeSet::new();
    let mut corner_radii = BTreeMap::new();
    let mut clip_text = clip_text::ClipText::default();
    for style in styles.elements.iter() {
        if !visible_elements.contains(&style.node_id) {
            continue;
        }
        clip_text.add(style);
        let display = property(style, "display")?;
        let color = runtime_text_color(style)?;
        let is_visible = property(style, "visibility")? == "visible";
        style_colors.insert(style.node_id, is_visible.then_some(color));
        let is_line_break = |node| {
            let node = snapshot.node(node);
            node.is_some_and(|node| tree::is_line_break(node.kind()))
        };
        if is_line_break(node_handles[&style.node_id]) {
            // 줄바꿈은 부모의 글자와 함께 배치하고 자신의 스타일은 쓰지 않는다.
            continue;
        }
        let handle = node_handles[&style.node_id];
        if layers::forms_context(snapshot, handle, style, &style_by_node)? {
            contexts.insert(style.node_id);
        }
        let is_out_of_flow = matches!(
            style.layout_position,
            spinon_style::ComputedCssPosition::Absolute | spinon_style::ComputedCssPosition::Fixed
        );
        if style.is_atomic_inline || is_out_of_flow {
            isolated.insert(style.node_id);
        }
        if style.crosses_ink {
            crossed.insert(style.node_id);
        }
        if outlines::is_outlined_inline(style)? {
            outlined_inlines.insert(style.node_id);
        }
        // 백분율은 상자의 `line-height`에서 잰다. `normal`의 높이는 글꼴이 정한다.
        let is_relative = matches!(
            style.vertical_align,
            Some(ComputedCssVerticalAlign::Length { percent, .. }) if percent != 0.0
        );
        if style.is_atomic_inline && is_relative {
            inline_run_styles.insert(style.node_id, inline_run_style(style)?);
        }
        if let Some(decoration) = decorations::decoration(style)? {
            decorations.insert(style.node_id, decoration);
        }
        match display {
            "block"
                if images.as_ref().is_some_and(|images| {
                    images.resources.images().contains_key(&style.node_id)
                }) => {}
            "block" => {
                let radii = style.corner_radii.clone();
                corner_radii.extend(radii.map(|radii| (style.node_id, radii)));
                paragraph_styles.insert(style.node_id, paragraph_style(style)?);
                webkit_box::validate(snapshot, node_handles[&style.node_id], &style_by_node)?;
                let root_style = style_by_node[&root.id()];
                let endings = text_overflow::endings(snapshot, root, root_style, style)?;
                line_endings.extend(endings.map(|endings| (style.node_id, endings)));
            }
            "inline" => {
                // 줄 안에서 붙는 요소는 아직 그릴 수 없다.
                require_property(style, "position", &["static", "relative"])?;
                if spinon_style_to_render::is_inline_layer(style) {
                    inline_layers.insert(style.node_id);
                }
                inline_run_styles.insert(style.node_id, inline_run_style(style)?);
                if !is_visible {
                    continue;
                }
                let paint = spinon_style_to_render::root_html_inline_paint(style);
                let mut paint = paint.map_err(|error| {
                    layout_failure(
                        "unsupported_root_html_default_render_inline_paint",
                        Some(style.node_id.get()),
                        Some(error.to_string()),
                    )
                })?;
                for layer in &mut paint.layers {
                    layer.bind_bitmap(&background_images).map_err(|message| {
                        layout_failure(
                            "invalid_inline_background_image",
                            Some(style.node_id.get()),
                            Some(message),
                        )
                    })?;
                }
                inline_paints.insert(
                    style.node_id,
                    inline_paint::InlinePaint {
                        background: paint.background,
                        layers: paint.layers,
                        is_rtl: property(style, "direction")? == "rtl",
                        border: paint.border,
                        corner_radii: style.corner_radii.clone(),
                    },
                );
            }
            "flex" | "grid" => {
                let handle = node_handles[&style.node_id];
                if snapshot.children(handle).into_iter().flatten().any(|child| {
                    is_line_break(child)
                        || matches!(snapshot.node(child).map(|node| node.kind()), Some(HostNodeKind::Text(text)) if !text.is_only_collapsible_html_whitespace())
                }) {
                    paragraph_styles.insert(style.node_id, paragraph_style(style)?);
                }
            }
            _ => {
                return Err(unsupported_style(style.node_id, "display", display));
            }
        }
    }

    let mut boxed_inlines = inline_paint::boxed_inlines(
        snapshot,
        &node_handles,
        &style_by_node,
        &inline_run_styles,
        &inline_paints,
    )?;
    // 층을 이룬 요소는 배경이 없어도 줄에서 상자를 만든다.
    boxed_inlines.extend(&inline_layers);
    let device_scale_factor = styles.viewport.device_scale_factor;
    let mut engine = TextLayoutEngine::new_for_runtime();
    if let Some((family, bytes)) = resources.font.get() {
        engine
            .register_font(family, bytes)
            .map_err(|error| layout_failure("invalid_graph_font", None, Some(error.to_string())))?;
    }
    engine
        .set_device_scale_factor(device_scale_factor)
        .map_err(|error| {
            layout_failure(
                "invalid_root_html_default_render_environment",
                None,
                Some(error.to_string()),
            )
        })?;
    let marker_sources = markers::sources(
        snapshot,
        root,
        &style_by_node,
        &node_handles,
        &visible_elements,
    )?;
    Ok(Input {
        images,
        background_images,
        paragraph_styles,
        inline_run_styles,
        inline_paints,
        decorations,
        isolated,
        crossed,
        clip_text,
        boxed_inlines,
        outlined_inlines,
        contexts,
        inline_layers,
        engine,
        corner_radii,
        marker_sources,
        markers: BTreeMap::new(),
        line_struts: BTreeMap::new(),
        line_endings,
        ellipses: BTreeMap::new(),
        style_colors,
        node_handles,
        device_scale_factor,
    })
}

pub(super) fn attach(
    snapshot: &HostDocumentSnapshot,
    root: HostNodeHandle,
    output: &spinon_style_to_layout::StyleLayoutOutput,
    input: &Input,
    detached_frames: Option<&BTreeMap<NodeId, LayoutFrame>>,
    mut scene: RuntimeRenderSnapshot,
) -> Result<RuntimeRenderSnapshot, RuntimeLayoutFailure> {
    scene
        .bind_background_bitmaps(&input.background_images)
        .map_err(|message| layout_failure("invalid_background_image", None, Some(message)))?;
    let expected_key = scene.key();
    let expected_source = spinon_layout::LayoutSourceRevision::HostDocument {
        generation: snapshot.generation(),
        document: snapshot.document_revision(),
        render_tree: snapshot.render_tree_revision(),
    };
    let viewport = output.computed_styles.viewport;
    if expected_key.generation() != snapshot.generation()
        || expected_key.document_revision() != snapshot.document_revision()
        || expected_key.render_tree_revision() != snapshot.render_tree_revision()
        || expected_key.style_revision() != output.computed_styles.style_revision
        || expected_key.environment_revision() != viewport.environment_revision
        || scene.viewport_css_px().width().to_bits() != viewport.width_css_px.to_bits()
        || scene.viewport_css_px().height().to_bits() != viewport.height_css_px.to_bits()
        || viewport.device_scale_factor.to_bits() != input.device_scale_factor.to_bits()
        || output.layout.revision.source() != expected_source
        || root.generation() != snapshot.generation()
    {
        return Err(layout_failure(
            "root_html_default_render_revision_mismatch",
            Some(root.id().get()),
            None,
        ));
    }

    let mut style_colors = std::borrow::Cow::Borrowed(&input.style_colors);
    let mut anonymous_owners = BTreeMap::new();
    for item in scene.boxes() {
        if let Some(parent) = item.anonymous_text_owner() {
            anonymous_owners.insert(item.node_id(), parent);
            let color = input.style_colors.get(&parent).copied().ok_or_else(|| {
                layout_failure(
                    "root_html_default_render_owner_style_missing",
                    Some(parent.get()),
                    None,
                )
            })?;
            style_colors.to_mut().insert(item.node_id(), color);
        }
    }
    let clips = spinon_style_to_render::RootHtmlOverflowClips::new(snapshot, root, output)
        .map_err(|error| {
            layout_failure(
                "root_html_default_render_clip_failed",
                None,
                Some(error.to_string()),
            )
        })?;
    let frame_of = |node: NodeId| {
        let frame = output
            .layout
            .frames
            .get(&node)
            .or_else(|| detached_frames.and_then(|frames| frames.get(&node)))
            .copied()
            .ok_or_else(|| {
                layout_failure(
                    "root_html_default_render_owner_frame_missing",
                    Some(node.get()),
                    None,
                )
            })?;
        validate_frame(frame, node)?;
        Ok::<_, RuntimeLayoutFailure>(frame)
    };
    let mut paragraphs = Vec::new();
    for (&node, text) in &output.layout.text_layouts {
        let frame = frame_of(node)?;
        let edges = output.layout.used_box_edges.get(&node).ok_or_else(|| {
            layout_failure(
                "root_html_default_render_owner_edges_missing",
                Some(node.get()),
                None,
            )
        })?;
        paragraphs.push(Paragraph {
            step: node,
            owner: node,
            origin: [
                frame.x + edges.border.left + edges.padding.left,
                frame.y + edges.border.top + edges.padding.top,
            ],
            offset: [0., 0.],
            frame,
            corner_radii: input.corner_radii.get(&node),
            text,
            is_flow: false,
            is_beside_block: false,
        });
    }
    for (&owner, segments) in &output.layout.text_flow_layouts {
        let frame = frame_of(owner)?;
        for segment in segments {
            let text = &segment.snapshot;
            // 블록 사이에 놓인 문단마다 자기 자리에서 그린다. 조각의 좌표는
            // Taffy가 상자 기준으로 이미 계산한 상대 위치다.
            paragraphs.push(Paragraph {
                step: text
                    .input
                    .sources
                    .first()
                    .map_or(owner, |source| source.node),
                owner,
                origin: [frame.x, frame.y],
                offset: [segment.frame.x, segment.frame.y],
                frame: if segment.beside_block {
                    segment.frame
                } else {
                    frame
                },
                corner_radii: input
                    .corner_radii
                    .get(&owner)
                    .filter(|_| !segment.beside_block),
                text,
                is_flow: true,
                is_beside_block: segment.beside_block,
            });
        }
    }

    // 선의 자리는 글꼴을 찾아야 알 수 있다. 엔진은 선이 있는 문서에서만 복사한다.
    let mut decoration_engine = (!input.decorations.is_empty()).then(|| input.engine.clone());
    let mut texts = BTreeMap::<_, RuntimeRenderText>::new();
    let mut hidden_boxes = BTreeSet::new();
    let mut outline_areas = outlines::Areas::default();
    let scale = f64::from(input.device_scale_factor);
    // 붙은 상자의 글은 상자가 놓일 수 있는 소수 자리마다 따로 그리고, 층을 이룬 인라인 요소의 글은 층마다 따로 그린다.
    let mut drawn = Vec::new();
    for paragraph in &paragraphs {
        let is_layer = |node| input.inline_layers.contains(&node);
        let layers = Rc::new(InlineLayers::collect(paragraph.text, is_layer));
        for rest in drawn_rests(&scene, paragraph.owner, scale) {
            for layer in std::iter::once(None).chain(layers.iter().map(Some)) {
                drawn.push((*paragraph, rest, Rc::clone(&layers), layer));
            }
        }
    }
    for (mut paragraph, stuck, layers, layer) in drawn {
        let (moved, map) = scene.text_place(paragraph.owner).still(stuck, scale);
        let moved = moved.map(f64::from);
        let offset = layer.and_then(|layer| output.layout.inline_offsets.get(&layer));
        let [across, down] = offset.copied().unwrap_or_default();
        paragraph.offset[0] += across;
        paragraph.offset[1] += down;
        // 문단의 원점은 렌더러가 글자를 놓는 픽셀에 맞춘다. 그 차이를 더해 원래 자리를 지킨다.
        let places = paragraph.origin.iter_mut().zip(&mut paragraph.offset);
        for ((origin, offset), moved) in places.zip(moved) {
            let exact = f64::from(*origin) + moved;
            let snapped = snap_text_origin(exact, scale);
            *origin = snapped as f32;
            *offset += (exact - snapped) as f32;
        }
        let Paragraph { owner, text, .. } = paragraph;
        // Flex와 Grid에 직접 넣은 글자는 텍스트 노드가 소유한다. 자르는 범위는 그 부모 요소가 정한다.
        let element = anonymous_owners.get(&owner).copied().unwrap_or(owner);
        let owner_color = style_colors.get(&owner).copied().ok_or_else(|| {
            layout_failure(
                "root_html_default_render_owner_color_missing",
                Some(owner.get()),
                None,
            )
        })?;
        let source = text.input.node;
        validate_layout_text(
            snapshot,
            &input.node_handles,
            source,
            text,
            output.layout.revision,
        )?;
        let endings = input.ellipses.get(&owner);
        let shortened = endings.map(|endings| text_overflow::shorten(text, endings));
        let mut hidden_glyphs = BTreeSet::new();
        let shortened = shortened.map(|shortened| {
            hidden_boxes.extend(shortened.hidden_boxes);
            hidden_glyphs = shortened.hidden_glyphs;
            shortened.text
        });
        let text = shortened.as_ref().unwrap_or(text);
        let paragraph = Paragraph { text, ..paragraph };
        let is_split =
            paragraph.is_flow && !(text.layout.placed_boxes.is_empty() && layers.is_empty());
        let [offset_x, offset_y] = paragraph.offset;
        let mut raster_input = text.layout.clone();
        if !layers.is_empty() {
            let boxes = &mut raster_input.inline_boxes;
            boxes.retain(|item| layers.of(item.node) == layer);
            hidden_glyphs.extend(layers::glyphs_outside(&raster_input, &layers, layer));
        }
        for run in &mut raster_input.runs {
            run.baseline += offset_y;
            for glyph in &mut run.glyphs {
                glyph.x += offset_x;
                glyph.y += offset_y;
                if !glyph.x.is_finite() || !glyph.y.is_finite() {
                    return Err(layout_failure(
                        "root_html_default_render_glyph_position_invalid",
                        Some(owner.get()),
                        None,
                    ));
                }
            }
        }
        let mut areas = hit_areas::hit_areas(
            source,
            element,
            &raster_input,
            &paragraph,
            &hidden_glyphs,
            &style_colors,
            input.device_scale_factor,
        )?;
        if layer.is_some() {
            areas.remove_blanks();
        }
        let top = f64::from(paragraph.origin[1]) + f64::from(offset_y);
        let shifts = vertical_shifts(input, text, top, scale);
        for (run, shifts) in raster_input.runs.iter_mut().zip(&shifts) {
            for (glyph, shift) in run.glyphs.iter_mut().zip(shifts) {
                glyph.y += shift;
            }
        }
        // 변환한 자리의 글은 바뀐 크기로 그린다. 원점은 그대로 두고 글자의 자리를 옮긴다.
        let map = map.map(|map| TextMap::new(map, paragraph.origin, input.device_scale_factor));
        let raster_scale = match &map {
            Some(map) => map.apply(&mut raster_input),
            None => input.device_scale_factor,
        };
        if raster_scale == 0.0 {
            continue;
        }
        let turn = map.as_ref().and_then(TextMap::glyph_turn);
        let raster = input
            .engine
            .rasterize_some_glyphs(&raster_input, raster_scale, turn, |place| {
                !hidden_glyphs.contains(&place)
            })
            .map_err(|error| {
                layout_failure(
                    "root_html_default_render_raster_failed",
                    Some(owner.get()),
                    Some(error.to_string()),
                )
            })?;
        let RenderedGlyphs {
            glyphs,
            colors,
            places,
        } = render_glyphs(source, &raster_input, &raster, &style_colors)?;
        let outer = input
            .clip_text
            .around(snapshot, &input.node_handles, element)?;
        let ink_of =
            |layout: &TextLayoutSnapshot, place| input.clip_text.of_glyph(&outer, layout, place);
        let mut rects = inline_paint::box_rects(
            &raster_input.inline_boxes,
            &input.inline_paints,
            &text.input.inline_styles,
            paragraph.offset,
            input.device_scale_factor,
            map.as_ref(),
        )?;
        if let Some(engine) = &mut decoration_engine {
            let blocks = decorations::inherited(
                snapshot,
                &input.decorations,
                &input.isolated,
                input.node_handles[&element],
            );
            let offsets = &output.layout.inline_offsets;
            let lines = decoration_rects(
                engine, &paragraph, element, &shifts, offsets, &blocks, input,
            )?;
            // 선의 양 끝은 픽셀 사이에 놓일 수 있다. 옮기지 않은 글에서도 걸친 만큼 옅게 칠한다.
            let still = TextMap::new(
                RuntimePixelMap::default(),
                paragraph.origin,
                input.device_scale_factor,
            );
            let lines_map = map.as_ref().unwrap_or(&still);
            for line in lines {
                let ink = ink_of(&raster_input, line.place);
                let (run, glyph) = line.place;
                let sources = &raster_input.runs[run].glyphs[glyph].sources;
                if layers.around(&sources[0].inline_ancestors) != layer {
                    continue;
                }
                if glyph_color(source, sources, &style_colors)?.is_none() {
                    continue;
                }
                let Fill::Color(area, color) = line.fill else {
                    continue;
                };
                let pieces = lines_map.line_pieces(area, color, line.cuts).into_iter();
                rects.extend(
                    pieces.map(|(area, color, covered)| inline_paint::PlacedRect {
                        fill: Fill::Color(area, color),
                        ink: (ink.clone(), covered),
                        ..line
                    }),
                );
            }
        }
        if stuck.is_zero() {
            outline_areas.collect(
                element,
                &raster_input,
                layer,
                [0, 1].map(|axis| paragraph.origin[axis] + paragraph.offset[axis]),
                &input.outlined_inlines,
                &output.layout.frames,
            )?;
        }
        let glyphs = glyphs.into_iter().zip(colors).zip(places);
        let glyphs = glyphs.filter(|(_, place)| !hidden_glyphs.contains(place));
        let glyphs = glyphs.map(Some);
        let mut glyphs: Vec<_> = glyphs.collect();
        // 글 사이의 상자를 앞의 글 위에 그리고 뒤의 글을 그 위에 그리도록 상자마다 나눈다.
        for part in 0..=raster_input.placed_boxes.len() {
            let is_here = |place| part_of(&raster_input, place) == part;
            let here = glyphs.iter_mut();
            let here = here.filter_map(|item| item.take_if(|(_, place)| is_here(*place)));
            let ((glyphs, colors), places): ((Vec<_>, Vec<_>), Vec<_>) = here.unzip();
            let rects = rects.extract_if(.., |rect| rect.part == part).collect();
            let (rects, rect_inks, backgrounds) = inline_paint::in_paint_order(rects, &places);
            let glyph_inks = places.iter().map(|place| ink_of(&raster_input, *place));
            let inks = clip_text::inks(glyph_inks, rect_inks);
            let (areas, blanks) = areas.of(part);
            // 숨긴 문단에는 다시 보이게 한 글자와 상자만 남는다.
            let first_color = colors
                .first()
                .copied()
                .or_else(|| rects.first().map(|rect| rect.color()))
                .or_else(|| {
                    let _ = backgrounds.first()?;
                    RuntimeSrgbColor::new(0., 0., 0., 1.).ok()
                });
            // 상자와 층 사이에 글이 없어도 줄의 빈 곳은 입력을 받는다.
            let has_area = !(raster_input.placed_boxes.is_empty() && layers.is_empty())
                && !(areas.is_empty() && blanks.is_empty());
            let Some(first_color) = first_color.or(owner_color.filter(|_| has_area)) else {
                continue;
            };
            let rendered = RuntimeRenderText::new_with_glyph_colors(
                owner,
                expected_key,
                paragraph.origin[0],
                paragraph.origin[1],
                input.device_scale_factor,
                owner_color.unwrap_or(first_color),
                colors,
                // 변환한 자리에서는 그릴 때 자르는 범위도 함께 옮긴다.
                moved_clip(
                    clips.contents(element),
                    if map.is_some() { [0.0; 2] } else { moved },
                ),
                glyphs,
            )
            .and_then(|text| text.with_rects(rects)?.with_backgrounds(backgrounds))
            .map(|text| text.with_inks(inks))
            .map(|text| text.with_rounded_clip(clips.rounded_contents(element)))
            .map_err(|error| {
                layout_failure(
                    "root_html_default_render_text_snapshot_failed",
                    Some(owner.get()),
                    Some(error.to_string()),
                )
            })?
            .with_hit_areas(areas)
            .with_blank_areas(blanks)
            .with_blanks_behind(!paragraph.is_beside_block && input.contexts.contains(&owner));
            let part = match layer {
                Some(node) => TextPart::Layer(node, part),
                None if is_split => TextPart::Split(paragraph.step, part),
                None => TextPart::Whole(paragraph.step),
            };
            if !stuck.is_zero() {
                // 원래 자리의 글을 먼저 그렸다.
                if let Some(text) = texts.get_mut(&part) {
                    text.add_drawn_at(stuck, rendered);
                }
                continue;
            }
            if texts.insert(part, rendered).is_some() {
                return Err(layout_failure(
                    "duplicate_root_html_default_render_text_owner",
                    Some(owner.get()),
                    None,
                ));
            }
        }
    }
    if let Some(images) = &input.images {
        scene = images.attach(snapshot, output, scene)?;
    }
    let mut outlines = scene.outlines().to_vec();
    outlines.extend(outline_areas.into_outlines(output, &clips)?);
    scene = scene.with_outlines(outlines).map_err(|error| {
        layout_failure(
            "root_html_default_render_outline_failed",
            None,
            Some(error.to_string()),
        )
    })?;
    let markers = markers::render(snapshot, input, &output.layout, &clips, &scene)?;
    let contents = root_html_contents::Contents {
        markers,
        texts,
        hidden_boxes,
    };
    root_html_contents::attach(snapshot, root, output, &clips, scene, contents)
}

/// `owner`의 글을 그릴 자리입니다. 원래 자리가 가장 앞에 있고, 붙은 상자 안에서는 상자가 놓일 수 있는 소수 자리가
/// 뒤따릅니다.
fn drawn_rests(scene: &RuntimeRenderSnapshot, owner: NodeId, scale: f64) -> Vec<RuntimeSubpixel> {
    let mut rests = vec![RuntimeSubpixel::default()];
    rests.extend(scene.text_place(owner).subpixels(scale));
    rests
}

/// 글과 함께 옮긴, 글을 자르는 범위입니다.
fn moved_clip(clip: CssClip, moved: [f64; 2]) -> CssClip {
    let [across, down] = moved.map(|edge| edge as f32);
    clip.translated(across, down).unwrap_or(clip)
}

/// 글자마다 세로로 옮길 거리입니다.
///
/// Chrome은 글자를 담은 줄이나 인라인 상자의 위쪽 끝을 화면의 픽셀에 맞춘 뒤, 그 안에서 글자가 놓인 자리를
/// 더합니다. `top`은 문단의 위쪽 끝입니다.
fn vertical_shifts(
    input: &Input,
    text: &LayoutTextSnapshot,
    top: f64,
    scale: f64,
) -> Vec<Vec<f32>> {
    // f32로 계산한 좌표의 오차가 반 픽셀을 앞 픽셀로 넘기지 않게 한다.
    const SLACK: f64 = 1.0 / 256.0;
    let layout = &text.layout;
    let has_box = |node: &NodeId| input.boxed_inlines.contains(node);
    let shift = |line: usize, glyph: &TextGlyph| {
        let owners = glyph.sources.first().map(|source| &source.inline_ancestors);
        let owner = owners.and_then(|owners| owners.iter().rev().find(|node| has_box(node)));
        let mut boxes = layout.inline_boxes.iter();
        let parent = boxes.find(|item| Some(&item.node) == owner && item.line_index == line);
        let parent = parent.map_or(layout.lines[line].line_top, |item| item.rect.y);
        let exact = (top + f64::from(parent)) * scale;
        (((exact + 0.5 + SLACK).floor() - exact) / scale) as f32
    };
    let runs = layout.runs.iter();
    runs.map(|run| {
        let glyphs = run.glyphs.iter();
        glyphs.map(|glyph| shift(run.line_index, glyph)).collect()
    })
    .collect()
}

/// 이 글자보다 먼저 그리는 글 사이의 상자의 개수입니다.
fn part_of(layout: &TextLayoutSnapshot, place: inline_paint::GlyphPlace) -> usize {
    let boxes = &layout.placed_boxes;
    boxes.partition_point(|item| item.next_glyph <= place)
}

/// 문단의 글자에 긋는 선을 화면의 픽셀에 맞춰 구합니다. `element`는 문단에 바로 놓인 글을 가진 요소입니다.
fn decoration_rects(
    engine: &mut TextLayoutEngine,
    paragraph: &Paragraph<'_>,
    element: NodeId,
    glyph_shifts: &[Vec<f32>],
    inline_offsets: &BTreeMap<NodeId, [f32; 2]>,
    blocks: &[decorations::Decoration],
    input: &Input,
) -> Result<Vec<inline_paint::PlacedRect>, RuntimeLayoutFailure> {
    let failure = |detail: String| {
        layout_failure(
            "root_html_default_render_text_decoration_failed",
            Some(paragraph.owner.get()),
            Some(detail),
        )
    };
    let (offset, scale) = (paragraph.offset, input.device_scale_factor);
    let decorations = ParagraphDecorations {
        blocks,
        inlines: &input.decorations,
        glyph_shifts,
        inline_offsets,
        crossed_inlines: &input.crossed,
        is_crossed: input.crossed.contains(&element),
    };
    let text = paragraph.text;
    engine
        .decoration_rects(&text.input, &text.layout, decorations, offset, scale)
        .map_err(|error| failure(error.to_string()))?
        .into_iter()
        .map(|item| {
            let rect = item.rect;
            Ok(inline_paint::PlacedRect {
                ink: Default::default(),
                cuts: item.cuts,
                place: item.glyph,
                layer: if item.is_above_text {
                    inline_paint::Layer::LineAboveText
                } else {
                    inline_paint::Layer::LineBelowText
                },
                fill: inline_paint::Fill::Color(
                    CssRect::new(rect.x, rect.y, rect.width, rect.height)
                        .map_err(|error| failure(error.to_string()))?,
                    item.color,
                ),
                part: part_of(&text.layout, item.glyph),
            })
        })
        .collect()
}

/// 화면에 그릴 모양이 있는 글자입니다.
#[derive(Default)]
struct RenderedGlyphs {
    glyphs: Vec<RuntimeGlyphBitmap>,
    colors: Vec<RuntimeSrgbColor>,
    places: Vec<inline_paint::GlyphPlace>,
}

fn render_glyphs(
    owner: NodeId,
    layout: &TextLayoutSnapshot,
    raster: &TextGlyphRasterSnapshot,
    style_colors: &StyleColors,
) -> Result<RenderedGlyphs, RuntimeLayoutFailure> {
    let mut result = RenderedGlyphs::default();
    if raster.paragraph != owner
        || raster.font_registry_revision != layout.font_registry_revision
        || raster.glyphs.len()
            != layout
                .runs
                .iter()
                .map(|run| run.glyphs.len())
                .sum::<usize>()
    {
        return Err(layout_failure(
            "root_html_default_render_raster_revision_mismatch",
            Some(owner.get()),
            None,
        ));
    }
    for glyph in &raster.glyphs {
        let shaped = layout
            .runs
            .get(glyph.run_index)
            .and_then(|run| run.glyphs.get(glyph.glyph_index))
            .ok_or_else(|| {
                layout_failure(
                    "root_html_default_render_glyph_run_missing",
                    Some(owner.get()),
                    None,
                )
            })?;
        if shaped.id != glyph.glyph_id
            || shaped.cluster_text_range != glyph.cluster_text_range
            || shaped.sources != glyph.sources
        {
            return Err(layout_failure(
                "root_html_default_render_glyph_source_mismatch",
                Some(owner.get()),
                None,
            ));
        }
        // 같은 글꼴로 조판한 구간 안에서도 글자마다 색상 소유자가 달라질 수 있다.
        let color = glyph_color(owner, &glyph.sources, style_colors)?;
        let (Some(color), Some(bitmap)) = (color, glyph.bitmap.as_ref()) else {
            continue;
        };
        let rendered = match bitmap.content {
            GlyphBitmapContent::SubpixelMaskRgba8 => {
                return Err(layout_failure(
                    "unsupported_root_html_subpixel_mask",
                    Some(owner.get()),
                    None,
                ));
            }
            GlyphBitmapContent::ColorRgba8 => RuntimeGlyphBitmap::rgba(
                [bitmap.width_px, bitmap.height_px],
                [glyph.origin_x_px, glyph.baseline_y_px],
                [bitmap.left_px, bitmap.top_px],
                std::sync::Arc::clone(&bitmap.pixels),
            ),
            GlyphBitmapContent::AlphaMask => RuntimeGlyphBitmap::new(
                bitmap.width_px,
                bitmap.height_px,
                glyph.origin_x_px,
                glyph.baseline_y_px,
                bitmap.left_px,
                bitmap.top_px,
                std::sync::Arc::clone(&bitmap.pixels),
            ),
        }
        .map_err(|error| {
            layout_failure(
                "root_html_default_render_glyph_invalid",
                Some(owner.get()),
                Some(error.to_string()),
            )
        })?;
        result.glyphs.push(rendered);
        result.colors.push(color);
        result.places.push((glyph.run_index, glyph.glyph_index));
    }
    Ok(result)
}

/// 글자의 색입니다. 숨긴 글자이면 `None`입니다.
fn glyph_color(
    owner: NodeId,
    sources: &[TextSourceRange],
    style_colors: &StyleColors,
) -> Result<Option<RuntimeSrgbColor>, RuntimeLayoutFailure> {
    let mut color = None;
    for source in sources {
        let style_owner = source.inline_ancestors.last().copied().unwrap_or(owner);
        let source_color = style_colors.get(&style_owner).copied().ok_or_else(|| {
            layout_failure(
                "root_html_default_render_run_color_missing",
                Some(style_owner.get()),
                None,
            )
        })?;
        if color.is_some_and(|color| color != source_color) {
            return Err(layout_failure(
                "root_html_default_render_mixed_run_color",
                Some(owner.get()),
                None,
            ));
        }
        color = Some(source_color);
    }
    color.ok_or_else(|| {
        layout_failure(
            "root_html_default_render_run_source_missing",
            Some(owner.get()),
            None,
        )
    })
}

fn validate_layout_text(
    snapshot: &HostDocumentSnapshot,
    node_handles: &BTreeMap<NodeId, HostNodeHandle>,
    owner: NodeId,
    text: &spinon_layout::LayoutTextSnapshot,
    revision: spinon_layout::LayoutInputRevision,
) -> Result<(), RuntimeLayoutFailure> {
    if text.revision != revision
        || text.input.node != owner
        || text.layout.paragraph != owner
        || text.input.sources.is_empty() && !text.layout.text.is_empty()
    {
        return Err(layout_failure(
            "root_html_default_render_text_revision_mismatch",
            Some(owner.get()),
            None,
        ));
    }
    for source in &text.input.sources {
        let handle = node_handles.get(&source.node).copied().ok_or_else(|| {
            layout_failure(
                "root_html_default_render_text_source_missing",
                Some(source.node.get()),
                None,
            )
        })?;
        let Some(node) = snapshot.node(handle) else {
            return Err(layout_failure(
                "root_html_default_render_text_source_missing",
                Some(source.node.get()),
                None,
            ));
        };
        if source.is_line_break && tree::is_line_break(node.kind()) {
            continue;
        }
        let is_placeholder =
            text.input.boxes.contains_key(&source.node) || source.is_empty_element();
        if is_placeholder && matches!(node.kind(), HostNodeKind::Element(_)) {
            continue;
        }
        let HostNodeKind::Text(data) = node.kind() else {
            return Err(layout_failure(
                "root_html_default_render_text_source_mismatch",
                Some(source.node.get()),
                None,
            ));
        };
        let host_text = String::from_utf16(data.code_units()).map_err(|_| {
            layout_failure(
                "root_html_default_render_text_encoding_invalid",
                Some(source.node.get()),
                None,
            )
        })?;
        if host_text != source.text {
            return Err(layout_failure(
                "root_html_default_render_text_source_mismatch",
                Some(source.node.get()),
                None,
            ));
        }
    }
    Ok(())
}
