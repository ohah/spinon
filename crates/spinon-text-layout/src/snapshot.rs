use std::{ops::Range, sync::Arc};

use spinon_core::{NodeId, TextOrientation, WritingMode};

use crate::{
    FontStyleMode, LigatureMode, LineBreakMode, OverflowWrapMode, TextDirection, TextTransformMode,
    WhiteSpaceMode,
};

/// 같은 font registry 입력에서 생성한 revision입니다.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct FontRegistryRevision(pub u64);

/// 같은 font registry가 복제된 engine 사이에서 공유하는 identity입니다.
#[derive(Clone, Debug)]
pub(crate) struct FontRegistryToken(Arc<()>);

impl FontRegistryToken {
    pub(crate) fn new() -> Self {
        Self(Arc::new(()))
    }

    pub(crate) fn matches(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

/// shaped run에서 보존한 글꼴 metrics입니다.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FontMetricsSnapshot {
    pub ascent: f32,
    pub descent: f32,
    pub leading: f32,
}

/// 원본 DOM UTF-16 범위와 공백 변환 후 UTF-8 범위의 연결입니다.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TextSourceRange {
    pub node: NodeId,
    pub source_utf16: Range<usize>,
    pub paragraph_utf8: Range<usize>,
    pub inline_ancestors: Vec<NodeId>,
}

impl TextSourceRange {
    /// 글이 없는 인라인 요소입니다. 이런 요소는 자신이 글을 가진 것으로 적혀 있습니다.
    pub fn is_empty_element(&self) -> bool {
        self.inline_ancestors.last() == Some(&self.node)
    }
}

/// CSS px 단위의 line content bounds입니다.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TextRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// 한 줄의 line box, 실제 shaped advance, 사용된 `text-indent`입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct TextLine {
    pub text_range: Range<usize>,
    pub advance: f32,
    pub indent: f32,
    pub hanging_advance: f32,
    /// 정렬한 뒤 보이는 내용의 왼쪽 끝입니다. 줄 끝에서 접히거나 매달린 공백은 뺍니다.
    pub visible_x: f32,
    /// 보이는 내용의 너비입니다. 양쪽 맞춤으로 늘린 공백을 포함합니다.
    pub visible_width: f32,
    pub line_top: f32,
    pub line_height: f32,
    pub baseline: f32,
}

/// 한 grapheme/ligature cluster에 귀속한 실제 glyph입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct TextGlyph {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub advance: f32,
    /// 이 glyph를 소유하는 grapheme 또는 ligature의 paragraph UTF-8 범위입니다.
    pub cluster_text_range: Range<usize>,
    /// 이 shaped cluster에 기여한 원본 DOM UTF-16 범위입니다.
    pub sources: Vec<TextSourceRange>,
}

/// 한 줄 안의 shaped font run입니다.
#[derive(Clone, Debug)]
pub struct TextRun {
    pub line_index: usize,
    pub text_range: Range<usize>,
    pub cluster_range: Range<usize>,
    /// shaper가 이 run에 선택한 Bidi 방향입니다.
    pub is_rtl: bool,
    /// ParagraphStyle 또는 가장 안쪽 inline owner가 요청한 family입니다.
    pub font_family: String,
    pub font_size: f32,
    pub font_weight: f32,
    pub font_style: FontStyleMode,
    /// Paragraph top 기준 run baseline과 inline text box line-height입니다.
    pub baseline: f32,
    pub line_height: f32,
    pub font_metrics: FontMetricsSnapshot,
    /// Parley가 이 face에 선택한 variation coordinates입니다.
    pub(crate) normalized_coords: Vec<i16>,
    /// Parley가 선택한 face가 요청 굵기보다 가벼울 때의 faux bold입니다.
    pub(crate) synthesis_embolden: bool,
    /// Parley가 선택한 face에 적용할 faux oblique 각도입니다.
    pub(crate) synthesis_skew_degrees: Option<f32>,
    pub sources: Vec<TextSourceRange>,
    pub glyphs: Vec<TextGlyph>,
    pub(crate) font_data: parley::FontData,
}

