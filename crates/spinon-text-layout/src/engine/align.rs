use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Range,
};

use parley::layout::Line;

use crate::{BOX_CHARACTER, TextAlignMode, WhiteSpaceMode};

use super::{inline_boxes::InlineRange, run_styles::EMPTY_BOX_ADVANCE};

/// 좌표를 비교할 때 누적된 부동소수점 오차로 보는 크기입니다.
pub(super) const EPSILON: f32 = 1.0e-3;

/// 줄을 정렬하는 데 필요한 문단의 값입니다.
pub(super) struct Alignment<'a> {
    pub(super) align: TextAlignMode,
    pub(super) white_space: WhiteSpaceMode,
    pub(super) rtl: bool,
    pub(super) available_width: f32,
    /// 글이 없는 요소를 나타내는 공백의 위치
    pub(super) empties: &'a BTreeSet<usize>,
}

/// 정렬한 줄에서 글자와 인라인 상자가 놓이는 자리입니다.
pub(super) struct PlacedLine {
    /// 줄 끝의 공백을 뺀 내용의 너비입니다. 양쪽 맞춤으로 늘린 만큼은 뺍니다.
    pub(super) advance: f32,
    pub(super) visible_x: f32,
    pub(super) visible_width: f32,
    /// Parley 좌표에서 이 지점부터 오른쪽에 있는 내용을 옮기는 거리입니다.
    moves: Vec<(f32, f32)>,
    /// 글자 범위의 시작 위치마다 놓은 자리입니다.
    clusters: BTreeMap<usize, PlacedCluster>,
    /// 인라인 요소가 이 줄에서 차지하는 자리입니다. 그리는 순서로 놓습니다.
    pub(super) boxes: Vec<PlacedBox>,
    /// 왼쪽부터 놓은 글자의 시작 위치
    pub(super) order: Vec<usize>,
}

/// 인라인 요소가 한 줄에서 이어서 차지하는 자리입니다.
pub(super) struct PlacedBox {
    /// `InlineRange` 목록의 번호
    pub(super) range: usize,
    pub(super) left: f32,
    pub(super) right: f32,
    pub(super) has_left_edge: bool,
    pub(super) has_right_edge: bool,
    /// 왼쪽부터 놓은 글자 가운데 이 상자에 들어가는 글자의 시작 위치
    pub(super) clusters: Vec<usize>,
}

/// 정렬하면서 글자 하나를 옮기고 넓힌 크기입니다.
#[derive(Clone, Copy, Default)]
pub(super) struct PlacedCluster {
    /// Parley 좌표에 더할 거리입니다.
    pub(super) shift: f32,
    /// 양쪽 맞춤이 글자의 왼쪽과 오른쪽에 더한 너비입니다.
    pub(super) before: f32,
    pub(super) after: f32,
    /// 줄 끝에서 접혀 자리를 차지하지 않는 공백입니다.
    pub(super) collapsed: bool,
}

struct Cluster {
    is_rtl: bool,
    /// 너비가 없는 요소와 글자의 자리가 같을 때, 왼쪽에 놓는 순서
    rank: u8,
    text: Range<usize>,
    x: f32,
    width: f32,
}

