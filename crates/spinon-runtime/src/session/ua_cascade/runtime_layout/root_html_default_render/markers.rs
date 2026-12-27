use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use spinon_core::{HostDocumentSnapshot, HostNodeHandle, HostNodeKind, NodeId};
use spinon_layout::{
    LayoutOutput, ParagraphInput, ParagraphStyle, TextAlignMode, TextLayoutEngine,
    TextLayoutSnapshot, TextParagraphDirection, TextSource, TextTransformMode, WhiteSpaceMode,
};
use spinon_render::{
    CssRect, RuntimeGlyphBitmap, RuntimeRenderSnapshot, RuntimeRenderText, snap_text_origin,
    snap_to_pixel,
};
use spinon_style::{ComputedElementStyle, ComputedListMarker};
use spinon_style_to_render::RootHtmlOverflowClips;

use super::counters::{number_text, ordinals};
use super::{Input, RuntimeLayoutFailure, layout_failure, text_map::TextMap, unsupported_style};

/// 목록 항목의 바깥에 놓을 표시입니다.
pub(super) struct Source {
    shape: Shape,
    /// 점이면 줄의 높이와 기준선을 잴 빈칸 하나입니다.
    text: String,
    /// 표시가 놓일 줄이 항목 안에 없어서 한 줄만큼 높이를 두어야 합니다.
    needs_line: bool,
}

/// 항목의 글꼴로 조판한 표시입니다. 항목의 내용은 표시가 없을 때와 같은 자리에 놓입니다.
pub(super) struct Marker {
    shape: Shape,
    text: TextLayoutSnapshot,
    needs_line: bool,
}