impl PartialEq for TextRun {
    fn eq(&self, other: &Self) -> bool {
        self.line_index == other.line_index
            && self.text_range == other.text_range
            && self.cluster_range == other.cluster_range
            && self.is_rtl == other.is_rtl
            && self.font_family == other.font_family
            && self.font_size == other.font_size
            && self.font_weight == other.font_weight
            && self.font_style == other.font_style
            && self.baseline == other.baseline
            && self.line_height == other.line_height
            && self.font_metrics == other.font_metrics
            && self.normalized_coords == other.normalized_coords
            && self.synthesis_embolden == other.synthesis_embolden
            && self.synthesis_skew_degrees == other.synthesis_skew_degrees
            && self.sources == other.sources
            && self.glyphs == other.glyphs
            && self.font_data.index == other.font_data.index
            && self.font_data.data.data() == other.font_data.data.data()
    }
}

/// span 또는 text node의 한 줄 조각입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct InlineFragment {
    pub node: NodeId,
    pub line_index: usize,
    pub rect: TextRect,
}

/// 인라인 요소가 한 줄에서 차지하는 테두리 상자입니다.
///
/// 방향이 다른 글이 섞이면 한 줄에서도 여러 조각으로 나뉩니다.
#[derive(Clone, Debug, PartialEq)]
pub struct InlineBoxFragment {
    pub node: NodeId,
    pub line_index: usize,
    pub rect: TextRect,
    /// 문단의 위쪽 끝에서 요소의 기준선까지의 거리
    pub baseline: f32,
    /// 요소의 왼쪽과 오른쪽 끝이 이 조각에 있는지 나타냅니다. 줄이 바뀐 쪽에는 테두리와 안쪽 여백이 없습니다.
    pub has_left_edge: bool,
    pub has_right_edge: bool,
    /// 이 조각의 왼쪽과 오른쪽에 있는 바깥 여백
    pub margins: [f32; 2],
    /// 이 조각의 왼쪽과 오른쪽에 있는 테두리와 안쪽 여백을 더한 너비
    pub insets: [f32; 2],
    /// 이 상자 위에 처음 그리는 글자입니다. `runs`의 번호와 그 안의 글자 번호입니다.
    pub first_glyph: (usize, usize),
    /// 이 상자보다 먼저 그리는 `placed_boxes`의 개수입니다.
    pub placed_boxes_before: usize,
}

/// 글 사이에 한 글자처럼 놓은 상자의 자리입니다. 바깥 여백까지 더한 크기를 씁니다.
#[derive(Clone, Debug, PartialEq)]
pub struct PlacedParagraphBox {
    pub node: NodeId,
    pub line_index: usize,
    pub rect: TextRect,
    /// `rect`에 들어 있는 왼쪽 여백
    pub margin_left: f32,
    pub text_range: Range<usize>,
    pub is_rtl: bool,
    /// 이 상자 다음에 그리는 글자입니다. `runs`의 번호와 그 안의 글자 번호입니다.
    pub next_glyph: (usize, usize),
}

/// 한 줄에서 같은 텍스트 노드의 글자가 같은 방향으로 이어지는 구간입니다.
///
/// 양쪽 맞춤으로 넓어진 공백과 보존한 공백을 포함하고, 줄 끝에서 접힌 공백은 뺍니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextNodeFragment {
    pub x: f32,
    pub width: f32,
    /// `runs`의 번호와 그 안의 글자 번호입니다.
    pub first_glyph: (usize, usize),
    pub last_glyph: (usize, usize),
}

/// 같은 paragraph와 font registry에서 계산한 CSS intrinsic inline sizes입니다.
#[derive(Clone, Debug)]
pub struct TextIntrinsicInlineSizes {
    paragraph: NodeId,
    font_registry_revision: FontRegistryRevision,
    font_registry_token: FontRegistryToken,
    min_content: f32,
    max_content: f32,
    min_content_height: f32,
    max_content_height: f32,
}