impl PlacedLine {
    /// `soft_wrapped`는 강제 줄바꿈이나 문단의 끝이 아닌 곳에서 끝난 줄입니다.
    /// `visible_advance`는 Parley가 줄 밖에 매단 공백을 이미 뺀 너비입니다.
    pub(super) fn new<B: parley::style::Brush>(
        line: &Line<'_, B>,
        text: &str,
        paragraph: &Alignment<'_>,
        soft_wrapped: bool,
        visible_advance: f32,
        ranges: &[InlineRange],
    ) -> Option<Self> {
        let metrics = line.metrics();
        let rtl = paragraph.rtl;
        let left = metrics.offset + if rtl { metrics.hanging_advance } else { 0.0 };
        let mut clusters = clusters(line)?;
        place_empties(&mut clusters, paragraph.empties, text);
        clusters.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.rank.cmp(&b.rank)));

        let end = hanging_start(line, text, paragraph.white_space, soft_wrapped);
        let trailing = |cluster: &Cluster| cluster.text.start >= end;
        let collapses = paragraph.white_space != WhiteSpaceMode::PreWrap;
        let edges = LineEdges::new(&clusters, line.text_range(), (end, collapses), rtl, ranges);
        let mut moves = Vec::new();
        let mut advance = visible_advance + edges.total;
        if !soft_wrapped && !collapses && edges.total != 0.0 {
            // 강제로 끝난 줄의 보존한 공백은 상자를 넘은 만큼만 매단다. Parley는 요소의 여백을
            // 알지 못하므로 다시 계산한다.
            advance += metrics.hanging_advance;
            let outside = advance + metrics.indent - paragraph.available_width;
            let spaces = trailing_spaces_width(&clusters, &line.text_range(), text);
            advance -= outside.clamp(0.0, spaces);
        }
        for cluster in &clusters {
            if cluster.width == EMPTY_BOX_ADVANCE
                && first_char(text, cluster.text.start) == Some(BOX_CHARACTER)
            {
                moves.push((cluster.x + cluster.width, -cluster.width));
                advance -= cluster.width;
            }
        }
        if metrics.hanging_advance == 0.0 {
            for cluster in clusters.iter().filter(|cluster| trailing(cluster)) {
                moves.push((cluster.x + cluster.width, -cluster.width));
                advance -= cluster.width;
            }
        }

        let space = paragraph.available_width - metrics.indent - advance;
        let visible: Vec<_> = clusters
            .iter()
            .filter(|cluster| !trailing(cluster))
            .collect();
        let mut gaps: Vec<_> = visible
            .windows(2)
            .filter_map(|pair| {
                if paragraph.empties.contains(&pair[0].text.start) {
                    return None;
                }
                let side = stretched_side(text, &pair[0].text, &pair[1].text)?;
                Some((pair[0].x + pair[0].width, side))
            })
            .collect();
        if rtl {
            // 줄 끝에 남긴 공백도 넓힌다. 공백으로 시작하는 줄은 넓힐 곳을 하나 줄인다.
            let is_space = |start| {
                let character = first_char(text, start);
                matches!(character, Some(' ' | '\u{a0}')) && !paragraph.empties.contains(&start)
            };
            if let Some(last) = visible.last().filter(|last| is_space(last.text.start)) {
                gaps.push((last.x + last.width, Side::After(last.text.start)));
            }
            if is_space(line.text_range().start) {
                gaps.pop();
            }
        }
        let justified = paragraph.align == TextAlignMode::Justify
            && soft_wrapped
            && space > 0.0
            && !gaps.is_empty();
        let mut widened = BTreeMap::<usize, PlacedCluster>::new();
        let (visible_x, visible_width) = if justified {
            let stretch = space / gaps.len() as f32;
            for (x, side) in gaps {
                moves.push((x, stretch));
                match side {
                    Side::After(start) => widened.entry(start).or_default().after = stretch,
                    Side::Before(start) => widened.entry(start).or_default().before = stretch,
                }
            }
            let start = if rtl { 0.0 } else { metrics.indent };
            (start, advance + space)
        } else {
            let start = visible_start(paragraph.align, rtl, metrics.indent, space);
            (start, advance)
        };
        moves.push((f32::NEG_INFINITY, visible_x - left));

        // 매달린 공백은 줄 끝에서 바깥쪽으로 차례대로 놓는다.
        let mut hanging: Vec<_> = clusters
            .iter()
            .filter(|cluster| trailing(cluster))
            .collect();
        hanging.sort_by_key(|cluster| cluster.text.start);
        let mut outside = 0.0;
        let mut hanging_x = BTreeMap::new();
        for cluster in hanging {
            let x = if rtl {
                visible_x - outside - cluster.width
            } else {
                visible_x + visible_width + outside
            };
            hanging_x.insert(cluster.text.start, x);
            // 접힌 공백은 자리를 차지하지 않는다.
            outside += if collapses { 0.0 } else { cluster.width };
        }

        let mut line = Self {
            advance,
            visible_x,
            visible_width,
            moves,
            clusters: BTreeMap::new(),
            boxes: Vec::new(),
            order: Vec::new(),
        };
        line.clusters = clusters
            .iter()
            .map(|cluster| {
                let shift = match hanging_x.get(&cluster.text.start) {
                    Some(x) => x - cluster.x,
                    None => line.shift_at(cluster.x),
                };
                let shift = shift + edges.offset(cluster.text.start);
                let widened = widened.get(&cluster.text.start);
                let placed = PlacedCluster {
                    shift,
                    collapsed: collapses && trailing(cluster),
                    ..widened.copied().unwrap_or_default()
                };
                (cluster.text.start, placed)
            })
            .collect();
        line.boxes = edges.place(&clusters, &line.clusters, ranges);
        line.order = edges.order;
        Some(line)
    }

    /// Parley 좌표 `x`에 있는 인라인 상자를 옮기는 거리입니다.
    pub(super) fn shift_at(&self, x: f32) -> f32 {
        let moves = self.moves.iter();
        moves
            .filter(|(from, _)| x >= *from - EPSILON)
            .map(|(_, distance)| distance)
            .sum()
    }

    /// 이 글자에서 시작하는 묶음을 놓은 자리입니다.
    pub(super) fn cluster(&self, text_start: usize) -> Option<PlacedCluster> {
        self.clusters.get(&text_start).copied()
    }
}

