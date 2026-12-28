use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Range,
};

use parley::{
    BaseDirection, IndentOptions, InlineBoxKind,
    layout::PositionedLayoutItem,
    style::{
        FontFeatures, FontWeight as ParleyFontWeight, Language, TextStyle, TextWrapMode,
        WhiteSpaceCollapse,
    },
};
use spinon_core::{NodeId, TextOrientation, WritingMode};

use crate::{
    HyphensMode, LigatureMode, LineBreakMode, OverflowWrapMode, ParagraphInput, TextDirection,
    TextIntrinsicInlineSizes, TextIntrinsicLogicalSizes, TextLayoutError, TextTransformMode,
    WhiteSpaceMode, WordBreakMode,
    normalize::{NormalizedText, normalize},
};

#[cfg(feature = "c11-4-hyphens-auto-fixture-test")]
use crate::normalize::auto_hyphenated_source;

use super::{
    TextLayoutEngine, align, break_lines::LineIndent, inline_boxes, line_breaks,
    line_breaks::BreakPurpose,
};

pub(super) struct BuiltParleyLayout {
    pub(super) normalized: crate::normalize::NormalizedText,
    pub(super) inline_boundaries: BTreeMap<u64, inline_boxes::InlineBoundary>,
    pub(super) inline_ranges: Vec<inline_boxes::InlineRange>,
    pub(super) layout: parley::Layout<[u8; 4]>,
}

impl TextLayoutEngine {
    /// 같은 paragraph와 font registry에서 CSS min/max-content logical size를 계산합니다.
    ///
    /// Parley의 실제 shaping 및 line-break 결과를 사용합니다. 반환값은 inline/block 논리축이며
    /// physical width/height로 변환하지 않습니다. `horizontal-tb` 입력은 일반 paragraph를
    /// 받지만, 현재 `vertical-rl/mixed` 입력은 C11.4의 고정 Ahem 10px ASCII 영숫자와
    /// 일반 공백 intrinsic profile만 지원합니다. 다른 vertical 입력은
    /// `UnsupportedVerticalIntrinsicProfile`로 거부하며,
    /// 이 profile은 일반 vertical text shaping이나 glyph painting 지원을 뜻하지 않습니다.
    /// White-space는 normal/nowrap만 허용하며, nowrap은 soft wrap 기회가 없는 ASCII 입력으로 제한합니다.
    pub fn intrinsic_logical_sizes(
        &mut self,
        input: &ParagraphInput,
    ) -> Result<TextIntrinsicLogicalSizes, TextLayoutError> {
        // Parley가 반환하는 shaped advance는 inline 축의 크기이고, line-height 합은
        // line의 block progression입니다. Writing mode에 따른 물리축 교환은 하지 않습니다.
        // vertical-rl/mixed에서는 ASCII sideways glyph가 이 advance를 inline 축에 사용합니다.
        match (input.style.writing_mode, input.style.text_orientation) {
            (WritingMode::HorizontalTb, TextOrientation::Mixed) => {}
            (WritingMode::VerticalRl, TextOrientation::Mixed)
                if supports_vertical_intrinsic_profile(input) => {}
            (WritingMode::VerticalRl, TextOrientation::Mixed) => {
                return Err(TextLayoutError::UnsupportedVerticalIntrinsicProfile(
                    input.node,
                ));
            }
        }
        let sizes = self.intrinsic_inline_sizes(input)?;
        Ok(sizes.to_logical_sizes(input.style.writing_mode, input.style.text_orientation))
    }

