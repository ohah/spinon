use std::collections::BTreeMap;

use spinon_core::{HostDocumentSnapshot, HostNodeHandle, HostNodeKind, NodeId};
use spinon_layout::{
    GlyphBitmapContent, InlineRunStyle, LayoutFrame, LayoutTextSnapshot, ParagraphStyle,
    TextGlyphRasterSnapshot, TextLayoutEngine, TextLayoutSnapshot, TextSourceRange,
};
use spinon_render::{
    CssRect, RuntimeGlyphBitmap, RuntimeRenderSnapshot, RuntimeRenderText, RuntimeSrgbColor,
};
use spinon_style::ComputedStyleSnapshot;

use super::{RuntimeLayoutFailure, layout_failure, root_html_contents};

#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
#[path = "root_html_default_render/fixture.rs"]
mod fixture;
#[cfg(test)]
#[path = "root_html_default_render/flex_tests.rs"]
mod flex_tests;
#[path = "root_html_default_render/images.rs"]
mod images;
#[path = "root_html_default_render/style.rs"]
mod style;
#[path = "root_html_default_render/tree.rs"]
mod tree;

#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
pub(super) use self::fixture::{
    prepare_text_owner as prepare_fixture_text_owner,
    prepare_text_owners as prepare_fixture_text_owners,
};

use self::style::{
    inline_run_style, paragraph_style, property, root_html_grid_text_paragraph_style,
    runtime_text_color, unsupported_style, validate_frame,
};
use self::tree::{collect_handles, validate_root, validate_visible_tree};

pub(super) struct Input {
    images: Option<images::InlineImages>,
    pub(super) paragraph_styles: BTreeMap<NodeId, ParagraphStyle>,
    pub(super) inline_run_styles: BTreeMap<NodeId, InlineRunStyle>,
    pub(super) engine: TextLayoutEngine,
    style_colors: BTreeMap<NodeId, RuntimeSrgbColor>,
    text_style_owners: BTreeMap<NodeId, NodeId>,
    node_handles: BTreeMap<NodeId, HostNodeHandle>,
    device_scale_factor: f32,
}

impl Input {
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
            text_engine: &self.engine,
            intrinsic_sizes,
        })
    }

    pub(super) fn anonymous_grid_text_nodes(&self) -> std::collections::BTreeSet<NodeId> {
        self.text_style_owners.keys().copied().collect()
    }
}

/// 한 번에 그리는 문단입니다. 블록과 섞인 글자는 블록 앞뒤가 서로 다른 문단입니다.
struct Paragraph<'a> {
    /// 그리기 순서에서 문단의 자리를 가리키는 노드
    step: NodeId,
    owner: NodeId,
    origin: [f32; 2],
    offset: [f32; 2],
    text: &'a LayoutTextSnapshot,
}

