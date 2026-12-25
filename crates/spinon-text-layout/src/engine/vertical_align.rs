//! 줄마다 인라인 요소와 상자를 `vertical-align`에 맞춰 위아래로 놓습니다.
//!
//! 줄을 나누는 데는 높이가 필요하지 않습니다. 그래서 줄을 나눈 뒤에 줄의 높이와 기준선을 구합니다.

use std::{cmp::Reverse, collections::BTreeMap, ops::Range};

use parley::{layout::Line, style::Brush};
use spinon_core::NodeId;

use super::{TextLayoutEngine, inline_boxes::InlineRange, run_styles};
use crate::{
    InlineEdges, InlineRunStyle, ParagraphInput, TextLayoutError, VerticalAlign,
    normalize::NormalizedText,
};

/// 기준선의 위와 아래로 차지하는 높이입니다.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Extent {
    ascent: f32,
    descent: f32,
}

impl Extent {
    fn of_font(font: &parley::FontMetrics) -> Self {
        Self {
            ascent: font.ascent.round(),
            descent: font.descent.round(),
        }
    }

    /// 글자의 위아래에 줄 높이에서 남는 만큼을 나누어 더합니다.
    fn with_leading(self, line_height: f32) -> Self {
        let ascent = self.ascent + ((line_height - self.height()) / 2.0).floor();
        Self {
            ascent,
            descent: line_height - ascent,
        }
    }

    fn height(self) -> f32 {
        self.ascent + self.descent
    }

    fn lowered(self, distance: f32) -> Self {
        Self {
            ascent: self.ascent - distance,
            descent: self.descent + distance,
        }
    }

    fn union(self, other: Self) -> Self {
        Self {
            ascent: self.ascent.max(other.ascent),
            descent: self.descent.max(other.descent),
        }
    }
}

/// `line-height: normal`이 차지하는 높이입니다.
fn normal_line_height(font: &parley::FontMetrics) -> f32 {
    Extent::of_font(font).height() + font.leading.round()
}

/// 줄에서 `line-height`가 `normal`인 요소와 그 글자를 그린 글꼴입니다. 대체 글꼴도 줄의 높이에 넣습니다.
pub(super) fn normal_fonts<B: Brush>(
    line: &Line<'_, B>,
    input: &ParagraphInput,
    normalized: &NormalizedText,
) -> Vec<(NodeId, parley::FontMetrics)> {
    let mut fonts = Vec::new();
    for run in line.runs() {
        let range = run.text_range();
        let sources = normalized.sources.iter().filter(|source| {
            let text = &source.paragraph_utf8;
            text.start < range.end && range.start < text.end
        });
        for source in sources.filter(|source| !input.boxes.contains_key(&source.node)) {
            let owners = &source.inline_ancestors;
            if run_styles::owner_run_style(input, owners).line_height_is_normal {
                let owner = owners.last().copied().unwrap_or(input.node);
                fonts.push((owner, *run.font_metrics()));
            }
        }
    }
    fonts
}

/// Blink는 줄 안의 길이를 1/64px 단위로 버려서 계산합니다.
fn truncated(value: f32) -> f32 {
    (value * 64.0).trunc() / 64.0
}

/// 요소의 글꼴입니다. 안에 놓은 것의 자리를 정합니다.
#[derive(Clone, Copy, Default)]
struct ElementFont {
    size: f32,
    text: Extent,
    x_height: f32,
}

/// 문단이나 인라인 요소, 글 사이의 상자입니다.
struct Member {
    node: NodeId,
    /// 자기를 둘러싼 요소의 번호
    parent: usize,
    align: VerticalAlign,
    /// 안에 놓은 것을 빼고 자기가 차지하는 크기
    extent: Extent,
    line_height: f32,
    font: ElementFont,
    /// 배경이나 여백이 있어 줄에서 자기 상자를 만드는 요소가, 줄의 끝을 정할 때 차지하는 크기. Chrome은
    /// 글꼴의 높이에 위아래 테두리를 더한 뒤 줄 높이에 맞춘다.
    boxed: Option<Extent>,
    /// 끝나는 글자의 위치와 깊이. 먼저 끝나는 것부터 놓는다.
    end: usize,
    depth: usize,
}