    /// 배율이 1인 화면에서 `intrinsic_inline_sizes`의 결과입니다.
    pub(super) fn unscaled_intrinsic_inline_sizes(
        &mut self,
        input: &ParagraphInput,
    ) -> Result<TextIntrinsicInlineSizes, TextLayoutError> {
        let BuiltParleyLayout {
            normalized,
            inline_boundaries,
            mut layout,
            ..
        } = self.build_parley_layout(input, Vec::new(), BreakPurpose::Widths)?;
        if normalized.text.is_empty() {
            // Chrome은 줄이 없어도 요소가 하나라도 있으면 들여쓰기를 너비로 센다.
            let sources = &mut input.sources.iter();
            let has_element = sources.any(|source| !source.inline_ancestors.is_empty());
            let width = if has_element && !input.style.text_indent_flags.hanging {
                input.style.text_indent.max(0.0)
            } else {
                0.0
            };
            return Ok(TextIntrinsicInlineSizes::new(
                input.node,
                self.font_registry_revision(),
                self.font_registry_token.clone(),
                width,
                width,
                0.0,
                0.0,
            ));
        }
        let letter_spacing = input.style.suppressed_letter_spacing();
        layout.break_all_lines(None);
        let max_content = (
            max_content_inline_advance(&layout, &inline_boundaries, input.node, letter_spacing)?,
            layout.height()
                - super::trailing_empty_line_height(&layout, &normalized.text).unwrap_or(0.0),
        );
        let (min_normalized, inline_boundaries, mut min_layout) = if input.style.hyphens
            == Some(HyphensMode::Manual)
        {
            // Parley preserves a soft-hyphen break opportunity but assigns U+00AD no
            // advance. CSS min-content includes the visible U+2010 selected at that break.
            // The fixed C11.4 profile has one UTF-16 unit per replacement, and this copy is
            // used only for measurement; source/document text remains unchanged.
            let mut manual_min_input = input.clone();
            manual_min_input.style.hyphens = None;
            for source in &mut manual_min_input.sources {
                source.text = source.text.replace('\u{00ad}', "\u{2010}");
            }
            let BuiltParleyLayout {
                normalized,
                inline_boundaries,
                layout,
                ..
            } = self.build_parley_layout(&manual_min_input, Vec::new(), BreakPurpose::Widths)?;
            (normalized, inline_boundaries, layout)
        } else if input.style.hyphens == Some(HyphensMode::Auto) {
            #[cfg(feature = "c11-4-hyphens-auto-fixture-test")]
            {
                let mut auto_min_input = input.clone();
                auto_min_input.style.hyphens = None;
                for source in &mut auto_min_input.sources {
                    source.text = auto_hyphenated_source(&source.text, '\u{2010}')
                        .ok_or(TextLayoutError::UnsupportedHyphensProfile(input.node))?;
                }
                let BuiltParleyLayout {
                    normalized,
                    inline_boundaries,
                    layout,
                    ..
                } = self.build_parley_layout(&auto_min_input, Vec::new(), BreakPurpose::Widths)?;
                (normalized, inline_boundaries, layout)
            }
            #[cfg(not(feature = "c11-4-hyphens-auto-fixture-test"))]
            {
                return Err(TextLayoutError::UnsupportedHyphensProfile(input.node));
            }
        } else if input.style.overflow_wrap == OverflowWrapMode::BreakWord {
            // CSS Text excludes break-word emergency opportunities from min-content sizing.
            // Parley uses BreakWord for definite-width emergency wrapping, so measure this
            // one intrinsic pass with Normal while retaining the computed mode elsewhere.
            let BuiltParleyLayout {
                normalized: min_normalized,
                inline_boundaries,
                layout,
                ..
            } = self.build_parley_layout_with_overflow_wrap(
                input,
                Vec::new(),
                BreakPurpose::Widths,
                OverflowWrapMode::Normal,
            )?;
            if min_normalized.text != normalized.text {
                return Err(TextLayoutError::InvalidGlyphLayout(input.node));
            }
            (min_normalized, inline_boundaries, layout)
        } else {
            (normalized, inline_boundaries, layout)
        };
        if matches!(input.style.white_space, WhiteSpaceMode::PreWithTabSize(_)) {
            min_layout.break_all_lines(None);
        } else {
            min_layout.break_all_lines(Some(0.0));
        }
        let min_content_inline =
            min_content_inline_advance(&min_layout, &min_normalized, &inline_boundaries, input)?;
        let min_content_block = if input.style.white_space == WhiteSpaceMode::BreakSpaces {
            // break-spaces does not hang preserved end-of-line spaces. Reflow at the
            // computed min-content inline size so block size reflects those retained spaces.
            min_layout.break_all_lines(Some(min_content_inline));
            min_content_block_size(&min_layout, input.node)?
        } else {
            min_content_block_size(&min_layout, input.node)?
        };
        let min_content = (min_content_inline, min_content_block);
        // 상자마다 가장 좁은 너비를 넣고 재면, 바깥 여백이 음수인 상자 때문에 낱말 하나보다 좁을 수 있다.
        let max_content = if input.boxes.is_empty() {
            max_content
        } else {
            (max_content.0.max(min_content.0), max_content.1)
        };
        if !min_content.0.is_finite()
            || !max_content.0.is_finite()
            || !min_content.1.is_finite()
            || !max_content.1.is_finite()
            || min_content.0 < 0.0
            || min_content.1 < 0.0
            || max_content.1 < 0.0
            || max_content.0 < min_content.0
        {
            return Err(TextLayoutError::InvalidGlyphLayout(input.node));
        }
        Ok(TextIntrinsicInlineSizes::new(
            input.node,
            self.font_registry_revision(),
            self.font_registry_token.clone(),
            min_content.0,
            max_content.0,
            min_content.1,
            max_content.1,
        ))
    }