pub(super) fn prepare(
    snapshot: &HostDocumentSnapshot,
    root: HostNodeHandle,
    styles: &ComputedStyleSnapshot,
    image_cache: &mut spinon_image::InlinePngCache,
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
    let (visible_elements, anonymous_grid_text) =
        validate_visible_tree(snapshot, root, &style_by_node)?;

    let images = images::InlineImages::prepare(
        snapshot,
        &node_handles,
        &visible_elements,
        &style_by_node,
        image_cache,
    )?;
    let mut paragraph_styles = BTreeMap::new();
    let mut inline_run_styles = BTreeMap::new();
    let mut style_colors = BTreeMap::new();
    let mut text_style_owners = BTreeMap::new();
    for style in styles.elements.iter() {
        if !visible_elements.contains(&style.node_id) {
            continue;
        }
        let display = property(style, "display")?;
        let color = runtime_text_color(style)?;
        style_colors.insert(style.node_id, color);
        match display {
            "block"
                if images.as_ref().is_some_and(|images| {
                    images.resources.images().contains_key(&style.node_id)
                }) => {}
            "block" => {
                paragraph_styles.insert(style.node_id, paragraph_style(style)?);
            }
            "inline" => {
                if style.layout_border != Default::default() {
                    return Err(unsupported_style(style.node_id, "border", "inline"));
                }
                inline_run_styles.insert(style.node_id, inline_run_style(style)?);
            }
            "flex" => {
                let handle = node_handles[&style.node_id];
                if snapshot.children(handle).into_iter().flatten().any(|child| {
                    matches!(snapshot.node(child).map(|node| node.kind()), Some(HostNodeKind::Text(text)) if !text.is_only_collapsible_html_whitespace())
                }) {
                    paragraph_styles.insert(style.node_id, paragraph_style(style)?);
                }
            }
            "grid" => {
                if let Some(source) = anonymous_grid_text.get(&style.node_id) {
                    paragraph_styles
                        .insert(style.node_id, root_html_grid_text_paragraph_style(style)?);
                    let color = style_colors[&style.node_id];
                    if style_colors.insert(source.anchor, color).is_some()
                        || text_style_owners
                            .insert(source.anchor, style.node_id)
                            .is_some()
                    {
                        return Err(layout_failure(
                            "duplicate_root_html_default_render_text_owner",
                            Some(source.anchor.get()),
                            None,
                        ));
                    }
                }
            }
            _ => {
                return Err(unsupported_style(style.node_id, "display", display));
            }
        }
    }

    Ok(Input {
        images,
        paragraph_styles,
        inline_run_styles,
        engine: TextLayoutEngine::new_for_runtime(),
        style_colors,
        text_style_owners,
        node_handles,
        device_scale_factor: styles.viewport.device_scale_factor,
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
    for item in scene.boxes() {
        if let Some(parent) = item.anonymous_text_owner() {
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
        // 직접 배치한 문단은 콘텐츠 원점에서 시작한다.
        let (owner, x, y) = match input.text_style_owners.get(&node) {
            Some(&owner) => (owner, frame.x, frame.y),
            None => {
                let edges = output.layout.used_box_edges.get(&node).ok_or_else(|| {
                    layout_failure(
                        "root_html_default_render_owner_edges_missing",
                        Some(node.get()),
                        None,
                    )
                })?;
                (
                    node,
                    frame.x + edges.border.left + edges.padding.left,
                    frame.y + edges.border.top + edges.padding.top,
                )
            }
        };
        paragraphs.push(Paragraph {
            step: owner,
            owner,
            origin: [x, y],
            offset: [0., 0.],
            text,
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
                text,
            });
        }
    }

    let mut texts = BTreeMap::new();
    for paragraph in paragraphs {
        let Paragraph { owner, text, .. } = paragraph;
        let fallback_color = style_colors.get(&owner).copied().ok_or_else(|| {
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
        let [offset_x, offset_y] = paragraph.offset;
        let mut raster_input = text.layout.clone();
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
        let raster = input
            .engine
            .rasterize_glyphs(&raster_input, input.device_scale_factor)
            .map_err(|error| {
                layout_failure(
                    "root_html_default_render_raster_failed",
                    Some(owner.get()),
                    Some(error.to_string()),
                )
            })?;
        let (glyphs, colors) = render_glyphs(source, &raster_input, &raster, &style_colors)?;
        if glyphs.is_empty() {
            continue;
        }
        let rendered = RuntimeRenderText::new_with_glyph_colors(
            owner,
            expected_key,
            paragraph.origin[0],
            paragraph.origin[1],
            input.device_scale_factor,
            fallback_color,
            colors,
            clips.contents(owner),
            glyphs,
        )
        .map_err(|error| {
            layout_failure(
                "root_html_default_render_text_snapshot_failed",
                Some(owner.get()),
                Some(error.to_string()),
            )
        })?
        .with_hit_areas(hit_areas(&raster_input));
        if texts.insert(paragraph.step, rendered).is_some() {
            return Err(layout_failure(
                "duplicate_root_html_default_render_text_owner",
                Some(owner.get()),
                None,
            ));
        }
    }
    if let Some(images) = &input.images {
        scene = images.attach(snapshot, output, scene)?;
    }
    root_html_contents::attach(snapshot, root, output, &clips, scene, texts)
}

/// 글꼴의 ascent와 descent가 차지하는 구간마다 입력 영역을 만듭니다.
/// Chrome처럼 줄 높이에 더해진 여백과 줄 끝에서 접힌 공백은 제외합니다.
fn hit_areas(layout: &TextLayoutSnapshot) -> Vec<CssRect> {
    let start_of = |line: usize| {
        let runs = layout.runs.iter().filter(|run| run.line_index == line);
        let glyphs = runs.flat_map(|run| &run.glyphs);
        glyphs.map(|glyph| glyph.x).fold(f32::INFINITY, f32::min)
    };
    let areas = layout.runs.iter().filter_map(|run| {
        let left = run.glyphs.iter().map(|glyph| glyph.x);
        let right = run.glyphs.iter().map(|glyph| glyph.x + glyph.advance);
        let left = left.fold(f32::INFINITY, f32::min);
        let visible = start_of(run.line_index) + layout.lines.get(run.line_index)?.advance;
        let width = right.fold(f32::NEG_INFINITY, f32::max).min(visible) - left;
        let (ascent, descent) = (run.font_metrics.ascent, run.font_metrics.descent);
        let (ascent, descent) = (ascent.round(), descent.round());
        CssRect::new(left, run.baseline - ascent, width, ascent + descent).ok()
    });
    areas.collect()
}

type RenderedGlyphs = (Vec<RuntimeGlyphBitmap>, Vec<RuntimeSrgbColor>);

fn render_glyphs(
    owner: NodeId,
    layout: &TextLayoutSnapshot,
    raster: &TextGlyphRasterSnapshot,
    style_colors: &BTreeMap<NodeId, RuntimeSrgbColor>,
) -> Result<RenderedGlyphs, RuntimeLayoutFailure> {
    let (mut glyphs, mut colors) = (Vec::new(), Vec::new());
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
        let Some(bitmap) = glyph.bitmap.as_ref() else {
            continue;
        };
        if bitmap.content != GlyphBitmapContent::AlphaMask {
            return Err(layout_failure(
                "unsupported_root_html_color_glyph",
                Some(owner.get()),
                None,
            ));
        }
        let rendered = RuntimeGlyphBitmap::new(
            bitmap.width_px,
            bitmap.height_px,
            glyph.origin_x_px,
            glyph.baseline_y_px,
            bitmap.left_px,
            bitmap.top_px,
            std::sync::Arc::clone(&bitmap.pixels),
        )
        .map_err(|error| {
            layout_failure(
                "root_html_default_render_glyph_invalid",
                Some(owner.get()),
                Some(error.to_string()),
            )
        })?;
        glyphs.push(rendered);
        colors.push(color);
    }
    Ok((glyphs, colors))
}

fn glyph_color(
    owner: NodeId,
    sources: &[TextSourceRange],
    style_colors: &BTreeMap<NodeId, RuntimeSrgbColor>,
) -> Result<RuntimeSrgbColor, RuntimeLayoutFailure> {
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