impl VerticalAlign {
    /// 크기가 `extent`인 것을 부모의 기준선에서 내리는 거리입니다. `top`과 `bottom`의 자리는 줄이
    /// 정합니다.
    fn distance_below(self, parent: &ElementFont, extent: Extent, line_height: f32) -> f32 {
        match self {
            Self::Baseline | Self::Top | Self::Bottom => 0.0,
            // 글자 크기의 1/5과 1/3에 1픽셀을 더하는 것은 Blink의 규칙이다.
            Self::Sub => truncated(parent.size / 5.0) + 1.0,
            Self::Super => -truncated(parent.size / 3.0) - 1.0,
            Self::TextTop => extent.ascent - parent.text.ascent,
            Self::TextBottom => parent.text.descent - extent.descent,
            Self::Middle => {
                let center = truncated((extent.ascent - extent.descent) / 2.0);
                // 글자 높이의 절반은 버리지 않고 가장 가까운 1/64px에 맞춘다.
                center - (parent.x_height / 2.0 * 64.0).round() / 64.0
            }
            Self::Length { px, percent } => -truncated(px + percent * line_height),
        }
    }
}

/// 문단의 요소와 상자입니다.
pub(super) struct AlignedParagraph {
    /// 첫째는 문단이고, 바깥 요소가 안쪽 요소보다 앞에 온다.
    members: Vec<Member>,
    indices: BTreeMap<NodeId, usize>,
}

/// 한 줄의 높이와 기준선입니다.
pub(super) struct AlignedLine {
    /// 줄의 위쪽 끝에서 기준선까지의 거리
    pub(super) ascent: f32,
    pub(super) height: f32,
    lowered: BTreeMap<NodeId, f32>,
}

impl AlignedLine {
    /// 줄의 기준선에서 요소나 상자의 기준선까지 내려간 거리입니다.
    pub(super) fn lowered(&self, node: NodeId) -> f32 {
        self.lowered.get(&node).copied().unwrap_or_default()
    }
}

/// 한 줄에 놓은 요소나 상자입니다.
struct Item {
    member: usize,
    align: VerticalAlign,
    /// 자기를 둘러싼 항목의 번호
    parent: usize,
    /// `top`이나 `bottom`인 가장 가까운 바깥 항목. 없으면 문단이다.
    base: usize,
    /// 접힌 공백 말고는 이 줄에 내용이 없는 요소인지 여부
    is_empty: bool,
    /// 안에 놓은 것까지 더한 크기
    extent: Extent,
    /// 부모의 기준선에서, `top`과 `bottom`이면 `base`의 기준선에서 내려간 거리
    lowered: f32,
}

impl Item {
    fn is_edge(&self) -> bool {
        matches!(self.align, VerticalAlign::Top | VerticalAlign::Bottom)
    }
}

/// 한 줄에 있는 글과 상자입니다.
pub(super) struct LineContent<'a> {
    /// 줄이 끝나는 글자의 위치
    pub(super) end: usize,
    /// 줄에 있는 요소와, 접힌 공백 말고도 내용이 있는지 여부
    pub(super) elements: BTreeMap<NodeId, bool>,
    pub(super) boxes: Vec<NodeId>,
    /// `normal_fonts`의 결과
    pub(super) fonts: &'a [(NodeId, parley::FontMetrics)],
}

