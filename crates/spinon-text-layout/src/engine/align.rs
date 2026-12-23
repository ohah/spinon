use std::{collections::BTreeMap, ops::Range};

use parley::layout::Line;

use crate::{TextAlignMode, WhiteSpaceMode};

/// 좌표를 비교할 때 누적된 부동소수점 오차로 보는 크기입니다.
pub(super) const EPSILON: f32 = 1.0e-3;

/// 줄을 정렬하는 데 필요한 문단의 값입니다.
pub(super) struct Alignment {
    pub(super) align: TextAlignMode,
    pub(super) white_space: WhiteSpaceMode,
    pub(super) rtl: bool,
    pub(super) available_width: f32,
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
}

/// 정렬하면서 글자 하나를 옮기고 넓힌 크기입니다.
#[derive(Clone, Copy, Default)]
pub(super) struct PlacedCluster {
    /// Parley 좌표에 더할 거리입니다.
    pub(super) shift: f32,
    /// 양쪽 맞춤이 글자의 왼쪽과 오른쪽에 더한 너비입니다.
    pub(super) before: f32,
    pub(super) after: f32,
}

struct Cluster {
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
        paragraph: &Alignment,
        soft_wrapped: bool,
        visible_advance: f32,
    ) -> Option<Self> {
        let metrics = line.metrics();
        let rtl = paragraph.rtl;
        let left = metrics.offset + if rtl { metrics.hanging_advance } else { 0.0 };
        let mut clusters = clusters(line)?;
        clusters.sort_by(|a, b| a.x.total_cmp(&b.x));

        let end = hanging_start(line, text, paragraph.white_space, soft_wrapped);
        let trailing = |cluster: &Cluster| cluster.text.start >= end;
        let mut moves = Vec::new();
        let mut advance = visible_advance;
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
                let side = stretched_side(text, &pair[0].text, &pair[1].text)?;
                Some((pair[0].x + pair[0].width, side))
            })
            .collect();
        if rtl {
            // 줄 끝에 남긴 공백도 넓힌다. 공백으로 시작하는 줄은 넓힐 곳을 하나 줄인다.
            let is_space = |start| matches!(first_char(text, start), Some(' ' | '\u{a0}'));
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
            outside += cluster.width;
        }

        let mut line = Self {
            advance,
            visible_x,
            visible_width,
            moves,
            clusters: BTreeMap::new(),
        };
        line.clusters = clusters
            .iter()
            .map(|cluster| {
                let shift = match hanging_x.get(&cluster.text.start) {
                    Some(x) => x - cluster.x,
                    None => line.shift_at(cluster.x),
                };
                let widened = widened.get(&cluster.text.start);
                let placed = widened.copied().unwrap_or_default();
                (cluster.text.start, PlacedCluster { shift, ..placed })
            })
            .collect();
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
                text: cluster.text_range(),
                x: start,
                width,
            });
            x = Some(start + width);
        }
    }
    Some(clusters)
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
