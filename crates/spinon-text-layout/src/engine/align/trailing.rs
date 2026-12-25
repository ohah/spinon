//! 줄 끝에 이어진 공백을 줄 밖에 매달거나 접습니다.

use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Range,
};

use parley::layout::Line;

use super::{super::inline_boxes::InlineRange, Alignment, Cluster};
use crate::{WhiteSpaceMode, normalize::NormalizedText};

/// 줄 끝에 매달리는 공백이 시작하는 위치와, 그 가운데 접히는 공백인데도 너비를 지키는 것입니다.
///
/// 보존한 공백의 앞에 있는 접히는 공백은 줄의 마지막 공백이 아니어서 남습니다. 다만 줄에 들어가지 않으면 접힙니다.
pub(super) fn trailing_spaces<B: parley::style::Brush>(
    line: &Line<'_, B>,
    clusters: &[Cluster],
    paragraph: &Alignment<'_>,
    soft_wrapped: bool,
    ranges: &[InlineRange],
) -> (usize, BTreeSet<usize>) {
    let normalized = paragraph.normalized;
    let end = hanging_start(line, normalized, soft_wrapped);
    let mut kept = BTreeSet::new();
    let range = line.text_range();
    if !normalized.wrapping.is_mixed() || normalized.text.get(range.clone()).is_none() {
        return (end, kept);
    }
    let content = &normalized.text[range.clone()];
    let content = content.strip_suffix('\n').unwrap_or(content);
    let content = range.start..range.start + content.len();
    let spaces = normalized.hanging_start(content.clone())..content.end;
    let style = |start: usize| normalized.wrapping.at(start);
    let is_space = |cluster: &&Cluster| {
        let start = cluster.text.start;
        spaces.contains(&start) && !normalized.empties.contains(&start)
    };
    let preserved = clusters.iter().filter(is_space);
    let preserved = preserved.filter(|cluster| !style(cluster.text.start).collapses_spaces());
    let Some(last) = preserved.map(|cluster| cluster.text.start).max() else {
        return (end, kept);
    };
    // 줄의 처음부터 이 위치까지 놓은 글자와 여백의 너비
    let advance_to = |position: usize| {
        let letters = clusters.iter().filter(|item| item.text.start < position);
        let letters: f32 = letters.map(|item| item.width).sum();
        let edges = ranges.iter().map(|item| {
            let (left, right) = (item.style.left_edge(), item.style.right_edge());
            let (start, end) = if paragraph.rtl {
                (right, left)
            } else {
                (left, right)
            };
            let is_before = |edge: usize| range.start <= edge && edge < position;
            let starts = is_before(item.text.start);
            let ends = is_before(item.text.end) && item.text.end > range.start;
            let placed = [(starts, start), (ends, end)].into_iter();
            let placed = placed.filter(|(is_placed, _)| *is_placed);
            placed.map(|(_, width)| width).sum::<f32>()
        });
        line.metrics().indent + letters + edges.sum::<f32>()
    };
    let mut hanging = end;
    for cluster in clusters.iter().filter(is_space) {
        let start = cluster.text.start;
        if start > last || !style(start).collapses_spaces() {
            continue;
        }
        let limit = paragraph.available_width + 1.0 / 64.0;
        let (before, after) = (advance_to(start), advance_to(cluster.text.end));
        // 줄을 나누지 않는 요소의 글은 공백까지 한꺼번에 놓는다. 다른 공백은 낱말과 한 텍스트 노드에 있으면 공백까지
        // 들어가거나 낱말이 이미 넘쳤을 때 남고, 따로 있으면 앞의 글이 들어갔을 때 남는다.
        let stays = !style(start).wraps()
            || match normalized.follows_word(start) {
                true => after <= limit || before > limit,
                false => before <= limit,
            };
        if stays {
            kept.insert(start);
        } else {
            hanging = hanging.min(start);
        }
    }
    (hanging, kept)
}

/// 줄 끝에 매달리는 공백이 시작하는 위치입니다. 매달리지 않으면 줄의 끝입니다.
fn hanging_start<B: parley::style::Brush>(
    line: &Line<'_, B>,
    normalized: &NormalizedText,
    soft_wrapped: bool,
) -> usize {
    let range = line.text_range();
    // 인라인 상자만 있는 줄에는 글자 범위가 없다.
    let Some(content) = normalized.text.get(range.clone()) else {
        return range.end;
    };
    if soft_wrapped {
        return normalized.hanging_start(range);
    }
    let Some(content) = content.strip_suffix('\n') else {
        return range.end;
    };
    // 강제 줄바꿈 앞에 접히는 공백을 남겨 두었으면 줄 끝에서 사라진다.
    let content = range.start..range.start + content.len();
    let first = normalized.hanging_start(content.clone());
    let mut spaces = normalized.text[first..content.end].char_indices();
    let is_collapsed = normalized.wrapping.is_mixed()
        && spaces.clone().any(|(_, value)| value == ' ')
        && spaces.all(|(index, _)| normalized.wrapping.at(first + index).collapses_spaces());
    if is_collapsed { first } else { range.end }
}