/// Writing mode의 inline/block 축에서 측정한 CSS px intrinsic 크기입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LogicalIntrinsicSize {
    pub inline_px: f32,
    pub block_px: f32,
}

/// 같은 paragraph와 font registry에서 계산한 논리축 min/max-content 크기입니다.
#[derive(Clone, Debug)]
pub struct TextIntrinsicLogicalSizes {
    paragraph: NodeId,
    font_registry_revision: FontRegistryRevision,
    font_registry_token: FontRegistryToken,
    writing_mode: WritingMode,
    text_orientation: TextOrientation,
    min_content: LogicalIntrinsicSize,
    max_content: LogicalIntrinsicSize,
}

impl TextIntrinsicLogicalSizes {
    pub(crate) fn new(
        paragraph: NodeId,
        font_registry_revision: FontRegistryRevision,
        font_registry_token: FontRegistryToken,
        writing_mode: WritingMode,
        text_orientation: TextOrientation,
        min_content: LogicalIntrinsicSize,
        max_content: LogicalIntrinsicSize,
    ) -> Self {
        Self {
            paragraph,
            font_registry_revision,
            font_registry_token,
            writing_mode,
            text_orientation,
            min_content,
            max_content,
        }
    }

    pub const fn paragraph(&self) -> NodeId {
        self.paragraph
    }

    pub const fn font_registry_revision(&self) -> FontRegistryRevision {
        self.font_registry_revision
    }

    pub const fn writing_mode(&self) -> WritingMode {
        self.writing_mode
    }

    pub const fn text_orientation(&self) -> TextOrientation {
        self.text_orientation
    }

    /// 두 결과가 같은 font registry의 같은 revision에서 계산됐는지 비교합니다.
    pub fn uses_same_font_registry_revision(&self, other: &Self) -> bool {
        self.font_registry_revision == other.font_registry_revision
            && self.font_registry_token.matches(&other.font_registry_token)
    }

    pub const fn min_content(&self) -> LogicalIntrinsicSize {
        self.min_content
    }

    pub const fn max_content(&self) -> LogicalIntrinsicSize {
        self.max_content
    }
}

impl PartialEq for TextIntrinsicLogicalSizes {
    fn eq(&self, other: &Self) -> bool {
        self.paragraph == other.paragraph
            && self.uses_same_font_registry_revision(other)
            && self.writing_mode == other.writing_mode
            && self.text_orientation == other.text_orientation
            && self.min_content == other.min_content
            && self.max_content == other.max_content
    }
}

impl TextIntrinsicInlineSizes {
    pub(crate) fn new(
        paragraph: NodeId,
        font_registry_revision: FontRegistryRevision,
        font_registry_token: FontRegistryToken,
        min_content: f32,
        max_content: f32,
        min_content_height: f32,
        max_content_height: f32,
    ) -> Self {
        Self {
            paragraph,
            font_registry_revision,
            font_registry_token,
            min_content,
            max_content,
            min_content_height,
            max_content_height,
        }
    }

    pub const fn paragraph(&self) -> NodeId {
        self.paragraph
    }

    pub const fn font_registry_revision(&self) -> FontRegistryRevision {
        self.font_registry_revision
    }

    /// 두 결과가 같은 font registry의 같은 revision에서 계산됐는지 비교합니다.
    pub fn uses_same_font_registry_revision(&self, other: &Self) -> bool {
        self.font_registry_revision == other.font_registry_revision
            && self.font_registry_token.matches(&other.font_registry_token)
    }

    pub const fn min_content(&self) -> f32 {
        self.min_content
    }

    pub const fn max_content(&self) -> f32 {
        self.max_content
    }

    pub const fn min_content_height(&self) -> f32 {
        self.min_content_height
    }

