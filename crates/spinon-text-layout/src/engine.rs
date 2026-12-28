use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use parley::{
    FontContext, InlineBoxKind, LayoutContext,
    layout::{Alignment, AlignmentOptions, PositionedLayoutItem},
    style::{
        FontFamilyName, FontStyle as ParleyFontStyle, FontWeight, StyleProperty, WhiteSpaceCollapse,
    },
};
use spinon_core::NodeId;

mod align;
mod break_lines;
pub(crate) mod decorations;
mod device_pixels;
mod emoji;
mod fonts;
mod glyphs;
mod inline_boxes;
mod intrinsic;
mod letter_spacing;
mod line_breaks;
mod line_marks;
mod raster;
mod run_styles;
mod vertical_align;

use glyphs::{StyledGlyphs, positioned_glyphs_with_sources};
use letter_spacing::visible_line_advance;

use crate::{
    FontMetricsSnapshot, FontRegistryRevision, InlineBoxFragment, InlineFragment, ParagraphInput,
    PlacedParagraphBox, TextGlyph, TextLayoutError, TextLayoutSnapshot, TextLine, TextNodeFragment,
    TextRect, TextRun, WhiteSpaceMode,
    normalize::{NormalizedText, overlapping_sources, positioned_sources},
    snapshot::FontRegistryToken,
};

use intrinsic::BuiltParleyLayout;

pub struct TextLayoutEngine {
    font_context: FontContext,
    system_fonts: bool,
    layout_context: LayoutContext,
    font_registry_revision: FontRegistryRevision,
    font_registry_token: FontRegistryToken,
    /// 글을 그릴 화면의 배율
    device_scale_factor: f32,
}

impl Clone for TextLayoutEngine {
    fn clone(&self) -> Self {
        Self {
            font_context: self.font_context.clone(),
            system_fonts: self.system_fonts,
            layout_context: LayoutContext::new(),
            font_registry_revision: self.font_registry_revision,
            font_registry_token: self.font_registry_token.clone(),
            device_scale_factor: self.device_scale_factor,
        }
    }
}

impl TextLayoutEngine {
    #[cfg(test)]
    fn layout_paragraph_with_test_baseline_marker(
        &mut self,
        input: &ParagraphInput,
        available_width: f32,
        index: usize,
        marker_node: NodeId,
    ) -> Result<TextLayoutSnapshot, TextLayoutError> {
        let marker = parley::InlineBox {
            id: u64::MAX,
            kind: InlineBoxKind::InFlow,
            index,
            width: 1.0,
            height: 0.0,
            baseline: Some(0.0),
            vertical_align: parley::VerticalAlign::BASELINE,
        };
        let boundary = inline_boxes::InlineBoundary {
            mark: None,
            is_space: false,
            owners: vec![marker_node],
            width: marker.width,
            text_index: index,
            is_start: true,
            group_width: None,
            breaks_before: false,
            before_collapsible: false,
            follows_space: false,
            leads_with_space: false,
            before_dropped: false,
            after_unwrapped: false,
            before_break: false,
            strut: (0.0, 0.0),
            after_break: false,
            placed: None,
            empty_element: None,
            kind: InlineBoxKind::InFlow,
        };
        self.layout_paragraph_with_inline_items(input, available_width, vec![(marker, boundary)])
    }