impl TextLayoutEngine {
    /// 글 사이의 상자나 기준선에 맞추지 않는 요소가 있는 문단에서만 크기를 구합니다. 나머지 문단의 줄 높이는
    /// Parley가 구합니다.
    pub(super) fn aligned_paragraph(
        &mut self,
        input: &ParagraphInput,
        normalized: &NormalizedText,
        ranges: &[InlineRange],
    ) -> Result<Option<AlignedParagraph>, TextLayoutError> {
        // 요소의 여백이나 글이 없는 요소는 Parley에 크기가 없는 상자로 넣는다.
        let has_items = !ranges.is_empty();
        let base = super::run_styles::owner_run_style(input, &[]);
        let same_height = |style: &InlineRunStyle| {
            style.font_family == base.font_family
                && style.font_size == base.font_size
                && style.font_weight == base.font_weight
                && style.font_style == base.font_style
                && style.line_height == base.line_height
                && style.line_height_is_normal == base.line_height_is_normal
        };
        if input.vertical_aligns.aligns.is_empty()
            && input.boxes.is_empty()
            && input.inline_run_styles.values().all(same_height)
            && !(has_items && self.is_tighter_than_text(&base))
        {
            return Ok(None);
        }
        let mut fonts = Vec::<(InlineRunStyle, parley::FontMetrics)>::new();
        let mut member = |style: InlineRunStyle, node, parent, end, depth, border: InlineEdges| {
            let known = fonts.iter().find(|(other, _)| *other == style);
            let font = match known {
                Some((_, font)) => *font,
                None => self
                    .first_font_metrics(&style)
                    .ok_or(TextLayoutError::InvalidGlyphLayout(input.node))?,
            };
            let text = Extent::of_font(&font);
            let line_height = if style.line_height_is_normal {
                normal_line_height(&font)
            } else {
                style.line_height
            };
            let member = Member {
                node,
                parent,
                align: input
                    .vertical_aligns
                    .aligns
                    .get(&node)
                    .copied()
                    .unwrap_or_default(),
                extent: text.with_leading(line_height),
                line_height,
                font: ElementFont {
                    size: style.font_size,
                    text,
                    // x의 높이가 적혀 있지 않은 글꼴에서는 브라우저처럼 어림한다.
                    x_height: font.x_height.unwrap_or(text.ascent * 0.56),
                },
                boxed: input.vertical_aligns.boxed.contains(&node).then(|| {
                    let bordered = Extent {
                        ascent: text.ascent + border.top,
                        descent: text.descent + border.bottom,
                    };
                    bordered.with_leading(line_height)
                }),
                end,
                depth,
            };
            fonts.push((style, font));
            Ok::<_, TextLayoutError>(member)
        };
        let no_border = InlineEdges::default();
        let base = run_styles::owner_run_style(input, &[]);
        let mut members = vec![member(base, input.node, 0, usize::MAX, 0, no_border)?];
        let mut indices = BTreeMap::from([(input.node, 0)]);
        for range in ranges {
            let owners = range.owners();
            let depth = owners.len();
            let parent = depth
                .checked_sub(2)
                .map_or(0, |outer| indices[&owners[outer]]);
            let style = run_styles::owner_run_style(input, owners);
            indices.insert(range.node, members.len());
            let border = range.style.border;
            members.push(member(
                style,
                range.node,
                parent,
                range.text.end,
                depth,
                border,
            )?);
        }
        for source in &normalized.sources {
            let Some(size) = input.boxes.get(&source.node) else {
                continue;
            };
            let owners = &source.inline_ancestors;
            let parent = owners.last().map_or(0, |owner| indices[owner]);
            // 상자의 `line-height`가 문단과 다르면 상자의 글꼴도 따로 받는다.
            let style = input.inline_run_styles.get(&source.node).cloned();
            let style = style.unwrap_or_else(|| run_styles::owner_run_style(input, owners));
            let end = source.paragraph_utf8.end;
            let own = member(style, source.node, parent, end, usize::MAX, no_border)?;
            indices.insert(source.node, members.len());
            members.push(Member {
                extent: Extent {
                    ascent: size.ascent,
                    descent: size.descent,
                },
                ..own
            });
        }
        Ok(Some(AlignedParagraph { members, indices }))
    }
}

impl TextLayoutEngine {
    /// 줄이 낮아서 글자의 위나 아래가 기준선을 넘어 줄어드는지 여부입니다. Parley는 크기가 없는 상자가 있는 줄을
    /// 기준선보다 줄이지 않습니다.
    fn is_tighter_than_text(&mut self, style: &InlineRunStyle) -> bool {
        let font = self.first_font_metrics(style);
        font.filter(|_| !style.line_height_is_normal)
            .is_some_and(|font| {
                let extent = Extent::of_font(&font).with_leading(style.line_height);
                extent.ascent < 0.0 || extent.descent < 0.0
            })
    }
}

impl AlignedParagraph {
    /// 줄에 놓은 요소와 상자의 자리를 정합니다.
    pub(super) fn line(&self, content: &LineContent<'_>) -> AlignedLine {
        let mut items = self.items(content);
        // 먼저 끝나는 것부터 크기를 더한다. `top`과 `bottom`은 나머지를 모두 더한 뒤에 맞춘다.
        let mut order: Vec<_> = (0..items.len()).collect();
        order.sort_by_key(|&place| {
            let own = &self.members[items[place].member];
            (own.end.min(content.end + 1), Reverse(own.depth))
        });
        let mut edges = vec![Vec::new(); items.len()];
        let mut boxed = BoxedElements {
            extents: Vec::new(),
            inside: vec![None; items.len()],
        };
        for place in order {
            let waiting = std::mem::take(&mut edges[place]);
            place_edges(&mut items, place, &waiting, &mut boxed);
            if place == 0 {
                break;
            }
            let item = &items[place];
            let own = &self.members[item.member];
            let parent = item.parent;
            if item.is_edge() {
                edges[item.base].push(place);
                boxed.close(place, parent, None);
                continue;
            }
            let extent = item.extent;
            let font = &self.members[own.parent].font;
            let distance = item.align.distance_below(font, extent, own.line_height);
            boxed.close(place, parent, own.boxed.filter(|_| !item.is_empty));
            boxed.lower(place, distance);
            items[place].lowered = distance;
            items[parent].extent = items[parent].extent.union(extent.lowered(distance));
        }

        let mut lowered = BTreeMap::new();
        for place in 1..items.len() {
            let item = &items[place];
            // Chrome은 줄의 끝에 맞춘 것도 자기를 둘러싼 요소가 움직인 만큼 함께 옮긴다.
            let distance = items[item.parent].lowered + item.lowered;
            lowered.insert(self.members[item.member].node, distance);
            items[place].lowered = distance;
        }
        AlignedLine {
            ascent: items[0].extent.ascent,
            height: items[0].extent.height(),
            lowered,
        }
    }