/// 한 줄에 놓는 인라인 요소의 여백과 테두리입니다.
struct LineEdges {
    /// 왼쪽부터 놓은 글자의 시작 위치. 매달린 공백은 줄이 끝나는 쪽에 놓는다.
    order: Vec<usize>,
    groups: Vec<EdgeGroup>,
    /// 시작하는 여백만 이 줄의 끝에 남은 요소의 `InlineRange` 번호. 바깥 요소가 앞에 온다.
    tails: Vec<usize>,
    /// 글자마다 앞에 있는 여백의 너비를 더한 값
    offsets: BTreeMap<usize, f32>,
    total: f32,
    rtl: bool,
}

/// 한 요소의 글자가 이어지는 구간입니다. `order`의 첫 번호와 마지막 번호로 나타냅니다.
struct EdgeGroup {
    range: usize,
    first: usize,
    last: usize,
    has_left: bool,
    has_right: bool,
}

impl LineEdges {
    /// `clusters`는 왼쪽부터 놓은 글자이고 `end`는 줄 끝에 매달린 공백이 시작하는 위치입니다.
    /// `collapses`이면 그 공백은 접혀서 사라집니다.
    fn new(
        clusters: &[Cluster],
        line: Range<usize>,
        (end, collapses): (usize, bool),
        rtl: bool,
        ranges: &[InlineRange],
    ) -> Self {
        let mut order: Vec<_> = clusters.iter().map(|cluster| cluster.text.start).collect();
        let mut hanging: Vec<_> = order
            .iter()
            .copied()
            .filter(|start| *start >= end)
            .collect();
        order.retain(|start| *start < end);
        hanging.sort_unstable();
        if rtl {
            hanging.reverse();
            order.splice(0..0, hanging);
        } else {
            order.extend(hanging);
        }

        let (mut before, mut after) = (vec![0.0; order.len()], vec![0.0; order.len()]);
        let has = |range: &InlineRange, visible: bool| {
            let mut own = order.iter().filter(|start| range.text.contains(start));
            own.any(|start| (!collapses || *start < end) == visible)
        };
        // 이 줄에는 접힌 공백만 있는 요소. 여백은 그 자리에 놓는다.
        let empty = ranges.iter();
        let empty: Vec<_> = empty
            .filter(|range| has(range, false) && !has(range, true))
            .collect();
        let on_previous = |range: &InlineRange| {
            range.detached_start && line.start < range.text.start && range.text.start <= line.end
        };
        let indices = 0..ranges.len();
        let tails: Vec<_> = indices
            .filter(|&index| on_previous(&ranges[index]))
            .collect();
        let mut groups = Vec::new();
        for (index, range) in ranges.iter().enumerate() {
            // 첫 공백이 앞줄에 매달렸으면 다음 글자가 있는 줄에서 시작한다.
            let first = range.text.start + usize::from(range.moved_start);
            let starts = line.contains(&first) && !range.detached_start;
            let ends = line.start < range.text.end && range.text.end <= line.end;
            let (left, right) = if rtl { (ends, starts) } else { (starts, ends) };
            // 접힌 공백은 다른 글자가 없는 요소와 그 바깥 요소의 자리만 정한다.
            let mut outside = empty
                .iter()
                .copied()
                .chain(tails.iter().map(|&tail| &ranges[tail]));
            let keeps_space = !has(range, true) || outside.any(|inner| inner.is_inside(range));
            let begin = groups.len();
            for (position, start) in order.iter().enumerate() {
                let is_visible = !collapses || *start < end;
                if !range.text.contains(start) || !is_visible && !keeps_space {
                    continue;
                }
                match groups[begin..].last_mut() {
                    Some(EdgeGroup { last, .. }) if *last + 1 == position => *last = position,
                    _ => groups.push(EdgeGroup {
                        range: index,
                        first: position,
                        last: position,
                        has_left: false,
                        has_right: false,
                    }),
                }
            }
            if let Some(group) = groups[begin..].first_mut().filter(|_| left) {
                group.has_left = true;
                before[group.first] += range.style.left_edge();
            }
            if let Some(group) = groups[begin..].last_mut().filter(|_| right) {
                group.has_right = true;
                after[group.last] += range.style.right_edge();
            }
        }
        // 줄 끝에 남은 여백은 다른 글자와 여백의 바깥쪽에 놓는다.
        let outside = if rtl {
            before.first_mut()
        } else {
            after.last_mut()
        };
        if let Some(outside) = outside {
            let widths = tails.iter().map(|&index| start_edge(&ranges[index], rtl));
            *outside += widths.sum::<f32>();
        }
        let total = before.iter().chain(&after).sum();
        // 매달린 공백은 보이는 내용의 바깥쪽에 있으므로 줄이 끝나는 쪽부터 잰다.
        let mut passed = 0.0;
        let offsets = order.iter().zip(before.iter().zip(&after));
        let offsets = offsets
            .map(|(&start, (before, after))| {
                passed += before;
                let hangs = start >= end;
                let offset = match (hangs, rtl) {
                    (true, false) => passed - total,
                    _ => passed,
                };
                passed += after;
                (start, offset)
            })
            .collect();
        Self {
            order,
            groups,
            tails,
            offsets,
            total,
            rtl,
        }
    }