/// 줄 끝에서 빼야 하는데 Parley의 줄 너비에 남아 있는 공백의 너비입니다.
///
/// Parley는 공백이 문단과 방향이 다른 글자에 붙어 있으면 줄 밖에 매달지 않습니다
/// (UAX #9 L1).
pub(in crate::engine) fn counted_trailing_advance<B: parley::style::Brush>(
    line: &Line<'_, B>,
    normalized: &NormalizedText,
    soft_wrapped: bool,
) -> f32 {
    if line.metrics().hanging_advance != 0.0 {
        return 0.0;
    }
    let start = hanging_start(line, normalized, soft_wrapped);
    let clusters = line.runs().flat_map(|run| {
        run.visual_clusters()
            .filter(|cluster| cluster.text_range().start >= start)
            .map(|cluster| cluster.advance())
            .collect::<Vec<_>>()
    });
    clusters.sum()
}

/// 줄 끝에 이어진 공백의 너비를 모두 더합니다.
pub(super) fn trailing_spaces_width(clusters: &[Cluster], line: &Range<usize>, text: &str) -> f32 {
    let content = text.get(line.clone()).unwrap_or_default();
    let content = content.trim_end_matches('\n').trim_end_matches([' ', '\t']);
    let end = line.start + content.len();
    let spaces = clusters.iter().filter(|cluster| cluster.text.start >= end);
    spaces.map(|cluster| cluster.width).sum()
}

/// 줄 끝에 이어진 공백은 앞의 글자와 관계없이 문단의 방향으로 놓습니다(UAX #9 L1). Parley는 줄을 나누기 전의
/// 방향을 쓰므로, 줄 밖으로 나가지 않는 공백이 문단과 방향이 다른 글자에 붙어 있으면 줄이 끝나는 쪽으로 옮깁니다.
/// `content`는 줄 밖으로 나간 공백을 뺀 글자의 범위입니다. 글자마다 옮긴 거리를 돌려줍니다.
pub(super) fn move_kept_spaces(
    clusters: &mut [Cluster],
    normalized: &NormalizedText,
    content: Range<usize>,
    rtl: bool,
) -> BTreeMap<usize, f32> {
    let text = normalized.text.get(content.clone()).unwrap_or_default();
    let first = content.start + text.trim_end_matches([' ', '\t']).len();
    let node_at = |start: usize| {
        let mut sources = normalized.sources.iter();
        let source = sources.find(|source| source.paragraph_utf8.contains(&start));
        source.map(|source| source.node)
    };
    let is_blank = |node: Option<spinon_core::NodeId>| {
        let mut own = normalized.sources.iter();
        own.all(|source| {
            let text = &normalized.text[source.paragraph_utf8.clone()];
            Some(source.node) != node || text.trim_matches([' ', '\t']).is_empty()
        })
    };
    let is_kept = |cluster: &Cluster| {
        let start = cluster.text.start;
        let is_trailing = (first..content.end).contains(&start) && cluster.is_rtl != rtl;
        // Chrome은 `break-spaces`의 공백을 같은 텍스트 노드의 글자와 떼어 놓지 않는다.
        let is_joined = normalized.wrapping.at(start).white_space == WhiteSpaceMode::BreakSpaces
            && !is_blank(node_at(start));
        is_trailing && !is_joined && !normalized.empties.contains(&start)
    };
    let (mut kept, others): (Vec<_>, Vec<_>) = clusters.iter().partition(|item| is_kept(item));
    if kept.is_empty() {
        return BTreeMap::new();
    }
    kept.sort_by_key(|cluster| cluster.text.start);
    let left = clusters.iter().map(|item| item.x);
    let right = clusters.iter().map(|item| item.x + item.width);
    let left = left.fold(f32::INFINITY, f32::min);
    let right = right.fold(f32::NEG_INFINITY, f32::max);
    let width: f32 = kept.iter().map(|cluster| cluster.width).sum();
    let mut moved = BTreeMap::new();
    let mut passed = 0.0;
    for space in &kept {
        passed += space.width;
        let x = if rtl {
            left + width - passed
        } else {
            right - width + passed - space.width
        };
        moved.insert(space.text.start, x - space.x);
    }
    for item in others {
        let before = kept.iter().filter(|space| space.x < item.x);
        let before: f32 = before.map(|space| space.width).sum();
        let shift = if rtl { width - before } else { -before };
        moved.insert(item.text.start, shift);
    }
    for cluster in clusters.iter_mut() {
        cluster.x += moved[&cluster.text.start];
    }
    clusters.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.rank.cmp(&b.rank)));
    moved
}