    pub(super) fn build_parley_layout(
        &mut self,
        input: &ParagraphInput,
        additional_inline_items: Vec<(parley::InlineBox, inline_boxes::InlineBoundary)>,
        purpose: BreakPurpose,
    ) -> Result<BuiltParleyLayout, TextLayoutError> {
        self.build_parley_layout_with_overflow_wrap(
            input,
            additional_inline_items,
            purpose,
            input.style.overflow_wrap,
        )
    }

    pub(super) fn build_parley_layout_with_overflow_wrap(
        &mut self,
        input: &ParagraphInput,
        additional_inline_items: Vec<(parley::InlineBox, inline_boxes::InlineBoundary)>,
        purpose: BreakPurpose,
        overflow_wrap: OverflowWrapMode,
    ) -> Result<BuiltParleyLayout, TextLayoutError> {
        input
            .style
            .validate()
            .map_err(TextLayoutError::InvalidStyle)?;
        let mut resolved = std::borrow::Cow::Borrowed(input);
        if self.needs_fallback(&input.style.font_family)? {
            resolved.to_mut().style.font_family = "sans-serif".to_owned();
        }
        for (node, style) in &input.inline_run_styles {
            style.validate().map_err(TextLayoutError::InvalidStyle)?;
            if self.needs_fallback(&style.font_family)? {
                resolved
                    .to_mut()
                    .inline_run_styles
                    .get_mut(node)
                    .expect("같은 문단의 인라인 스타일")
                    .font_family = "sans-serif".to_owned();
            }
        }
        let input = resolved.as_ref();

        for (&node, size) in &input.boxes {
            let mut sources = input.sources.iter().filter(|source| source.node == node);
            let is_one_character = sources.next().is_some_and(|source| {
                source.text.chars().eq([crate::BOX_CHARACTER]) && !source.is_line_break
            });
            let sizes = [size.width, size.ascent, size.descent];
            if !is_one_character
                || sources.next().is_some()
                || !sizes.into_iter().all(f32::is_finite)
            {
                return Err(TextLayoutError::InvalidParagraphBox(node));
            }
        }
        let normalized = normalize(input)?;
        let inline_boxes::PreparedInlineBoxes {
            boxes: mut inline_boxes,
            boundaries: mut inline_boundaries,
            ranges: inline_ranges,
        } = inline_boxes::prepare_inline_boxes(input, &normalized)?;
        for (inline_box, boundary) in additional_inline_items {
            if inline_box.index > normalized.text.len()
                || !normalized.text.is_char_boundary(inline_box.index)
                || !inline_box.width.is_finite()
                || inline_box.width < 0.0
                || inline_boundaries.contains_key(&inline_box.id)
                || boundary.width.to_bits() != inline_box.width.to_bits()
            {
                return Err(TextLayoutError::InvalidGlyphLayout(input.node));
            }
            inline_boundaries.insert(inline_box.id, boundary);
            inline_boxes.push(inline_box);
        }
        if normalized.text.is_empty() {
            return Ok(BuiltParleyLayout {
                normalized,
                inline_boundaries,
                inline_ranges,
                layout: parley::Layout::new(),
            });
        }

        let locale = input.style.locale.as_deref().map(str::parse::<Language>);
        let locale = locale
            .transpose()
            .map_err(|_| TextLayoutError::InvalidStyle("locale"))?;
        let effective_overflow_wrap = if input.style.word_break == WordBreakMode::BreakWord {
            // CSS Text gives word-break:break-word the effect of overflow-wrap:anywhere,
            // regardless of the separately retained computed overflow-wrap property.
            OverflowWrapMode::Anywhere
        } else {
            overflow_wrap
        };
        let has_line_breaks = input.sources.iter().any(|source| source.is_line_break);
        let base = super::run_styles::owner_run_style(input, &[]);
        let root = TextStyle {
            font_family: base.font_family.as_str().into(),
            font_size: base.font_size,
            letter_spacing: base.letter_spacing,
            word_spacing: base.word_spacing,
            font_weight: ParleyFontWeight::new(base.font_weight),
            font_style: super::parley_font_style(base.font_style),
            line_height: super::run_styles::parley_line_height(&base),
            locale,
            line_break: match input.style.line_break {
                LineBreakMode::Loose => parley::style::LineBreak::Loose,
                LineBreakMode::Normal => parley::style::LineBreak::Normal,
                LineBreakMode::Strict => parley::style::LineBreak::Strict,
            },
            font_features: match input.style.ligatures {
                LigatureMode::Normal => FontFeatures::empty(),
                LigatureMode::None => FontFeatures::from(
                    "\"liga\" off, \"clig\" off, \"dlig\" off, \"hlig\" off, \"calt\" off",
                ),
            },
            overflow_wrap: super::run_styles::parley_overflow_wrap(effective_overflow_wrap),
            text_wrap_mode: match input.style.white_space {
                WhiteSpaceMode::NoWrap
                | WhiteSpaceMode::Pre
                | WhiteSpaceMode::PreWithTabSize(_) => TextWrapMode::NoWrap,
                WhiteSpaceMode::Normal
                | WhiteSpaceMode::PreLine
                | WhiteSpaceMode::PreWrap
                | WhiteSpaceMode::BreakSpaces => TextWrapMode::Wrap,
            },
            white_space_collapse: match input.style.white_space {
                WhiteSpaceMode::PreLine => WhiteSpaceCollapse::PreserveBreaks,
                WhiteSpaceMode::Pre
                | WhiteSpaceMode::PreWithTabSize(_)
                | WhiteSpaceMode::PreWrap => WhiteSpaceCollapse::Preserve,
                WhiteSpaceMode::BreakSpaces => WhiteSpaceCollapse::BreakSpaces,
                // 공백은 미리 접어 두었으므로 `br`이 넣은 줄바꿈만 지키면 된다.
                WhiteSpaceMode::Normal | WhiteSpaceMode::NoWrap if has_line_breaks => {
                    WhiteSpaceCollapse::PreserveBreaks
                }
                WhiteSpaceMode::Normal | WhiteSpaceMode::NoWrap => WhiteSpaceCollapse::Collapse,
            },
            ..TextStyle::default()
        };
        let parley_word_break = match (input.style.text_transform, input.style.word_break) {
            // The exact opt-in full-width profile transforms the allowlisted ASCII
            // sequences into Unicode ID characters. Parley otherwise introduces
            // min-content breaks between every such character. Keep the computed
            // `ParagraphStyle.word_break=Normal`; use KeepAll only in this bounded
            // shaping adapter. U+3000 remains a break.
            (TextTransformMode::FullWidth, WordBreakMode::Normal) => WordBreakMode::KeepAll,
            (_, mode) => mode,
        };
        let boxes = normalized.sources.iter();
        let boxes = boxes.filter(|source| input.boxes.contains_key(&source.node));
        let special = line_breaks::SpecialCharacters {
            boxes: boxes.map(|source| source.paragraph_utf8.start).collect(),
            empties: normalized.empties.clone(),
            leading: normalized.leading_empties(),
        };
        let line_breaks = line_breaks::chrome_line_breaks(
            &normalized,
            parley_word_break,
            input.style.line_break,
            &special,
            purpose,
        );
        // Parley의 정수 metric quantization이 Blink의 정수 ascent/descent와 CSS line
        // baseline 배치에 맞습니다. Shaped glyph advance는 계속 분수 CSS px로 보존됩니다.
        let mut builder =
            self.layout_context
                .tree_builder(&mut self.font_context, 1.0, true, &root);
        builder.set_line_break_override(Some(&line_breaks));
        builder.set_base_direction(match input.style.direction {
            TextDirection::Auto => BaseDirection::Auto,
            TextDirection::Ltr => BaseDirection::Ltr,
            TextDirection::Rtl => BaseDirection::Rtl,
        });
        super::run_styles::push_content(&mut builder, input, &normalized, inline_boxes, purpose);
        let (mut layout, text) = builder.build();
        if text != normalized.text {
            return Err(TextLayoutError::InvalidGlyphLayout(input.node));
        }
        for item in layout.inline_boxes_mut() {
            item.kind = inline_boundaries[&item.id].kind;
        }
        set_text_indent(&mut layout, &input.style, 0.0);
        Ok(BuiltParleyLayout {
            normalized,
            inline_boundaries,
            inline_ranges,
            layout,
        })
    }
}