    fn offset(&self, text_start: usize) -> f32 {
        self.offsets.get(&text_start).copied().unwrap_or_default()
    }

    /// 요소마다 이어지는 구간의 테두리 상자를 구합니다.
    fn place(
        &self,
        clusters: &[Cluster],
        placed: &BTreeMap<usize, PlacedCluster>,
        ranges: &[InlineRange],
    ) -> Vec<PlacedBox> {
        let sides: BTreeMap<_, _> = clusters
            .iter()
            .map(|cluster| {
                let position = placed[&cluster.text.start];
                let left = cluster.x + position.shift;
                let right = left + cluster.width;
                // 접힌 공백은 보이는 내용에 붙은 쪽에 너비 없이 놓는다.
                let sides = match (position.collapsed, self.rtl) {
                    (true, true) => (right, right),
                    (true, false) => (left, left),
                    _ => (left - position.before, right + position.after),
                };
                (cluster.text.start, sides)
            })
            .collect();
        let mut groups: Vec<_> = self.groups.iter().collect();
        groups.sort_by_key(|group| group.first);
        let mut boxes = Vec::with_capacity(groups.len());
        for group in &groups {
            let own = &ranges[group.range];
            // 같은 글자에서 시작하는 안쪽 요소의 여백은 이 상자 안에 있다.
            let inner = groups
                .iter()
                .filter(|other| ranges[other.range].depth >= own.depth);
            let mut left = sides[&self.order[group.first]].0;
            let mut right = sides[&self.order[group.last]].1;
            for other in inner {
                let style = ranges[other.range].style;
                if other.has_left && other.first == group.first {
                    left -= style.left_edge();
                }
                if other.has_right && other.last == group.last {
                    right += style.right_edge();
                }
            }
            if group.has_left {
                left += own.style.margin_left;
            }
            if group.has_right {
                right -= own.style.margin_right;
            }
            // 이 요소 안에서 시작하는 요소의 여백이 줄 끝에 남았으면 그만큼 넓다.
            let tails = self.tails.iter().map(|&index| &ranges[index]);
            let tails = tails.filter(|tail| tail.is_inside(own));
            let width: f32 = tails.map(|tail| start_edge(tail, self.rtl)).sum();
            if self.rtl && group.first == 0 {
                left -= width;
            } else if !self.rtl && group.last + 1 == self.order.len() {
                right += width;
            }
            boxes.push(PlacedBox {
                range: group.range,
                left,
                right,
                has_left_edge: group.has_left,
                has_right_edge: group.has_right,
                clusters: self.order[group.first..=group.last].to_vec(),
            });
        }
        self.place_tails(&sides, &groups, ranges, &mut boxes);
        boxes
    }