    fn layout_paragraph_with_inline_items(
        &mut self,
        input: &ParagraphInput,
        available_width: f32,
        additional_inline_items: Vec<(parley::InlineBox, inline_boxes::InlineBoundary)>,
    ) -> Result<TextLayoutSnapshot, TextLayoutError> {
        if !available_width.is_finite() || available_width < 0.0 {
            return Err(TextLayoutError::InvalidWidth);
        }
        let available_width = if available_width == 0.0 {
            0.0
        } else {
            available_width
        };
        let BuiltParleyLayout {
            normalized,
            mut inline_boundaries,
            mut inline_ranges,
            mut layout,
        } = self.build_parley_layout(
            input,
            additional_inline_items,
            line_breaks::BreakPurpose::Lines,
        )?;
        let indent = intrinsic::set_text_indent(&mut layout, &input.style, available_width);
        let letter_spacing = input.style.suppressed_letter_spacing();
        if normalized.text.is_empty() {
            return Ok(TextLayoutSnapshot {
                paragraph: input.node,
                font_registry_revision: self.font_registry_revision,
                font_registry_token: self.font_registry_token.clone(),
                available_width,
                direction: input.style.direction,
                line_break: input.style.line_break,
                overflow_wrap: input.style.overflow_wrap,
                text_transform: input.style.text_transform,
                ligatures: input.style.ligatures,
                max_lines: input.style.max_lines,
                width: 0.0,
                height: 0.0,
                text: normalized.text,
                sources: normalized.sources,
                lines: Vec::new(),
                runs: Vec::new(),
                inline_fragments: Vec::new(),
                inline_boxes: Vec::new(),
                placed_boxes: Vec::new(),
                text_fragments: Vec::new(),
            });
        }
        let line_break_width = available_width + letter_spacing;
        if !line_break_width.is_finite() {
            return Err(TextLayoutError::InvalidWidth);
        }
        // Blink는 줄에 들어가는지 판단할 때만 1/64 CSS px 여유를 둡니다.
        // 실제 상자 너비와 문단 측정 캐시 키에는 이 값을 더하지 않습니다.
        let line_break_width = line_break_width.max(0.0) + 1.0 / 64.0;
        let break_width = match input.style.white_space {
            crate::WhiteSpaceMode::PreWithTabSize(_) => None,
            // 줄을 나누지 않는 문단에서는 여백이 넘쳐도 요소를 옮기지 않는다.
            crate::WhiteSpaceMode::NoWrap | crate::WhiteSpaceMode::Pre
                if !inline_boundaries.is_empty() && !normalized.wrapping.is_mixed() =>
            {
                None
            }
            _ => Some(line_break_width),
        };
        let owner_metrics = self.owner_metrics(input, &inline_ranges);
        for boundary in inline_boundaries.values_mut() {
            if !boundary.follows_space {
                continue;
            }
            let owner = boundary.owners.last();
            let mut ranges = inline_ranges.iter().zip(&owner_metrics);
            let range = ranges.find(|(range, _)| Some(&range.node) == owner);
            if let Some((range, &(ascent, descent))) = range {
                let style = run_styles::owner_run_style(input, range.owners());
                let above = run_styles::run_box_ascent(&style, ascent, descent);
                let height = if style.line_height_is_normal {
                    ascent + descent
                } else {
                    style.line_height
                };
                boundary.strut = (above, height - above);
            }
        }
        let aligned = self.aligned_paragraph(input, &normalized, &inline_ranges)?;
        let starts = break_lines::break_lines(&mut layout, &inline_boundaries, break_width, indent);
        for range in &mut inline_ranges {
            range.detached_start = starts.on_previous_line.contains(&range.node);
            range.moved_start = starts.on_next_line.contains(&range.node);
        }
        if normalized.wrapping.is_mixed() {
            // 새 줄의 처음에서 사라지는 공백에서 시작한 요소는 여백이 없어도 다음 줄에서 시작한다.
            let ends: BTreeSet<_> = layout.lines().map(|line| line.text_range().end).collect();
            for range in &mut inline_ranges {
                let (start, len) = (range.text.start, range.text.len());
                range.moved_start |=
                    len > 1 && ends.contains(&(start + 1)) && normalized.is_dropped_space(start);
            }
        }
        if input.style.hyphens == Some(crate::HyphensMode::Auto)
            && has_overwide_auto_hyphenated_line(
                &layout,
                &normalized.text,
                input.style.font_size,
                letter_spacing,
                line_break_width,
            )
        {
            // Parley treats U+00AD as zero-width while selecting a line. Reflow with room for
            // the fixed profile's visible U+2010 only when the initial choice would overflow.
            layout.break_all_lines(Some((line_break_width - input.style.font_size).max(0.0)));
        }
        // 줄바꿈에 쓴 너비에는 여유가 들어 있다. 줄을 놓는 자리는 실제 상자 너비로 구한다.
        layout.align(Alignment::Left, AlignmentOptions::default());
        let alignment = align::Alignment {
            align: input.style.text_align,
            normalized: &normalized,
            rtl: layout.is_rtl(),
            available_width,
        };
        let trailing_empty_line = trailing_empty_line_height(&layout, &normalized.text);
        let layout_height = layout.height() - trailing_empty_line.unwrap_or(0.0);
        if !layout_height.is_finite() || layout_height < 0.0 {
            return Err(TextLayoutError::InvalidGlyphLayout(input.node));
        }

        let mut lines = Vec::new();
        let mut runs = Vec::new();
        let mut fragments = BTreeMap::<(NodeId, usize), TextRect>::new();
        let mut inline_boxes = Vec::new();
        let mut placed_boxes = Vec::<PlacedParagraphBox>::new();
        let box_nodes: BTreeMap<_, _> = normalized
            .sources
            .iter()
            .filter(|source| input.boxes.contains_key(&source.node))
            .map(|source| (source.paragraph_utf8.start, source.node))
            .collect();
        // 글이 없는 요소의 자리와 그 요소
        let empty_owners: BTreeMap<_, _> = normalized
            .sources
            .iter()
            .filter(|source| normalized.empties.contains(&source.paragraph_utf8.start))
            .filter(|source| !source.paragraph_utf8.is_empty())
            .filter_map(|source| {
                let owner = source.inline_ancestors.last()?;
                Some((source.paragraph_utf8.start, *owner))
            })
            .collect();
        let mut text_fragments = Vec::new();
        let line_count = layout.lines().len() - usize::from(trailing_empty_line.is_some());
        let mut next_line_top = 0.0_f64;
        for (line_index, line) in layout.lines().take(line_count).enumerate() {
            let metrics = line.metrics();
            // Parley는 줄이 시작하는 자리를 정수로 맞춘다. CSS의 줄은 높이의 소수점까지 쌓인다.
            let line_top = next_line_top as f32;
            let line_shift = line_top - metrics.block_min_coord;
            let text_range = line.text_range();
            let line_ends_with_soft_hyphen = valid_text_range(&text_range, &normalized.text)
                && normalized.text[..text_range.end].ends_with('\u{00ad}');
            let discretionary_hyphen_advance = if matches!(
                input.style.hyphens,
                Some(crate::HyphensMode::Manual | crate::HyphensMode::Auto)
            ) && line_index + 1 < line_count
                && line_ends_with_soft_hyphen
            {
                // Parley 0.12 retains the SHY break but reports zero advance for it. The fixed
                // C11.4 Ahem profile gives the inserted U+2010 one em of advance.
                input.style.font_size
            } else {
                0.0
            };
            // 음수 간격이 글자보다 넓으면 줄의 너비는 0이다.
            let visible_line_advance = (visible_line_advance(metrics, letter_spacing)
                + discretionary_hyphen_advance)
                .max(0.0);
            if !valid_text_range(&text_range, &normalized.text)
                || ![
                    metrics.advance,
                    metrics.indent,
                    metrics.hanging_advance,
                    metrics.block_min_coord,
                    metrics.line_height,
                    metrics.baseline,
                    visible_line_advance,
                ]
                .iter()
                .all(|value| value.is_finite())
                || metrics.line_height < 0.0
            {
                return Err(TextLayoutError::InvalidGlyphLayout(input.node));
            }
            let soft_wrapped =
                line_index + 1 < line_count && !normalized.text[..text_range.end].ends_with('\n');
            let placed = align::PlacedLine::new(
                &line,
                &alignment,
                soft_wrapped,
                visible_line_advance,
                &inline_ranges,
            )
            .filter(|line| line.visible_x.is_finite() && line.visible_width.is_finite())
            .ok_or(TextLayoutError::InvalidGlyphLayout(input.node))?;
            let (visible_x, visible_width) = (placed.visible_x, placed.visible_width);
            let (text_start, text_end) = (text_range.start, text_range.end);
            let aligned_line = aligned.as_ref().map(|paragraph| {
                // 첫 공백만 앞줄에 매달린 요소는 다음 줄에서 시작한다.
                let moved = inline_ranges.iter().filter(|range| {
                    let start = range.text.start;
                    let is_split =
                        text_range.contains(&start) && !text_range.contains(&(start + 1));
                    range.moved_start && is_split
                });
                let moved: Vec<_> = moved.map(|range| range.node).collect();
                let elements = placed.boxes.iter();
                let elements = elements.filter(|item| {
                    let owners = inline_ranges[item.range].owners();
                    owners.iter().all(|owner| !moved.contains(owner))
                });
                let is_visible = |item: &align::PlacedBox| {
                    let mut clusters = item.clusters.iter();
                    // 글이 없는 요소는 자기를 감싼 요소에게만 내용이다.
                    let node = inline_ranges[item.range].node;
                    clusters.any(|start| match empty_owners.get(start) {
                        Some(owner) => *owner != node,
                        None => placed.cluster(*start).is_some_and(|it| !it.collapsed),
                    })
                };
                let mut on_line = BTreeMap::new();
                for item in elements {
                    // 여백만 이 줄에 남긴 요소의 바깥 요소는 자기 상자가 없어도 이 줄에서 시작한다.
                    let owners = inline_ranges[item.range].owners();
                    for owner in owners {
                        on_line.entry(*owner).or_insert(false);
                    }
                    let node = inline_ranges[item.range].node;
                    *on_line.entry(node).or_default() |= is_visible(item);
                }
                let boxes = box_nodes.range(text_range.clone());
                paragraph.line(&vertical_align::LineContent {
                    end: text_range.end,
                    elements: on_line,
                    boxes: boxes.map(|(_, node)| *node).collect(),
                    fonts: &vertical_align::normal_fonts(&line, input, &normalized),
                })
            });
            let line_height = aligned_line
                .as_ref()
                .map_or(metrics.line_height, |line| line.height);
            next_line_top += f64::from(line_height);
            // Parley가 놓은 줄의 기준선에서 실제 기준선까지의 거리
            let line_shift = aligned_line
                .as_ref()
                .map_or(line_shift, |line| line_top + line.ascent - metrics.baseline);
            let baseline = metrics.baseline + line_shift;
            let lowered = |node: Option<NodeId>| {
                let line = aligned_line.as_ref().zip(node);
                line.map_or(0.0, |(line, node)| line.lowered(node))
            };
            lines.push(TextLine {
                text_range,
                advance: placed.advance,
                indent: metrics.indent,
                hanging_advance: metrics.hanging_advance,
                visible_x,
                visible_width,
                line_top,
                line_height,
                baseline,
            });

            let content_end = normalized.text[..text_end]
                .trim_end_matches([' ', '\t', '\n'])
                .len();
            // Chrome은 `pre-wrap`에서 문단의 너비를 넘은 공백과, 한 텍스트 노드 안에서 줄이 나뉘는
            // 자리의 공백을 앞의 글자와 떼어 놓는다.
            let hangs_after = |node: NodeId| {
                let overflows = metrics.indent + metrics.advance > available_width + 1.0 / 64.0;
                let mut sources = normalized.sources.iter();
                overflows
                    || soft_wrapped
                        && sources.any(|source| {
                            source.node == node && source.paragraph_utf8.end > text_end
                        })
            };
            let keeps_space =
                |start: usize| normalized.wrapping.at(start).white_space == WhiteSpaceMode::PreWrap;
            let leading_end = separate_leading_spaces(&normalized, text_start);
            let first_run = runs.len();
            let first_box = placed_boxes.len();
            let is_placeholder = |start: usize| {
                box_nodes.contains_key(&start) || normalized.empties.contains(&start)
            };
            let mut cursor = glyphs::RunCursor::default();
            for item in line.items() {
                match item {
                    PositionedLayoutItem::GlyphRun(glyph_run)
                        if is_placeholder(glyph_run.run().text_range().start) =>
                    {
                        let run = glyph_run.run();
                        for cluster in run.visual_clusters() {
                            let text_range = cluster.text_range();
                            if normalized.empties.contains(&text_range.start) {
                                continue;
                            }
                            let node = box_nodes.get(&text_range.start).copied();
                            let place = placed.cluster(text_range.start);
                            let (Some(node), Some(place), Some(x)) =
                                (node, place, cluster.visual_offset())
                            else {
                                return Err(TextLayoutError::InvalidGlyphLayout(input.node));
                            };
                            // 너비가 같은 상자가 이어지면 한 run에 함께 들어간다.
                            if placed_boxes[first_box..]
                                .iter()
                                .any(|item| item.node == node)
                            {
                                continue;
                            }
                            let size = input.boxes[&node];
                            if size.is_break {
                                continue;
                            }
                            placed_boxes.push(PlacedParagraphBox {
                                node,
                                line_index,
                                rect: TextRect {
                                    x: x + place.shift,
                                    y: baseline + lowered(Some(node)) - size.ascent,
                                    width: size.width,
                                    height: size.ascent + size.descent,
                                },
                                margin_left: size.margin_left,
                                text_range,
                                is_rtl: run.is_rtl(),
                                next_glyph: (runs.len(), 0),
                            });
                        }
                    }
                    PositionedLayoutItem::GlyphRun(glyph_run) => {
                        let run = glyph_run.run();
                        let StyledGlyphs {
                            mut glyphs,
                            text_range,
                            cluster_range,
                        } = positioned_glyphs_with_sources(
                            &glyph_run,
                            &mut cursor,
                            &normalized,
                            input.node,
                        )?;
                        if !valid_text_range(&text_range, &normalized.text) {
                            return Err(TextLayoutError::InvalidGlyphLayout(input.node));
                        }
                        let run_sources = overlapping_sources(&normalized.sources, &text_range);
                        let font_metrics = run.font_metrics();
                        if ![
                            font_metrics.ascent,
                            font_metrics.descent,
                            font_metrics.leading,
                        ]
                        .iter()
                        .all(|value| value.is_finite())
                        {
                            return Err(TextLayoutError::InvalidGlyphLayout(input.node));
                        }
                        let run_style =
                            run_styles::effective_run_style(input, &normalized, &text_range);
                        let resolved_line_height = if run_style.line_height_is_normal {
                            font_metrics.ascent + font_metrics.descent + font_metrics.leading
                        } else {
                            run_style.line_height
                        };
                        let resolved_run_style = crate::InlineRunStyle {
                            line_height: resolved_line_height,
                            line_height_is_normal: false,
                            ..run_style.clone()
                        };
                        let synthesis = run.synthesis();
                        let owner = run_sources.first();
                        let owner = owner.and_then(|source| source.inline_ancestors.last());
                        let run_shift = line_shift + lowered(owner.copied());
                        let run_baseline = glyph_run.baseline() + run_shift;
                        let run_box_ascent = run_styles::run_box_ascent(
                            &resolved_run_style,
                            font_metrics.ascent,
                            font_metrics.descent,
                        );
                        if ![run_baseline, run_box_ascent]
                            .iter()
                            .all(|value| value.is_finite())
                        {
                            return Err(TextLayoutError::InvalidGlyphLayout(input.node));
                        }
                        for (index, glyph) in glyphs.iter_mut().enumerate() {
                            let start = glyph.cluster_text_range.start;
                            let cluster = placed
                                .cluster(start)
                                .ok_or(TextLayoutError::InvalidGlyphLayout(input.node))?;
                            glyph.x += cluster.shift;
                            glyph.y += run_shift;
                            // 줄 끝의 공백은 문단의 방향을 따른다 (UAX #9 L1).
                            let is_trailing = start >= content_end;
                            let is_rtl = if is_trailing {
                                layout.is_rtl()
                            } else {
                                run.is_rtl()
                            };
                            let owner = glyph.sources.first().map(|source| source.node);
                            let spaces = if start < leading_end {
                                SeparateSpaces::Leading
                            } else if is_trailing
                                && keeps_space(start)
                                && owner.is_some_and(hangs_after)
                            {
                                SeparateSpaces::Hanging
                            } else {
                                SeparateSpaces::No
                            };
                            add_text_fragment(
                                &mut text_fragments,
                                (line_index, is_rtl, spaces),
                                glyph,
                                cluster,
                                (runs.len(), index),
                            );
                        }
                        runs.push(TextRun {
                            line_index,
                            text_range: text_range.clone(),
                            cluster_range,
                            is_rtl: run.is_rtl(),
                            font_family: run_style.font_family.clone(),
                            font_size: run.font_size(),
                            font_weight: run_style.font_weight,
                            font_style: run_style.font_style,
                            baseline: run_baseline,
                            line_height: resolved_line_height,
                            font_metrics: FontMetricsSnapshot {
                                ascent: font_metrics.ascent,
                                descent: font_metrics.descent,
                                leading: font_metrics.leading,
                            },
                            normalized_coords: run
                                .normalized_coords()
                                .iter()
                                .map(|coord| coord.to_bits())
                                .collect(),
                            synthesis_embolden: synthesis.embolden(),
                            synthesis_skew_degrees: synthesis.skew(),
                            sources: run_sources,
                            glyphs,
                            font_data: run.font().clone(),
                        });

                        for cluster in run.clusters() {
                            let cluster_range = cluster.text_range();
                            if !valid_text_range(&cluster_range, &normalized.text) {
                                return Err(TextLayoutError::InvalidGlyphLayout(input.node));
                            }
                            // 같은 run의 다른 스타일은 자기 차례에 다룬다.
                            if cluster_range.start < text_range.start
                                || cluster_range.end > text_range.end
                            {
                                continue;
                            }
                            let cluster_sources =
                                positioned_sources(&normalized.sources, &cluster_range);
                            let Some(x) = cluster.visual_offset() else {
                                return Err(TextLayoutError::InvalidGlyphLayout(input.node));
                            };
                            let aligned = placed.cluster(cluster_range.start);
                            let aligned = aligned.unwrap_or_default();
                            // `pre-wrap`은 공백을 보존하므로 줄 밖에 매달린 공백도 조각에 넣는다.
                            if aligned.collapsed {
                                continue;
                            }
                            let x = x + aligned.shift - aligned.before;
                            let cluster_advance =
                                cluster.advance() + aligned.before + aligned.after;
                            if !x.is_finite() || !cluster_advance.is_finite() {
                                return Err(TextLayoutError::InvalidGlyphLayout(input.node));
                            }
                            if cluster_advance <= align::EPSILON {
                                continue;
                            }
                            let rect = TextRect {
                                x,
                                y: run_baseline - run_box_ascent,
                                width: cluster_advance,
                                height: run_style.line_height,
                            };
                            for source in cluster_sources {
                                add_fragment(
                                    &mut fragments,
                                    input.node,
                                    source.node,
                                    line_index,
                                    rect,
                                )?;
                            }
                        }
                    }
                    PositionedLayoutItem::InlineBox(positioned)
                        if positioned.kind != InlineBoxKind::InFlow =>
                    {
                        continue;
                    }
                    PositionedLayoutItem::InlineBox(positioned) => {
                        if positioned.kind != InlineBoxKind::InFlow
                            || ![
                                positioned.x,
                                positioned.y,
                                positioned.width,
                                positioned.height,
                            ]
                            .iter()
                            .all(|value| value.is_finite())
                            || positioned.width < 0.0
                        {
                            return Err(TextLayoutError::InvalidGlyphLayout(input.node));
                        }
                        let boundary = inline_boundaries
                            .get(&positioned.id)
                            .ok_or(TextLayoutError::UnexpectedInlineBox(input.node))?;
                        if positioned.width.to_bits() != boundary.width.to_bits() {
                            return Err(TextLayoutError::InvalidGlyphLayout(input.node));
                        }
                        let rect = TextRect {
                            x: positioned.x + placed.shift_at(positioned.x),
                            y: positioned.y + line_shift,
                            width: positioned.width,
                            height: positioned.height,
                        };
                        for &owner in &boundary.owners {
                            add_fragment(&mut fragments, input.node, owner, line_index, rect)?;
                        }
                    }
                }
            }
            let line_runs = &runs[first_run..];
            // 이 글자보다 먼저 그리는 상자의 개수
            let boxes_before = |glyph: (usize, usize)| {
                let mut boxes = placed_boxes[first_box..].iter();
                let after = boxes.position(|placed| placed.next_glyph > glyph);
                after.map_or(placed_boxes.len(), |index| first_box + index)
            };
            // 글이 없는 요소와, 왼쪽으로 쓰는 줄에서 왼쪽에 놓이는 줄바꿈 문자나 접힌 공백은 바로 오른쪽에 놓인
            // 글자나 상자보다 먼저 그린다.
            let mut empty_places = BTreeMap::new();
            let mut next = ((runs.len(), 0), placed_boxes.len());
            let mut empties = normalized.empties.range(text_start..text_end);
            let has_break = input.boxes.values().any(|size| size.is_break);
            let has_empty = empties.next().is_some() || layout.is_rtl() || has_break;
            let glyph_places: BTreeMap<_, _> = line_runs
                .iter()
                .enumerate()
                .filter(|_| has_empty)
                .flat_map(|(index, run)| {
                    let glyphs = run.glyphs.iter().enumerate().rev();
                    glyphs.map(move |(i, glyph)| {
                        (glyph.cluster_text_range.start, (first_run + index, i))
                    })
                })
                .collect();
            for start in placed.order.iter().rev().filter(|_| has_empty) {
                // 방향이 섞인 줄에서는 접힌 공백의 순번이 자리와 다르다.
                let is_collapsed = placed.cluster(*start).is_some_and(|it| it.collapsed);
                if normalized.empties.contains(start) || is_collapsed && layout.is_rtl() {
                    empty_places.insert(*start, next);
                    continue;
                }
                if is_collapsed {
                    continue;
                }
                let mut boxes = placed_boxes[first_box..].iter();
                if let Some(index) = boxes.position(|placed| placed.text_range.start == *start) {
                    let index = first_box + index;
                    next = (placed_boxes[index].next_glyph, index);
                    continue;
                }
                match glyph_places.get(start) {
                    Some(&glyph) => next = (glyph, boxes_before(glyph)),
                    None => {
                        empty_places.insert(*start, next);
                    }
                }
            }
            for item in placed.boxes {
                let range = &inline_ranges[item.range];
                let (ascent, descent) = owner_metrics[item.range];
                let baseline = baseline + lowered(Some(range.node));
                let top = baseline - ascent - range.style.block_start();
                let bottom = baseline + descent + range.style.block_end();
                let rect = TextRect {
                    x: item.left,
                    y: top,
                    // 안에 든 요소의 음수 여백이 크면 너비가 0보다 작아진다. Chrome은 0으로 본다.
                    width: (item.right - item.left).max(0.0),
                    height: bottom - top,
                };
                add_fragment(&mut fragments, input.node, range.node, line_index, rect)?;
                // 안에 든 글자와 상자, 글이 없는 요소 가운데 가장 먼저 그리는 것의 앞에 그린다.
                let is_inside = |start: usize| item.clusters.contains(&start);
                let starts_box = |glyph: &TextGlyph| is_inside(glyph.cluster_text_range.start);
                let glyph = line_runs.iter().enumerate().find_map(|(index, run)| {
                    let glyph = run.glyphs.iter().position(starts_box)?;
                    let place = (first_run + index, glyph);
                    Some((place, boxes_before(place)))
                });
                let boxes = placed_boxes.iter().enumerate().skip(first_box);
                let mut boxes = boxes.filter(|(_, placed)| is_inside(placed.text_range.start));
                let placed_box = boxes
                    .next()
                    .map(|(index, placed)| (placed.next_glyph, index));
                let empties = item.clusters.iter();
                let empties = empties.filter_map(|start| empty_places.get(start).copied());
                let first = empties.chain(glyph).chain(placed_box).min();
                let (first_glyph, placed_boxes_before) =
                    first.unwrap_or(((runs.len(), 0), placed_boxes.len()));
                inline_boxes.push(InlineBoxFragment {
                    node: range.node,
                    line_index,
                    rect,
                    baseline,
                    has_left_edge: item.has_left_edge,
                    has_right_edge: item.has_right_edge,
                    margins: [
                        f32::from(item.has_left_edge) * range.style.margin_left,
                        f32::from(item.has_right_edge) * range.style.margin_right,
                    ],
                    insets: [
                        f32::from(item.has_left_edge)
                            * (range.style.border.left + range.style.padding.left),
                        f32::from(item.has_right_edge)
                            * (range.style.border.right + range.style.padding.right),
                    ],
                    first_glyph,
                    placed_boxes_before,
                });
            }
        }

        let max_line_advance = lines
            .iter()
            .map(|line| line.advance)
            .fold(0.0_f32, f32::max);
        let inline_fragments = fragments
            .into_iter()
            .map(|((node, line_index), rect)| InlineFragment {
                node,
                line_index,
                rect,
            })
            .collect::<Vec<_>>();
        if inline_fragments
            .iter()
            .any(|fragment| !rect_is_finite(fragment.rect))
        {
            return Err(TextLayoutError::InvalidGlyphLayout(input.node));
        }
        Ok(TextLayoutSnapshot {
            paragraph: input.node,
            font_registry_revision: self.font_registry_revision,
            font_registry_token: self.font_registry_token.clone(),
            available_width,
            direction: input.style.direction,
            line_break: input.style.line_break,
            overflow_wrap: input.style.overflow_wrap,
            text_transform: input.style.text_transform,
            ligatures: input.style.ligatures,
            max_lines: input.style.max_lines,
            width: max_line_advance,
            height: input
                .style
                .max_lines
                .and_then(|count| lines.get(count.get() as usize))
                .map(|line| line.line_top)
                .unwrap_or_else(|| aligned.map_or(layout_height, |_| next_line_top as f32)),
            text: normalized.text,
            sources: normalized.sources,
            lines,
            runs,
            inline_fragments,
            inline_boxes,
            placed_boxes,
            text_fragments: text_fragments
                .into_iter()
                .map(|(.., fragment)| fragment)
                .collect(),
        })
    }
}