/// `basis`는 백분율 들여쓰기의 기준인 상자의 너비입니다.
pub(super) fn set_text_indent(
    layout: &mut parley::Layout<[u8; 4]>,
    style: &crate::ParagraphStyle,
    basis: f32,
) -> LineIndent {
    let indent = LineIndent {
        amount: style.text_indent + style.text_indent_percent * basis,
        flags: style.text_indent_flags,
    };
    layout.set_text_indent(
        indent.amount,
        IndentOptions {
            each_line: indent.flags.each_line,
            hanging: indent.flags.hanging,
        },
    );
    indent
}

fn supports_vertical_intrinsic_profile(input: &ParagraphInput) -> bool {
    let style = &input.style;
    let text = input.sources.first().map(|source| source.text.as_str());
    input.sources.len() == 1
        && input.sources[0].inline_ancestors.is_empty()
        && text.is_some_and(|text| {
            !text.is_empty()
                && text
                    .chars()
                    .all(|character| character == ' ' || character.is_ascii_alphanumeric())
        })
        && input.inline_styles.is_empty()
        && input.inline_run_styles.is_empty()
        && style.font_family == "Ahem"
        && style.font_size == 10.0
        && style.text_indent == 0.0
        && style.text_indent_flags == Default::default()
        && style.line_height == 10.0
        && !style.line_height_is_normal
        && style.font_weight == 400.0
        && style.font_style == crate::FontStyleMode::Normal
        && matches!(
            style.white_space,
            WhiteSpaceMode::Normal | WhiteSpaceMode::NoWrap
        )
        && style.word_break == WordBreakMode::Normal
        && style.overflow_wrap == OverflowWrapMode::Normal
        && style.direction == TextDirection::Ltr
        && style.line_break == LineBreakMode::Normal
        && style.ligatures == LigatureMode::Normal
}