    /// 줄 끝에 남은 여백을 안쪽 요소일수록 바깥쪽에 놓습니다.
    fn place_tails(
        &self,
        sides: &BTreeMap<usize, (f32, f32)>,
        groups: &[&EdgeGroup],
        ranges: &[InlineRange],
        boxes: &mut Vec<PlacedBox>,
    ) {
        let edge = if self.rtl {
            self.order.first()
        } else {
            self.order.last()
        };
        let Some((left, right)) = edge.map(|start| sides[start]) else {
            return;
        };
        let ending = groups
            .iter()
            .map(|group| (group, ranges[group.range].style));
        let ending: f32 = if self.rtl {
            let ending = ending.filter(|(group, _)| group.has_left && group.first == 0);
            ending.map(|(_, style)| style.left_edge()).sum()
        } else {
            let last = self.order.len() - 1;
            let ending = ending.filter(|(group, _)| group.has_right && group.last == last);
            ending.map(|(_, style)| style.right_edge()).sum()
        };
        // 줄이 끝나는 쪽으로 갈수록 커지는 거리로 계산한다.
        let sign = if self.rtl { -1.0 } else { 1.0 };
        let mut cursor = if self.rtl {
            left - ending
        } else {
            right + ending
        };
        for (position, &index) in self.tails.iter().enumerate() {
            let own = &ranges[index];
            let width = start_edge(own, self.rtl);
            let margin = if self.rtl {
                own.style.margin_right
            } else {
                own.style.margin_left
            };
            let inner = self.tails[position + 1..]
                .iter()
                .map(|&index| &ranges[index]);
            let inner = inner.filter(|tail| tail.is_inside(own));
            let inner: f32 = inner.map(|tail| start_edge(tail, self.rtl)).sum();
            let (from, to) = (cursor + sign * margin, cursor + sign * (width + inner));
            boxes.push(PlacedBox {
                range: index,
                left: from.min(to),
                right: from.max(to),
                has_left_edge: !self.rtl,
                has_right_edge: self.rtl,
                clusters: Vec::new(),
            });
            cursor += sign * width;
        }
    }
}

fn start_edge(range: &InlineRange, rtl: bool) -> f32 {
    if rtl {
        range.style.right_edge()
    } else {
        range.style.left_edge()
    }
}