impl Default for TextLayoutEngine {
    fn default() -> Self {
        Self::new_without_system_fonts()
    }
}

/// 이웃한 글자와 떼어 놓는 공백인지 여부입니다.
#[derive(Clone, Copy, PartialEq)]
enum SeparateSpaces {
    No,
    Leading,
    Hanging,
}

/// 줄의 번호와 글자의 방향, 떼어 놓는 공백인지 여부입니다.
type FragmentKind = (usize, bool, SeparateSpaces);

/// Chrome은 `pre-wrap`과 `break-spaces`에서 문단의 처음과 강제 줄바꿈 뒤에 있는 공백을 뒤의 글자와
/// 떼어 놓습니다. 줄의 첫 텍스트 노드에서만 그렇게 합니다. 그 공백이 끝나는 위치를 돌려줍니다.
fn separate_leading_spaces(normalized: &NormalizedText, line_start: usize) -> usize {
    let (before, line) = normalized.text.split_at(line_start);
    let starts_anew = before.is_empty() || before.ends_with('\n');
    if !starts_anew
        || !matches!(
            normalized.wrapping.at(line_start).white_space,
            WhiteSpaceMode::PreWrap | WhiteSpaceMode::BreakSpaces
        )
    {
        return line_start;
    }
    let spaces = line.len() - line.trim_start_matches(' ').len();
    let sources = normalized.sources.iter();
    let first = sources
        .clone()
        .find(|source| source.paragraph_utf8.contains(&line_start));
    let first_node = sources.filter(|source| first.is_some_and(|first| first.node == source.node));
    let node_end = first_node.map(|source| source.paragraph_utf8.end).max();
    node_end.map_or(line_start, |end| end.min(line_start + spaces))
}