fn min_content_inline_advance(
    layout: &parley::Layout<[u8; 4]>,
    normalized: &NormalizedText,
    inline_boundaries: &BTreeMap<u64, inline_boxes::InlineBoundary>,
    input: &ParagraphInput,
) -> Result<f32, TextLayoutError> {
    let paragraph = input.node;
    let text = normalized.text.as_str();
    let mut lines = Vec::with_capacity(layout.len());
    for (index, line) in layout.lines().enumerate() {
        let metrics = line.metrics();
        let range = line.text_range();
        let soft_wrapped = index + 1 < layout.len()
            && !text
                .get(..range.end)
                .is_some_and(|text| text.ends_with('\n'));
        let trailing = align::counted_trailing_advance(&line, normalized, soft_wrapped);
        let skipped: f32 = line
            .runs()
            .flat_map(|run| run.visual_clusters().collect::<Vec<_>>())
            .filter(|cluster| normalized.is_skipped_in_min_content(cluster.text_range().start))
            .map(|cluster| cluster.advance())
            .sum();
        let mut inline_width = 0.0;
        for item in line.items() {
            if let PositionedLayoutItem::InlineBox(positioned) = item {
                let boundary = inline_boundaries
                    .get(&positioned.id)
                    .ok_or(TextLayoutError::UnexpectedInlineBox(paragraph))?;
                if positioned.kind == InlineBoxKind::InFlow
                    && positioned.width.to_bits() != boundary.width.to_bits()
                {
                    return Err(TextLayoutError::InvalidGlyphLayout(paragraph));
                }
                inline_width += positioned.width;
            }
        }
        let advance = super::letter_spacing::visible_line_advance(
            metrics,
            input.style.suppressed_letter_spacing(),
        ) - trailing
            - skipped
            - inline_width
            - empty_box_advance(&range, inline_boundaries)
            + metrics.indent;
        if !advance.is_finite() {
            return Err(TextLayoutError::InvalidGlyphLayout(paragraph));
        }
        lines.push(WordLine {
            text: range,
            advance,
            is_indented: metrics.indent != 0.0,
        });
    }

    let (closing, measured) =
        closing_edges_on_the_widest_word(&lines, normalized, inline_boundaries, input);
    let mut line_advances = lines.iter().map(|line| line.advance).collect::<Vec<_>>();
    let boxes = inline_boundaries.values();
    let boxes = boxes.filter(|boundary| boundary.placed.is_some());
    let boxes: BTreeSet<_> = boxes.map(|boundary| boundary.text_index).collect();
    // 표시에는 여백이 없다.
    let edges = inline_boundaries.values();
    for boundary in edges.filter(|boundary| boundary.mark.is_none()) {
        // 상자 뒤에서는 언제나 줄을 나눈다. 바로 뒤에서 시작하는 요소의 첫 텍스트 노드가 공백 뒤에 낱말도 담고
        // 있으면 여백은 그 낱말에 붙는다. 공백뿐이면 상자에 남는다.
        let start = boundary.text_index;
        let after_box = boundary.is_start
            && boundary.before_collapsible
            && boxes.contains(&normalized.before_empties(start))
            && {
                let sources = normalized.sources.iter();
                let mut first = sources.filter(|source| source.paragraph_utf8.contains(&start));
                let node = first.next().map(|source| source.node);
                let mut sources = normalized.sources.iter();
                sources.any(|source| {
                    Some(source.node) == node && source.paragraph_utf8.end > start + 1
                })
            };
        // 앞의 공백과 합쳐진 공백으로 시작하는 요소의 여백은 앞줄에 남는다.
        // 줄바꿈 뒤에서 끝나는 여백은 그 줄바꿈이 있는 줄에 남는다.
        let line_index = if after_box {
            let next = lines.iter().position(|line| line.text.start > start);
            next.or(lines.len().checked_sub(1))
        } else if boundary.after_break || (boundary.is_start && !boundary.follows_space) {
            lines
                .iter()
                .position(|line| line.text.end > boundary.text_index)
        } else {
            lines
                .iter()
                .rposition(|line| line.text.start < boundary.text_index)
        }
        .ok_or_else(|| {
            TextLayoutError::InlineBoxWithoutText(
                boundary.owners.first().copied().unwrap_or(paragraph),
            )
        })?;
        line_advances[line_index] += boundary.width;
        if !line_advances[line_index].is_finite() {
            return Err(TextLayoutError::InvalidGlyphLayout(paragraph));
        }
    }
    Ok(line_advances
        .into_iter()
        .enumerate()
        .filter(|(index, _)| !measured.contains(index))
        .map(|(_, advance)| advance.max(0.0))
        .fold(closing, f32::max))
}