/// 글이 없는 요소를 바로 뒤에 오는 글자의 앞에 놓습니다. Chrome은 방향이 다른 글이 섞인 줄에서 요소를 뒤의
/// 글자와 같은 방향으로 봅니다.
fn place_empties(clusters: &mut [Cluster], empties: &BTreeSet<usize>, text: &str) {
    if empties.is_empty() {
        return;
    }
    clusters.sort_by_key(|cluster| cluster.text.start);
    let mut next = None;
    let mut first = clusters.len();
    for index in (0..clusters.len()).rev() {
        if !empties.contains(&clusters[index].text.start) {
            if clusters[index].is_rtl && first_char(text, clusters[index].text.start) == Some('\n')
            {
                // 줄바꿈 문자는 너비가 없어서 앞의 요소와 자리가 같다. 왼쪽으로 끝나는 줄에서는 요소의 왼쪽에 둔다.
                clusters[index].rank = 0;
            }
            let Cluster {
                is_rtl, x, width, ..
            } = clusters[index];
            next = Some((is_rtl, if is_rtl { x + width } else { x }));
            first = index;
            continue;
        }
        // 줄의 끝에 있는 요소는 글자의 바깥쪽에, 나머지는 바로 뒤의 글자 쪽에 놓는다.
        let is_rtl = match next {
            Some((is_rtl, x)) => {
                clusters[index].x = x;
                clusters[index].rank = if is_rtl { 1 } else { 2 };
                is_rtl
            }
            None => {
                let is_rtl = clusters[index].is_rtl;
                clusters[index].rank = if is_rtl { 0 } else { 4 };
                is_rtl
            }
        };
        // 오른쪽에서 왼쪽으로 놓는 글자의 앞은 오른쪽이다. 이어진 요소도 뒤의 것부터 왼쪽에 놓는다.
        if is_rtl {
            clusters[index..first].rotate_left(1);
        }
    }
}

fn clusters<B: parley::style::Brush>(line: &Line<'_, B>) -> Option<Vec<Cluster>> {
    let mut clusters = Vec::new();
    for run in line.runs() {
        let mut x = None;
        for cluster in run.visual_clusters() {
            let start = match x {
                Some(x) => x,
                None => cluster.visual_offset()?,
            };
            let width = cluster.advance();
            clusters.push(Cluster {
                is_rtl: run.is_rtl(),
                rank: 3,
                text: cluster.text_range(),
                x: start,
                width,
            });
            x = Some(start + width);
        }
    }
    Some(clusters)
}

/// 줄 끝에 이어진 공백의 너비를 모두 더합니다.
fn trailing_spaces_width(clusters: &[Cluster], line: &Range<usize>, text: &str) -> f32 {
    let content = text.get(line.clone()).unwrap_or_default();
    let content = content.trim_end_matches('\n').trim_end_matches([' ', '\t']);
    let end = line.start + content.len();
    let spaces = clusters.iter().filter(|cluster| cluster.text.start >= end);
    spaces.map(|cluster| cluster.width).sum()
}

/// 줄 끝에 매달리는 공백이 시작하는 위치입니다. 매달리지 않으면 줄의 끝입니다.
fn hanging_start<B: parley::style::Brush>(
    line: &Line<'_, B>,
    text: &str,
    white_space: WhiteSpaceMode,
    soft_wrapped: bool,
) -> usize {
    let range = line.text_range();
    if !soft_wrapped || white_space == WhiteSpaceMode::BreakSpaces {
        return range.end;
    }
    // 인라인 상자만 있는 줄에는 글자 범위가 없다.
    text.get(range.clone()).map_or(range.end, |content| {
        range.start + content.trim_end_matches([' ', '\t']).len()
    })
}

/// 줄 끝에서 빼야 하는데 Parley의 줄 너비에 남아 있는 공백의 너비입니다.
///
/// Parley는 공백이 문단과 방향이 다른 글자에 붙어 있으면 줄 밖에 매달지 않습니다
/// (UAX #9 L1).
pub(super) fn counted_trailing_advance<B: parley::style::Brush>(
    line: &Line<'_, B>,
    text: &str,
    white_space: WhiteSpaceMode,
    soft_wrapped: bool,
) -> f32 {
    if line.metrics().hanging_advance != 0.0 {
        return 0.0;
    }
    let start = hanging_start(line, text, white_space, soft_wrapped);
    let clusters = line.runs().flat_map(|run| {
        run.visual_clusters()
            .filter(|cluster| cluster.text_range().start >= start)
            .map(|cluster| cluster.advance())
            .collect::<Vec<_>>()
    });
    clusters.sum()
}