/// 앞의 구간과 텍스트 노드, 종류가 같으면 구간을 늘리고 다르면 새로 시작합니다.
fn add_text_fragment(
    fragments: &mut Vec<(NodeId, FragmentKind, TextNodeFragment)>,
    kind: FragmentKind,
    glyph: &TextGlyph,
    cluster: align::PlacedCluster,
    place: (usize, usize),
) {
    let Some(source) = glyph.sources.first().filter(|_| !cluster.collapsed) else {
        return;
    };
    let left = glyph.x - cluster.before;
    let right = glyph.x + glyph.advance + cluster.after;
    match fragments.last_mut() {
        Some((node, last_kind, last)) if (*node, *last_kind) == (source.node, kind) => {
            let end = (last.x + last.width).max(right);
            last.x = last.x.min(left);
            last.width = end - last.x;
            last.last_glyph = place;
        }
        _ => {
            let fragment = TextNodeFragment {
                x: left,
                width: right - left,
                first_glyph: place,
                last_glyph: place,
            };
            fragments.push((source.node, kind, fragment));
        }
    }
}

fn add_fragment(
    fragments: &mut BTreeMap<(NodeId, usize), TextRect>,
    paragraph: NodeId,
    node: NodeId,
    line_index: usize,
    rect: TextRect,
) -> Result<(), TextLayoutError> {
    if !rect_is_finite(rect) {
        return Err(TextLayoutError::InvalidGlyphLayout(paragraph));
    }
    let entry = fragments.entry((node, line_index)).or_insert(rect);
    let left = entry.x.min(rect.x);
    let top = entry.y.min(rect.y);
    let right = (entry.x + entry.width).max(rect.x + rect.width);
    let bottom = (entry.y + entry.height).max(rect.y + rect.height);
    let merged = TextRect {
        x: left,
        y: top,
        width: right - left,
        height: bottom - top,
    };
    if !rect_is_finite(merged) {
        return Err(TextLayoutError::InvalidGlyphLayout(paragraph));
    }
    *entry = merged;
    Ok(())
}