/// 낱말마다 나눈 줄 하나입니다.
struct WordLine {
    text: Range<usize>,
    advance: f32,
    is_indented: bool,
}

/// Chrome은 텍스트 노드가 줄을 나눌 수 있는 자리나 강제 줄바꿈 앞에서 끝나면, 뒤에 이어지는 여백과 글이 없는
/// 요소를 마지막 낱말이 아니라 그 노드의 가장 긴 낱말에 더합니다. 그렇게 잰 너비와, 한꺼번에 잰 줄을 돌려줍니다.
fn closing_edges_on_the_widest_word(
    lines: &[WordLine],
    normalized: &NormalizedText,
    inline_boundaries: &BTreeMap<u64, inline_boxes::InlineBoundary>,
    input: &ParagraphInput,
) -> (f32, BTreeSet<usize>) {
    let mut measured = BTreeSet::new();
    let style = &input.style;
    if !matches!(
        style.white_space,
        WhiteSpaceMode::Normal
            | WhiteSpaceMode::PreLine
            | WhiteSpaceMode::PreWrap
            | WhiteSpaceMode::BreakSpaces
    ) || !matches!(
        style.word_break,
        WordBreakMode::Normal | WordBreakMode::KeepAll | WordBreakMode::BreakAll
    ) || style.overflow_wrap == OverflowWrapMode::Anywhere
    {
        return (0.0, measured);
    }
    let mut closing = BTreeMap::<usize, f32>::new();
    // 앞의 공백과 합쳐진 공백이나 글이 없는 요소, 강제 줄바꿈으로 시작하는 요소의 여백도 앞의 글에 남는다.
    let kept = |item: &&inline_boxes::InlineBoundary| {
        !item.is_start
            || item.follows_space
            || normalized.empties.contains(&item.text_index)
            || normalized.text[item.text_index..].starts_with('\n')
    };
    for boundary in inline_boundaries.values().filter(kept) {
        let end = normalized.before_empties(boundary.text_index);
        *closing.entry(end).or_default() += boundary.width;
    }
    let mut widest = 0.0_f32;
    for (end, edges) in closing {
        // 합쳐진 공백은 앞에 있는 노드가 가진다.
        let sources = normalized.sources.iter();
        let mut sources = sources.filter(|source| !source.paragraph_utf8.is_empty());
        let Some(last) = sources.find(|source| {
            let text = &source.paragraph_utf8;
            text.start < end && end <= text.end
        }) else {
            continue;
        };
        let nodes = normalized
            .sources
            .iter()
            .filter(|other| other.node == last.node);
        let start = nodes.map(|source| source.paragraph_utf8.start).min();
        // 강제 줄바꿈의 앞뒤는 다른 글이다.
        let line_start = normalized.text[..end].rfind('\n').map(|index| index + 1);
        let start = start.unwrap_or(end).max(line_start.unwrap_or(0));
        let words = lines
            .iter()
            .enumerate()
            .filter(|(_, line)| line.text.start < end && start < line.text.end);
        // 글자마다 나누는 문단에서는 공백으로 끝날 때만 마지막 낱말과 떼어 놓는다.
        let mut texts = input.sources.iter();
        let text = texts.find(|source| source.node == last.node);
        let ends_with_space = text.is_some_and(|source| source.text.ends_with([' ', '\n', '\t']));
        let may_end = style.word_break != WordBreakMode::BreakAll || ends_with_space;
        let ends_line = |line: &WordLine| normalized.before_empties(line.text.end) == end;
        let ends_at_a_break = normalized.text[normalized.skip_empties(end)..].starts_with('\n')
            || may_end && lines.iter().any(ends_line);
        if ends_at_a_break && words.clone().count() > 1 {
            // 앞에 여백이나 들여쓰기가 있는 첫 낱말은 따로 잰다.
            let opens = |line: &WordLine| {
                let first = normalized.skip_empties(line.text.start);
                let mut items = inline_boundaries.values().filter(|item| item.width != 0.0);
                let leads = items.any(|item| {
                    let is_before = (line.text.start..=first).contains(&item.text_index);
                    let is_empty =
                        item.empty_element.is_some() && item.text_index > line.text.start;
                    is_before && (item.is_start && !item.follows_space || is_empty)
                });
                leads || line.is_indented
            };
            let first = |line: &WordLine| normalized.skip_empties(line.text.start);
            let whole = words.filter(|(_, line)| start <= first(line) && !opens(line));
            let mut word = 0.0_f32;
            for (index, line) in whole {
                word = word.max(line.advance);
                measured.insert(index);
            }
            widest = widest.max(word + edges);
        }
    }
    (widest, measured)
}