    pub const fn max_content_height(&self) -> f32 {
        self.max_content_height
    }

    /// 화면의 픽셀로 잰 크기를 CSS px로 바꿉니다.
    pub(crate) fn with_widths(mut self, change: impl Fn(f32) -> f32) -> Self {
        self.min_content = change(self.min_content);
        self.max_content = change(self.max_content);
        self
    }

    pub(crate) fn divided_by(mut self, device_scale_factor: f32) -> Self {
        self.min_content /= device_scale_factor;
        self.max_content /= device_scale_factor;
        self.min_content_height /= device_scale_factor;
        self.max_content_height /= device_scale_factor;
        self
    }

    pub(crate) fn to_logical_sizes(
        &self,
        writing_mode: WritingMode,
        text_orientation: TextOrientation,
    ) -> TextIntrinsicLogicalSizes {
        TextIntrinsicLogicalSizes::new(
            self.paragraph,
            self.font_registry_revision,
            self.font_registry_token.clone(),
            writing_mode,
            text_orientation,
            LogicalIntrinsicSize {
                inline_px: self.min_content,
                block_px: self.min_content_height,
            },
            LogicalIntrinsicSize {
                inline_px: self.max_content,
                block_px: self.max_content_height,
            },
        )
    }
}

impl PartialEq for TextIntrinsicInlineSizes {
    fn eq(&self, other: &Self) -> bool {
        self.paragraph == other.paragraph
            && self.uses_same_font_registry_revision(other)
            && self.min_content == other.min_content
            && self.max_content == other.max_content
            && self.min_content_height == other.min_content_height
            && self.max_content_height == other.max_content_height
    }
}

/// 글 사이의 한 자리입니다. 문단의 왼쪽 위에서 잰 CSS px입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextCaret {
    /// 앞 글자가 끝난 자리입니다. 글이 없는 줄이면 `None`입니다.
    pub x: Option<f32>,
    /// 이 자리의 글이 오른쪽에서 왼쪽으로 흐릅니다.
    pub is_rtl: bool,
    pub line_top: f32,
    pub line_bottom: f32,
    /// 같은 줄에서 앞에 있는 글자가 없습니다.
    pub starts_line: bool,
    /// 이 줄이 시작하는 글자의 위치입니다.
    pub line_start: usize,
}

/// Taffy measure와 최종 layout이 같은 width에서 사용해야 하는 immutable 결과입니다.
#[derive(Clone, Debug)]
pub struct TextLayoutSnapshot {
    pub paragraph: NodeId,
    pub font_registry_revision: FontRegistryRevision,
    pub(crate) font_registry_token: FontRegistryToken,
    pub available_width: f32,
    pub direction: TextDirection,
    pub line_break: LineBreakMode,
    pub overflow_wrap: OverflowWrapMode,
    pub text_transform: TextTransformMode,
    pub ligatures: LigatureMode,
    pub max_lines: Option<std::num::NonZeroU32>,
    pub width: f32,
    pub height: f32,
    pub text: String,
    pub sources: Vec<TextSourceRange>,
    pub lines: Vec<TextLine>,
    pub runs: Vec<TextRun>,
    pub inline_fragments: Vec<InlineFragment>,
    /// 그리는 순서로 놓은 인라인 요소의 상자
    pub inline_boxes: Vec<InlineBoxFragment>,
    /// 줄마다 왼쪽부터 놓은 이미지와 `inline-block` 상자
    pub placed_boxes: Vec<PlacedParagraphBox>,
    /// 그리는 순서로 놓은 글자 구간
    pub text_fragments: Vec<TextNodeFragment>,
}