impl TextLayoutEngine {
    /// 요소마다 상자의 위아래 크기를 정하는 글꼴의 ascent와 descent를 구합니다.
    ///
    /// 글자를 대체 글꼴로 그려도 CSS는 목록에서 처음 쓸 수 있는 글꼴의 크기를 씁니다.
    fn owner_metrics(
        &mut self,
        input: &ParagraphInput,
        ranges: &[inline_boxes::InlineRange],
    ) -> Vec<(f32, f32)> {
        let mut known = Vec::<(crate::InlineRunStyle, (f32, f32))>::new();
        ranges
            .iter()
            .map(|range| {
                let style = run_styles::owner_run_style(input, range.owners());
                if let Some((_, metrics)) = known.iter().find(|(other, _)| *other == style) {
                    return *metrics;
                }
                let metrics = self
                    .first_font_metrics(&style)
                    .map(|metrics| (metrics.ascent.round(), metrics.descent.round()))
                    .unwrap_or_default();
                known.push((style, metrics));
                metrics
            })
            .collect()
    }

    /// 목록에서 처음 쓸 수 있는 글꼴의 크기입니다. 공백을 그릴 수 있는 첫 글꼴이 그 글꼴입니다.
    fn first_font_metrics(&mut self, style: &crate::InlineRunStyle) -> Option<parley::FontMetrics> {
        let mut builder =
            self.layout_context
                .ranged_builder(&mut self.font_context, " ", 1.0, true);
        builder.push_default(StyleProperty::FontFamily(style.font_family.as_str().into()));
        builder.push_default(StyleProperty::FontSize(style.font_size));
        builder.push_default(StyleProperty::FontWeight(FontWeight::new(
            style.font_weight,
        )));
        builder.push_default(StyleProperty::FontStyle(parley_font_style(
            style.font_style,
        )));
        builder.push_default(StyleProperty::WhiteSpaceCollapse(
            WhiteSpaceCollapse::Preserve,
        ));
        let mut layout: parley::Layout<[u8; 4]> = builder.build(" ");
        layout.break_all_lines(None);
        let mut runs = layout
            .lines()
            .flat_map(|line| line.runs().collect::<Vec<_>>());
        runs.next().map(|run| *run.font_metrics())
    }