/// 빈 상자 뒤에서 줄을 나누려고 준 너비를 이 글자 범위에서 더한 값입니다.
fn empty_box_advance(
    range: &Range<usize>,
    inline_boundaries: &BTreeMap<u64, inline_boxes::InlineBoundary>,
) -> f32 {
    let empty = inline_boundaries.values().filter(|boundary| {
        let is_empty = boundary.placed.is_some_and(|size| size.width == 0.0);
        is_empty && range.start < boundary.text_index && boundary.text_index <= range.end
    });
    empty.count() as f32 * super::run_styles::EMPTY_BOX_ADVANCE
}

fn max_content_inline_advance(
    layout: &parley::Layout<[u8; 4]>,
    inline_boundaries: &BTreeMap<u64, inline_boxes::InlineBoundary>,
    paragraph: NodeId,
    letter_spacing: f32,
) -> Result<f32, TextLayoutError> {
    let mut max_advance = 0.0_f32;
    for line in layout.lines() {
        let metrics = line.metrics();
        let edges = line.items().filter_map(|item| match item {
            PositionedLayoutItem::InlineBox(item) if item.kind != InlineBoxKind::InFlow => {
                Some(inline_boundaries.get(&item.id)?.width)
            }
            _ => None,
        });
        let advance = super::letter_spacing::visible_line_advance(metrics, letter_spacing)
            + edges.sum::<f32>()
            - empty_box_advance(&line.text_range(), inline_boundaries)
            + metrics.indent;
        if !advance.is_finite() {
            return Err(TextLayoutError::InvalidGlyphLayout(paragraph));
        }
        max_advance = max_advance.max(advance.max(0.0));
    }
    Ok(max_advance)
}

fn min_content_block_size(
    layout: &parley::Layout<[u8; 4]>,
    paragraph: NodeId,
) -> Result<f32, TextLayoutError> {
    let mut block_size = 0.0;
    for line in layout.lines() {
        if !line.text_range().is_empty() {
            block_size += line.metrics().line_height;
        }
        if !block_size.is_finite() {
            return Err(TextLayoutError::InvalidGlyphLayout(paragraph));
        }
    }
    Ok(block_size)
}