    /// 줄에 놓은 항목입니다. 첫째는 문단이고, 바깥 요소가 안쪽 요소보다 앞에 옵니다.
    fn items(&self, content: &LineContent<'_>) -> Vec<Item> {
        let nodes = content.elements.keys().chain(&content.boxes);
        let mut on_line: Vec<_> = nodes.map(|node| self.indices[node]).collect();
        on_line.push(0);
        on_line.sort_unstable();
        on_line.dedup();
        let place_of = |member: usize| {
            let place = on_line.binary_search(&member);
            place.expect("줄에 있는 요소의 바깥 요소도 그 줄에 있다")
        };
        let mut items = Vec::<Item>::with_capacity(on_line.len());
        for &member in &on_line {
            let own = &self.members[member];
            let parent = place_of(own.parent);
            let base = match items.get(parent) {
                Some(outer) if outer.is_edge() => parent,
                Some(outer) => outer.base,
                None => 0,
            };
            // Chrome은 접힌 공백만 남기고 다음 줄로 이어지는 요소를 이 줄에서는 옮기지 않는다. 자기 상자를
            // 만드는 요소는 옮긴다.
            let is_empty = content.elements.get(&own.node) == Some(&false);
            let stays = own.end > content.end && own.boxed.is_none() && is_empty;
            items.push(Item {
                member,
                align: if stays {
                    VerticalAlign::Baseline
                } else {
                    own.align
                },
                parent,
                base,
                is_empty,
                extent: own.extent,
                lowered: 0.0,
            });
        }
        for (node, font) in content.fonts {
            let item = &mut items[place_of(self.indices[node])];
            let used = Extent::of_font(font).with_leading(normal_line_height(font));
            item.extent = item.extent.union(used);
        }
        items
    }
}

/// 자기 상자를 만드는 요소 가운데 이미 끝난 것입니다.
struct BoxedElements {
    /// 끝난 순서로 놓은 요소의 `Member::boxed`를 지금 놓인 자리로 옮긴 것
    extents: Vec<Extent>,
    /// 항목마다 그 안에서 끝난 요소가 `extents`에서 차지하는 범위
    inside: Vec<Option<Range<usize>>>,
}

impl BoxedElements {
    /// 항목이 끝났음을 적습니다. `own`은 자기 상자를 만드는 요소의 줄 높이입니다.
    fn close(&mut self, place: usize, parent: usize, own: Option<Extent>) {
        // 안쪽 요소가 바깥 요소보다 먼저 끝나므로 한 요소에서 끝난 것은 이어져 있다.
        let start = self.inside[place]
            .as_ref()
            .map_or(self.extents.len(), |range| range.start);
        self.extents.extend(own);
        let range = start..self.extents.len();
        self.inside[parent].get_or_insert(range.clone());
        self.inside[place] = Some(range);
    }

    fn lower(&mut self, place: usize, distance: f32) {
        let range = self.inside[place].clone().unwrap_or_default();
        for extent in &mut self.extents[range] {
            *extent = extent.lowered(distance);
        }
    }
}

/// 줄의 위쪽 끝이나 아래쪽 끝에 맞추는 항목을 놓습니다. 나머지보다 높은 항목이 있으면 가장 높은 항목이 맞추는
/// 쪽을 그대로 두고 반대쪽으로 줄을 넓힙니다.
///
/// Chrome은 자기 상자를 만드는 요소가 줄의 끝에 맞춘 것 안에 있어도 그 요소의 줄 높이를 나머지에 넣습니다.
fn place_edges(items: &mut [Item], place: usize, edges: &[usize], boxed: &mut BoxedElements) {
    if edges.is_empty() {
        return;
    }
    let own = boxed
        .extents
        .iter()
        .fold(items[place].extent, |own, other| own.union(*other));
    let mut line = own;
    for item in edges.iter().map(|&edge| &items[edge]) {
        let height = item.extent.height();
        if height <= line.height() {
            continue;
        }
        line = if item.align == VerticalAlign::Top {
            Extent {
                ascent: own.ascent,
                descent: height - own.ascent,
            }
        } else {
            Extent {
                ascent: height - own.descent,
                descent: own.descent,
            }
        };
    }
    for &edge in edges {
        let extent = items[edge].extent;
        let distance = if items[edge].align == VerticalAlign::Top {
            extent.ascent - line.ascent
        } else {
            line.descent - extent.descent
        };
        items[edge].lowered = distance;
        boxed.lower(edge, distance);
        items[place].extent = items[place].extent.union(extent.lowered(distance));
    }
}