/// 양쪽 맞춤에서 넓어지는 글자의 시작 위치와 방향입니다.
enum Side {
    After(usize),
    Before(usize),
}

/// 양쪽 맞춤이 두 글자 사이를 넓히는지 판단합니다. 공백 뒤와 한자·가나의 양옆이 넓어집니다.
fn stretched_side(text: &str, left: &Range<usize>, right: &Range<usize>) -> Option<Side> {
    let (before, after) = (
        first_char(text, left.start)?,
        first_char(text, right.start)?,
    );
    if matches!(before, ' ' | '\t' | '\u{a0}') || is_cjk(before) {
        Some(Side::After(left.start))
    } else {
        is_cjk(after).then_some(Side::Before(right.start))
    }
}

fn first_char(text: &str, start: usize) -> Option<char> {
    text.get(start..)?.chars().next()
}

/// 띄어쓰기 없이 이어 쓰는 한자와 가나, 전각 문장 부호입니다. 한글은 띄어쓰기에서만 넓힙니다.
fn is_cjk(value: char) -> bool {
    matches!(value,
        '\u{2e80}'..='\u{2fdf}'
        | '\u{2ff0}'..='\u{3029}'
        | '\u{3031}'..='\u{3098}'
        | '\u{309b}'..='\u{312f}'
        | '\u{3190}'..='\u{31ef}'
        | '\u{3200}'..='\u{9fff}'
        | '\u{f900}'..='\u{faff}'
        | '\u{fe30}'..='\u{fe6f}'
        | '\u{ff00}'..='\u{ff0c}'
        | '\u{ff0e}'..='\u{ff1a}'
        | '\u{ff1d}'
        | '\u{ff1f}'..='\u{ff9d}'
        | '\u{20000}'..='\u{3ffff}')
}

/// 정렬한 줄에서 보이는 내용이 시작하는 x 좌표입니다. `space`는 남은 너비이고 넘치면 음수입니다.
///
/// 넘친 줄은 시작하는 쪽에 붙습니다. 왼쪽에서 오른쪽으로 쓰면 오른쪽으로, 반대 방향이면
/// 왼쪽으로 넘칩니다.
fn visible_start(align: TextAlignMode, rtl: bool, indent: f32, space: f32) -> f32 {
    if space <= 0.0 {
        return if rtl { space } else { indent };
    }
    let before = match (align, rtl) {
        (TextAlignMode::Center, _) => space / 2.0,
        (TextAlignMode::Right, _)
        | (TextAlignMode::End, false)
        | (TextAlignMode::Start | TextAlignMode::Justify, true) => space,
        (TextAlignMode::Left, _)
        | (TextAlignMode::End, true)
        | (TextAlignMode::Start | TextAlignMode::Justify, false) => 0.0,
    };
    if rtl { before } else { indent + before }
}

#[cfg(test)]
mod tests {
    use super::{TextAlignMode::*, visible_start};

    #[test]
    fn overflowing_lines_stick_to_the_start_edge() {
        for align in [Start, End, Left, Right, Center, Justify] {
            assert_eq!(visible_start(align, false, 4.0, -20.0), 4.0);
            assert_eq!(visible_start(align, true, 0.0, -20.0), -20.0);
        }
    }

    #[test]
    fn free_space_follows_the_physical_side() {
        for (align, ltr, rtl) in [
            (Start, 0.0, 30.0),
            (End, 30.0, 0.0),
            (Left, 0.0, 0.0),
            (Right, 30.0, 30.0),
            (Center, 15.0, 15.0),
            (Justify, 0.0, 30.0),
        ] {
            assert_eq!(visible_start(align, false, 0.0, 30.0), ltr, "{align:?}");
            assert_eq!(visible_start(align, true, 0.0, 30.0), rtl, "{align:?}");
        }
    }
}