impl PartialEq for TextLayoutSnapshot {
    fn eq(&self, other: &Self) -> bool {
        self.paragraph == other.paragraph
            && self.font_registry_revision == other.font_registry_revision
            && self.available_width == other.available_width
            && self.direction == other.direction
            && self.line_break == other.line_break
            && self.overflow_wrap == other.overflow_wrap
            && self.text_transform == other.text_transform
            && self.ligatures == other.ligatures
            && self.max_lines == other.max_lines
            && self.width == other.width
            && self.height == other.height
            && self.text == other.text
            && self.sources == other.sources
            && self.lines == other.lines
            && self.runs == other.runs
            && self.inline_fragments == other.inline_fragments
            && self.inline_boxes == other.inline_boxes
            && self.placed_boxes == other.placed_boxes
            && self.text_fragments == other.text_fragments
    }
}

/// 한 줄에 놓인 글자와 그 글자가 속한 방향입니다.
struct PlacedCluster {
    text: Range<usize>,
    x: f32,
    width: f32,
    is_rtl: bool,
}

impl TextLayoutSnapshot {
    /// 문단의 높이에 넣은 줄입니다. 나머지 줄은 문단의 아래로 넘칩니다.
    pub fn counted_lines(&self) -> &[TextLine] {
        let limit = self
            .max_lines
            .map_or(usize::MAX, |count| count.get() as usize);
        &self.lines[..self.lines.len().min(limit)]
    }

    /// `preceding`에 있는 텍스트 노드와 줄바꿈이 모두 끝난 자리를 찾습니다. 글이 없는 문단에는 자리가
    /// 없습니다.
    ///
    /// 줄 끝에서 접힌 공백은 세지 않습니다. `white_space`가 줄을 나눌 수 있는 글이면, 줄 끝의 공백이나
    /// 마지막 낱말이 줄에 들어가지 않고 바로 뒤에서 줄이 나뉘면 자리는 다음 줄의 처음입니다. 앞의 글과 이 자리 사이에서
    /// 시작하는 요소가 있으면(`opens`) 줄이 나뉠 때 언제나 다음 줄로 넘어갑니다.
    pub fn caret_after(
        &self,
        preceding: &[NodeId],
        white_space: WhiteSpaceMode,
        opens: bool,
    ) -> Option<TextCaret> {
        let ended = self.sources.iter();
        let ended = ended.filter(|source| preceding.contains(&source.node));
        let end = ended.map(|source| source.paragraph_utf8.end).max();
        let end = end.unwrap_or(0);
        let before = &self.text[..end];
        let is_rtl = self.direction == TextDirection::Rtl;
        let line = if before.is_empty() || before.ends_with('\n') {
            None
        } else {
            let mut lines = self.lines.iter().enumerate();
            let line = lines.rfind(|(_, line)| line.text_range.start < end);
            line.filter(|(index, line)| {
                !white_space.wraps() || !self.breaks_after(*index, line, end, opens)
            })
        };
        let Some((index, line)) = line else {
            let next = self.lines.iter().find(|line| line.text_range.start >= end);
            let Some(line) = next else {
                // 마지막 줄바꿈 뒤에 글자가 없으면 줄도 없다.
                let last = self.lines.last()?;
                let bottom = last.line_top + last.line_height;
                return Some(TextCaret {
                    x: None,
                    is_rtl,
                    line_top: bottom,
                    line_bottom: bottom,
                    starts_line: true,
                    line_start: self.text.len(),
                });
            };
            let right = line.visible_x + line.visible_width;
            return Some(TextCaret {
                x: Some(if is_rtl { right } else { line.visible_x }),
                is_rtl,
                line_top: line.line_top,
                line_bottom: line.line_top + line.line_height,
                starts_line: true,
                line_start: line.text_range.start,
            });
        };
        let collapses = !white_space.preserves_spaces();
        let (x, is_rtl) = self.edge_after(index, end, collapses, is_rtl);
        Some(TextCaret {
            x: Some(x),
            is_rtl,
            line_top: line.line_top,
            line_bottom: line.line_top + line.line_height,
            starts_line: false,
            line_start: line.text_range.start,
        })
    }