    // 시스템의 대체 글꼴은 이름을 모두 조회한 뒤에만 쓴다. 고정 레지스트리는 누락을 보고한다.
    fn needs_fallback(&mut self, source: &str) -> Result<bool, TextLayoutError> {
        let missing = || TextLayoutError::MissingFontFamily(source.to_owned());
        let families = FontFamilyName::parse_css_list(source)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| missing())?;
        if families.is_empty() {
            return Err(missing());
        }
        for family in families {
            match family {
                FontFamilyName::Generic(_) => return Ok(false),
                FontFamilyName::Named(name)
                    if self.font_context.collection.family_id(&name).is_some() =>
                {
                    return Ok(false);
                }
                _ => {}
            }
        }
        if self.system_fonts {
            Ok(true)
        } else {
            Err(missing())
        }
    }
}

fn parley_font_style(style: crate::FontStyleMode) -> ParleyFontStyle {
    match style {
        crate::FontStyleMode::Normal => ParleyFontStyle::Normal,
        crate::FontStyleMode::Italic => ParleyFontStyle::Italic,
        crate::FontStyleMode::Oblique(angle) => ParleyFontStyle::Oblique(Some(angle)),
    }
}

fn rect_is_finite(rect: TextRect) -> bool {
    [
        rect.x,
        rect.y,
        rect.width,
        rect.height,
        rect.x + rect.width,
        rect.y + rect.height,
    ]
    .iter()
    .all(|value| value.is_finite())
        && rect.width >= 0.0
        && rect.height >= 0.0
}