#[cfg(test)]
impl Source {
    /// Chrome의 접근성 정보와 같은 글입니다.
    pub(super) fn words(&self) -> String {
        match self.shape {
            Shape::Text => self.text.clone(),
            Shape::Disc => "• ".to_owned(),
            Shape::Circle => "◦ ".to_owned(),
            Shape::Square => "■ ".to_owned(),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Text,
    Disc,
    Circle,
    Square,
}

/// 화면에 있는 목록 항목마다 번호를 세어 표시를 정합니다.
pub(super) fn sources(
    snapshot: &HostDocumentSnapshot,
    root: HostNodeHandle,
    styles: &BTreeMap<NodeId, &ComputedElementStyle>,
    handles: &BTreeMap<NodeId, HostNodeHandle>,
    visible: &BTreeSet<NodeId>,
) -> Result<BTreeMap<NodeId, Source>, RuntimeLayoutFailure> {
    let item_of = |node: NodeId| styles.get(&node).and_then(|style| style.list_item.as_ref());
    let values = ordinals(
        snapshot,
        root,
        |node| item_of(node).is_some(),
        |node| !visible.contains(&node),
    );
    let mut sources = BTreeMap::new();
    for (node, value) in values {
        let Some(item) = item_of(node) else {
            continue;
        };
        if item.has_image {
            return Err(unsupported_style(node, "list-style-image", "이미지"));
        }
        let (shape, text) = match &item.marker {
            ComputedListMarker::None => continue,
            ComputedListMarker::Text(text) if text.is_empty() => continue,
            ComputedListMarker::Text(text) => (Shape::Text, text.clone()),
            ComputedListMarker::Symbols => {
                return Err(unsupported_style(node, "list-style-type", "symbols()"));
            }
            ComputedListMarker::Named(name) => match name.as_str() {
                "disc" => (Shape::Disc, " ".to_owned()),
                "circle" => (Shape::Circle, " ".to_owned()),
                "square" => (Shape::Square, " ".to_owned()),
                name => {
                    let text = number_text(name, value);
                    let text =
                        text.ok_or_else(|| unsupported_style(node, "list-style-type", name))?;
                    (Shape::Text, text)
                }
            },
        };
        if item.is_inside {
            return Err(unsupported_style(node, "list-style-position", "inside"));
        }
        sources.insert(
            node,
            Source {
                shape,
                text,
                needs_line: !has_line(snapshot, handles[&node], visible),
            },
        );
    }
    Ok(sources)
}

fn has_line(
    snapshot: &HostDocumentSnapshot,
    item: HostNodeHandle,
    visible: &BTreeSet<NodeId>,
) -> bool {
    let mut pending = vec![item];
    while let Some(handle) = pending.pop() {
        match snapshot.node(handle).map(|node| node.kind()) {
            Some(HostNodeKind::Text(text)) if !text.is_only_collapsible_html_whitespace() => {
                return true;
            }
            Some(HostNodeKind::Element(element)) if visible.contains(&handle.id()) => {
                if matches!(element.local_name(), "br" | "img") {
                    return true;
                }
                pending.extend(snapshot.children(handle).into_iter().flatten());
            }
            _ => {}
        }
    }
    false
}

/// 항목의 글꼴과 줄 높이로 표시를 조판합니다.
pub(super) fn layout(
    sources: &BTreeMap<NodeId, Source>,
    paragraph_styles: &BTreeMap<NodeId, ParagraphStyle>,
    engine: &mut TextLayoutEngine,
) -> Result<BTreeMap<NodeId, Marker>, RuntimeLayoutFailure> {
    let mut markers = BTreeMap::new();
    for (&node, source) in sources {
        let Some(paragraph) = paragraph_styles.get(&node) else {
            continue;
        };
        markers.insert(
            node,
            Marker {
                shape: source.shape,
                text: layout_line(node, &source.text, paragraph, engine)?,
                needs_line: source.needs_line,
            },
        );
    }
    Ok(markers)
}

/// 문서에 없는 짧은 글을 요소의 글꼴로 한 줄에 조판합니다. 너비는 글자를 꼭 채웁니다.
pub(super) fn layout_line(
    node: NodeId,
    text: &str,
    paragraph: &ParagraphStyle,
    engine: &mut TextLayoutEngine,
) -> Result<TextLayoutSnapshot, RuntimeLayoutFailure> {
    let input = ParagraphInput {
        node,
        sources: vec![TextSource {
            node,
            inline_ancestors: Vec::new(),
            text: text.to_owned(),
            is_line_break: false,
        }],
        style: ParagraphStyle {
            white_space: WhiteSpaceMode::Pre,
            text_align: TextAlignMode::Start,
            max_lines: None,
            text_indent: 0.0,
            text_indent_percent: 0.0,
            text_transform: TextTransformMode::None,
            ..paragraph.clone()
        },
        boxes: Default::default(),
        vertical_aligns: Default::default(),
        inline_styles: BTreeMap::new(),
        inline_run_styles: BTreeMap::new(),
    };
    let mut layout = |width: f32| {
        engine.layout_paragraph(&input, width).map_err(|error| {
            layout_failure(
                "root_html_default_render_marker_failed",
                Some(node.get()),
                Some(error.to_string()),
            )
        })
    };
    let width = line_advance(&layout(f32::MAX / 4.0)?);
    layout(width)
}

fn line_advance(text: &TextLayoutSnapshot) -> f32 {
    text.lines.first().map_or(0.0, |line| line.advance)
}

/// 표시가 놓일 줄이 없는 항목마다 비워 둘 높이입니다.
pub(super) fn line_struts(markers: &BTreeMap<NodeId, Marker>) -> BTreeMap<NodeId, f32> {
    let empty = markers.iter().filter(|(_, marker)| marker.needs_line);
    empty
        .filter_map(|(node, marker)| Some((*node, marker.text.lines.first()?.line_height)))
        .collect()
}

/// 배치가 끝난 항목 옆에 표시를 놓습니다.
pub(super) fn render(
    snapshot: &HostDocumentSnapshot,
    input: &Input,
    output: &LayoutOutput,
    clips: &RootHtmlOverflowClips,
    scene: &RuntimeRenderSnapshot,
) -> Result<BTreeMap<NodeId, RuntimeRenderText>, RuntimeLayoutFailure> {
    let mut texts = BTreeMap::new();
    let scale = f64::from(input.device_scale_factor);
    let places = input.markers.iter().flat_map(|(node, marker)| {
        let rests = super::drawn_rests(scene, *node, scale).into_iter();
        rests.map(move |rest| (*node, marker, rest))
    });
    for (node, marker, stuck) in places {
        let Some(color) = input.style_colors[&node] else {
            continue;
        };
        let failure = |detail: String| {
            layout_failure(
                "root_html_default_render_marker_failed",
                Some(node.get()),
                Some(detail),
            )
        };
        let (Some(frame), Some(edges)) =
            (output.frames.get(&node), output.used_box_edges.get(&node))
        else {
            return Err(failure("항목을 배치하지 않았습니다".to_owned()));
        };
        let Some(line) = marker.text.lines.first() else {
            continue;
        };
        let (moved, map) = scene.text_place(node).still(stuck, scale);
        let [across, down] = moved;
        let baseline = first_baseline(snapshot, input.node_handles[&node], output)
            .unwrap_or(frame.y + edges.border.top + edges.padding.top + line.baseline);
        let baseline = baseline + down;
        let is_rtl = marker.text.direction == TextParagraphDirection::Rtl;
        let edge = match is_rtl {
            true => frame.x + frame.width + across,
            false => frame.x + across,
        };
        let top = baseline - line.baseline;
        let (origin, area, glyphs) = if marker.shape == Shape::Text {
            let width = line.advance;
            let left = if is_rtl { edge } else { edge - width };
            let origin = [left, top].map(|edge| snap_text_origin(f64::from(edge), scale) as f32);
            let mut text = marker.text.clone();
            for run in &mut text.runs {
                run.baseline += top - origin[1];
                for glyph in &mut run.glyphs {
                    glyph.x += left - origin[0];
                    glyph.y += top - origin[1];
                }
            }
            let map = map.map(|map| TextMap::new(map, origin, input.device_scale_factor));
            let raster_scale = match &map {
                Some(map) => map.apply(&mut text),
                None => input.device_scale_factor,
            };
            if raster_scale == 0.0 {
                continue;
            }
            let turn = map.as_ref().and_then(TextMap::glyph_turn);
            let raster = input
                .engine
                .rasterize_some_glyphs(&text, raster_scale, turn, |_| true)
                .map_err(|error| failure(error.to_string()))?;
            let rendered = super::render_glyphs(node, &text, &raster, &input.style_colors)?;
            (origin, [left, width], rendered.glyphs)
        } else {
            let ascent = marker
                .text
                .runs
                .first()
                .map_or(0.0, |run| f64::from(run.font_metrics.ascent) * scale);
            let edge = snap_to_pixel(f64::from(edge) * scale);
            let baseline = snap_to_pixel(f64::from(baseline) * scale);
            let symbol = Symbol::new(ascent.round() as i32, edge, baseline, is_rtl);
            let area = [symbol.area[0], symbol.area[1]].map(|px| (f64::from(px) / scale) as f32);
            let map = map.map(|map| TextMap::new(map, [0.0; 2], input.device_scale_factor));
            if map.as_ref().is_some_and(|map| map.growth() == 0.0) {
                continue;
            }
            let glyph = symbol.glyph(marker.shape, map.as_ref());
            let glyph = glyph.map_err(|error| failure(error.to_string()))?;
            ([0.0; 2], area, vec![glyph])
        };
        if glyphs.is_empty() {
            continue;
        }
        let colors = vec![color; glyphs.len()];
        let area = CssRect::new(
            area[0] - origin[0],
            top - origin[1],
            area[1],
            line.line_height,
        );
        let text = RuntimeRenderText::new_with_glyph_colors(
            node,
            scene.key(),
            origin[0],
            origin[1],
            input.device_scale_factor,
            color,
            colors,
            super::moved_clip(
                clips.contents(node),
                if map.is_some() {
                    [0.0; 2]
                } else {
                    moved.map(f64::from)
                },
            ),
            glyphs,
        )
        .map(|text| text.with_rounded_clip(clips.rounded_contents(node)))
        .map_err(|error| failure(error.to_string()))?
        .with_hit_areas(area.into_iter().map(|area| (area, node)).collect());
        // 번호는 글이라서 바깥 요소의 배경을 드러낸다. 점은 드러내지 않는다.
        let text = if marker.shape == Shape::Text {
            let owners = input
                .clip_text
                .around(snapshot, &input.node_handles, node)?;
            let glyphs = text.glyphs().iter().map(|_| owners.clone());
            let inks = super::clip_text::inks(glyphs, []);
            text.with_inks(inks)
        } else {
            text
        };
        if stuck.is_zero() {
            texts.insert(node, text);
        } else if let Some(drawn) = texts.get_mut(&node) {
            // 원래 자리의 표시를 먼저 그렸다.
            drawn.add_drawn_at(stuck, text);
        }
    }
    Ok(texts)
}

/// 항목에서 처음 놓인 줄의 기준선입니다. 표시는 이 줄에 맞춥니다.
fn first_baseline(
    snapshot: &HostDocumentSnapshot,
    handle: HostNodeHandle,
    output: &LayoutOutput,
) -> Option<f32> {
    let id = handle.id();
    let frame = output.frames.get(&id)?;
    let line = |text: &TextLayoutSnapshot| text.lines.first().map(|line| line.baseline);
    let own = output.text_layouts.get(&id).and_then(|text| {
        let edges = output.used_box_edges.get(&id)?;
        Some(frame.y + edges.border.top + edges.padding.top + line(&text.layout)?)
    });
    let segments = output.text_flow_layouts.get(&id).into_iter().flatten();
    let segments = segments
        .filter_map(|segment| Some(frame.y + segment.frame.y + line(&segment.snapshot.layout)?));
    let children = snapshot.children(handle).into_iter().flatten();
    let children = children.filter_map(|child| first_baseline(snapshot, child, output));
    // 블록은 위에서 아래로 놓이므로 가장 위에 있는 줄이 첫 줄이다.
    own.into_iter()
        .chain(segments)
        .chain(children)
        .min_by(f32::total_cmp)
}

/// 기기의 픽셀로 잰 점의 자리입니다. Chrome처럼 글꼴의 ascent에서 정수로 구합니다.
struct Symbol {
    /// 점의 왼쪽과 위 끝, 지름
    left: i32,
    top: i32,
    size: i32,
    baseline: i32,
    /// 입력을 받는 표시 상자의 왼쪽 끝과 너비
    area: [i32; 2],
}

impl Symbol {
    /// `edge`는 항목의 테두리 상자에서 줄이 시작하는 쪽의 끝입니다.
    fn new(ascent: i32, edge: i32, baseline: i32, is_rtl: bool) -> Self {
        /// 점과 항목 사이에 두는 거리. 화면의 배율과 관계없이 픽셀로 정해져 있다.
        const PADDING: i32 = 7;
        let offset = ascent * 2 / 3;
        let size = (offset + 1) / 2;
        let width = size + 2;
        let distance = offset + PADDING + 1;
        let left = if is_rtl {
            edge + distance - width
        } else {
            edge - distance
        };
        Self {
            left: left + 1,
            top: baseline - ascent + 3 * (ascent - offset) / 2,
            size,
            baseline,
            area: [left, width],
        }
    }

    /// `map`이 있으면 픽셀에 맞춘 점을 옮긴 자리에서 다시 그립니다.
    fn glyph(
        &self,
        shape: Shape,
        map: Option<&TextMap>,
    ) -> Result<RuntimeGlyphBitmap, spinon_render::RuntimeRenderError> {
        let growth = map.map_or(1.0, TextMap::growth);
        let place = |px: [i32; 2]| {
            let px = px.map(f64::from);
            map.map_or(px, |map| map.point(px))
        };
        // 원의 선은 지름의 안팎으로 반 픽셀씩 걸친다.
        let half_line = if shape == Shape::Circle {
            growth / 2.0
        } else {
            0.0
        };
        let radius = f64::from(self.size) * growth / 2.0;
        let half = f64::from(self.size) / 2.0;
        let center = [self.left, self.top].map(|edge| f64::from(edge) + half);
        let center = map.map_or(center, |map| map.point(center));
        // 원의 선까지 담는 사각형
        let around = half + half_line / growth;
        let around = [
            f64::from(self.left) + half - around,
            f64::from(self.top) + half - around,
            f64::from(self.left) + half + around,
            f64::from(self.top) + half + around,
        ];
        let around = map.map_or(around, |map| map.edges(around));
        let first = [around[0], around[1]].map(|edge| edge.floor() as i32);
        let last = [around[2], around[3]].map(|edge| edge.ceil() as i32);
        let [width, height] = [0, 1].map(|axis| (last[axis] - first[axis]).max(1));
        let is_inside = |x: f64, y: f64| match shape {
            Shape::Circle => (x.hypot(y) - radius).abs() <= half_line,
            Shape::Disc => x.hypot(y) <= radius,
            _ => x.abs().max(y.abs()) <= radius,
        };
        const STEPS: i32 = 16;
        let pixels: Vec<u8> = (0..width * height)
            .map(|index| {
                let covered = (0..STEPS * STEPS).filter(|step| {
                    let at = |axis: usize, pixel: i32, step: i32| {
                        let inside = (f64::from(step) + 0.5) / f64::from(STEPS);
                        f64::from(first[axis] + pixel) + inside - center[axis]
                    };
                    let from_center = [
                        at(0, index % width, step % STEPS),
                        at(1, index / width, step / STEPS),
                    ];
                    let [x, y] = map.map_or(from_center, |map| map.untwisted(from_center));
                    is_inside(x, y)
                });
                (covered.count() as f64 * 255.0 / f64::from(STEPS * STEPS)).round() as u8
            })
            .collect();
        let baseline = place([0, self.baseline])[1].round() as i32;
        RuntimeGlyphBitmap::new(
            width as u32,
            height as u32,
            first[0],
            baseline,
            0,
            first[1] - baseline,
            Arc::from(pixels),
        )
    }
}