    /// `end`에서 줄이 나뉘고, 그 앞의 공백이나 낱말이 문단의 너비를 넘었는지 확인합니다.
    fn breaks_after(&self, index: usize, line: &TextLine, end: usize, opens: bool) -> bool {
        let full = self.available_width + 1. / 64.;
        let used = line.indent.max(0.) + line.visible_width;
        // 줄이 나뉘는 자리와의 사이에는 글이 없는 요소가 있어도 된다.
        let empties = self
            .sources
            .iter()
            .filter(|source| source.is_empty_element());
        let after = empties.fold(end, |end, source| {
            let range = &source.paragraph_utf8;
            if range.contains(&end) { range.end } else { end }
        });
        let Some(next) = self.lines.get(index + 1) else {
            return after == self.text.len() && used > full;
        };
        if next.text_range.start != after || opens {
            return next.text_range.start == after;
        }
        let runs = self.runs.iter().filter(|run| run.line_index == index);
        let mut glyphs = runs.flat_map(|run| &run.glyphs);
        let space = glyphs
            .find(|glyph| self.text[..end].ends_with(' ') && glyph.cluster_text_range.end == end);
        let space = space.map_or(0., |glyph| glyph.advance);
        used + space > full
    }

    /// 앞 글자의 끝과, 그 자리에서 글이 흐르는 방향입니다. 앞뒤 글자의 방향이 다르면 문단의 방향을 따릅니다.
    fn edge_after(&self, index: usize, end: usize, collapses: bool, base: bool) -> (f32, bool) {
        let line = &self.lines[index];
        let clusters = |index: usize| {
            let runs = self.runs.iter().filter(move |run| run.line_index == index);
            let glyphs = runs.flat_map(|run| {
                let is_rtl = run.is_rtl;
                let glyphs = run.glyphs.iter();
                glyphs.map(move |glyph| PlacedCluster {
                    text: glyph.cluster_text_range.clone(),
                    x: glyph.x,
                    width: glyph.advance,
                    is_rtl,
                })
            });
            let boxes = self.placed_boxes.iter();
            let boxes = boxes.filter(move |item| item.line_index == index);
            glyphs.chain(boxes.map(|item| PlacedCluster {
                text: item.text_range.clone(),
                x: item.rect.x,
                width: item.rect.width,
                is_rtl: item.is_rtl,
            }))
        };
        let mut placed: Vec<_> = clusters(index)
            .filter(|cluster| cluster.text.end <= end)
            .collect();
        placed.sort_by_key(|cluster| cluster.text.start);
        // 줄 끝에 매달린 공백은 세지 않는다. 그 뒤에서 끝나는 요소의 여백은 앞의 글자에 붙는다.
        let hangs = collapses && line.text_range.end == end;
        while hangs
            && placed.len() > 1
            && placed
                .last()
                .is_some_and(|cluster| self.text[cluster.text.clone()] == *" ")
        {
            placed.pop();
        }
        let [left, right] = [line.visible_x, line.visible_x + line.visible_width];
        let Some(last) = placed.last() else {
            return (if base { right } else { left }, base);
        };
        let following = (index..self.lines.len())
            .flat_map(clusters)
            .filter(|cluster| cluster.text.start >= end)
            .min_by_key(|cluster| cluster.text.start);
        let following = following.map_or(base, |cluster| cluster.is_rtl);
        let is_rtl = if last.is_rtl == following {
            last.is_rtl
        } else {
            base
        };
        // 방향이 다른 글이 앞에 있으면 그 글 전체를 지나간다.
        let passed = placed.iter().rev();
        let passed = passed.take_while(|cluster| cluster.is_rtl == last.is_rtl);
        let passed = passed.take(if last.is_rtl == is_rtl { 1 } else { usize::MAX });
        let edges = passed.map(|cluster| (cluster.x, cluster.x + cluster.width));
        let x = if is_rtl {
            edges.map(|(start, _)| start).fold(right, f32::min)
        } else {
            edges.map(|(_, end)| end).fold(left, f32::max)
        };
        (x, is_rtl)
    }
}