pub(super) fn valid_text_range(range: &Range<usize>, text: &str) -> bool {
    range.start <= range.end
        && range.end <= text.len()
        && text.is_char_boundary(range.start)
        && text.is_char_boundary(range.end)
}

/// 문단 끝의 강제 줄바꿈은 새 줄을 만들지 않는다. Parley가 그 뒤에 두는 빈 줄의 높이를 돌려준다.
fn trailing_empty_line_height(layout: &parley::Layout<[u8; 4]>, text: &str) -> Option<f32> {
    if !text.ends_with('\n') {
        return None;
    }
    let line = layout.lines().last()?;
    (layout.lines().len() > 1 && line.items().next().is_none()).then(|| line.metrics().line_height)
}

fn has_overwide_auto_hyphenated_line(
    layout: &parley::Layout<[u8; 4]>,
    text: &str,
    hyphen_advance: f32,
    letter_spacing: f32,
    available_width: f32,
) -> bool {
    let line_count = layout.lines().len();
    layout.lines().enumerate().any(|(line_index, line)| {
        if line_index + 1 >= line_count {
            return false;
        }
        let range = line.text_range();
        valid_text_range(&range, text)
            && text[..range.end].ends_with('\u{00ad}')
            && visible_line_advance(line.metrics(), letter_spacing) + hyphen_advance
                > available_width
    })
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;

#[cfg(test)]
#[path = "engine/raster_tests.rs"]
mod raster_tests;
