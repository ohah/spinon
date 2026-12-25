//! 상자의 너비를 넘은 줄의 끝을 `…`로 줄입니다. 줄을 나누는 자리와 문단의 크기는 바뀌지 않습니다.

use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Range,
};

use spinon_core::NodeId;

use crate::{BOX_CHARACTER, TextDirection, TextLayoutSnapshot, TextNodeFragment, TextSourceRange};

/// 이만큼 넘친 것은 계산 오차로 봅니다. Chrome이 길이를 재는 단위입니다.
const UNIT: f32 = 1.0 / 64.0;
/// 부동소수점 계산이 쌓은 오차로 보는 크기입니다.
const ROUNDING: f32 = 1.0e-3;

/// 줄여서 그리지 않는 글자와 상자입니다.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HiddenContent {
    /// `runs`의 번호와 그 안의 글자 번호
    pub glyphs: BTreeSet<(usize, usize)>,
    /// 글 사이에 놓은 상자
    pub boxes: BTreeSet<NodeId>,
}

/// 한 줄에 놓인 글자 구간이나 상자입니다.
struct Item {
    x: f32,
    width: f32,
    content: Content,
}

enum Content {
    /// `text_fragments`의 번호
    Text(usize),
    Box(NodeId),
    /// 줄을 끝낸 강제 줄바꿈. 너비가 없다.
    Break,
}

impl Content {
    fn node(&self) -> Option<NodeId> {
        match self {
            Self::Text(_) | Self::Break => None,
            Self::Box(node) => Some(*node),
        }
    }
}

/// 줄의 끝에 놓을 글입니다. 문단의 글꼴로 조판한 한 줄입니다.
#[derive(Clone, Copy, Debug, Default)]
pub struct LineEndings<'a> {
    /// 상자의 너비를 넘은 줄에 놓을 글
    pub overflowing: Option<&'a TextLayoutSnapshot>,
    /// 높이에 넣은 마지막 줄에 놓을 글. 그 아래에 줄이 더 있을 때만 놓으며, 넘친 줄에 놓을 글보다 앞선다.
    pub last_counted: Option<&'a TextLayoutSnapshot>,
}

impl TextLayoutSnapshot {
    /// 줄의 끝에 `endings`를 놓고, 그 뒤의 글자와 상자를 숨깁니다.
    ///
    /// 줄의 끝에서부터 `…`까지 들어가는 자리를 찾습니다. 글자는 필요한 만큼 자르고 상자는 통째로 숨깁니다. 줄의
    /// 첫 글자나 상자는 들어가지 않아도 남깁니다. `wraps`는 넘친 줄을 나누는 문단인지 여부입니다.
    pub fn truncate_lines(&mut self, endings: LineEndings<'_>, wraps: bool) -> HiddenContent {
        let mut hidden = HiddenContent::default();
        let is_rtl = self.direction == TextDirection::Rtl;
        let room = self.available_width;
        let mut removed = BTreeSet::new();
        let counted = self.counted_lines().len();
        for index in 0..self.lines.len() {
            let is_cut_off = index + 1 == counted && counted < self.lines.len();
            let last_counted = endings.last_counted.filter(|_| is_cut_off);
            let Some(ellipsis) = last_counted.or(endings.overflowing) else {
                continue;
            };
            if last_counted.is_none() && self.line_fits(index, wraps) {
                continue;
            }
            let length = ellipsis.lines.first().map_or(0.0, |line| line.advance);
            let mut items = self.items_of(index);
            // 넘친 줄에서는 줄바꿈이 언제나 줄임표의 뒤에 있다.
            if last_counted.is_some() {
                items.extend(self.forced_break(index));
            }
            // 줄이 시작하는 쪽부터 잰 자리로 바꾼다. Chrome은 줄임표의 자리를 정한 뒤에 줄을 정렬하므로 정렬로
            // 옮긴 거리는 뺀다.
            let start = self.alignment_offset(index);
            for item in &mut items {
                item.x = if is_rtl {
                    room - item.x - item.width - start
                } else {
                    item.x - start
                };
            }
            items.sort_by(|a, b| a.x.total_cmp(&b.x));
            let mut end = None;
            let mut beside = None;
            let follows_empty = items.first().is_some_and(|item| {
                let start = self.text_start(&item.content);
                self.has_empty_element(index, start)
            });
            for (place, item) in items.iter().enumerate().rev() {
                let is_first = place == 0 && !follows_empty;
                let space = room - item.x;
                if space > 0.0 {
                    let space = space - length;
                    if space + UNIT / 2.0 >= item.width {
                        end = Some(item.x + item.width);
                        beside = item.content.node();
                        break;
                    }
                    let kept = match item.content {
                        Content::Break => None,
                        Content::Text(fragment) if space > 0.0 || is_first => {
                            self.cut(fragment, space, is_rtl, is_first, &mut hidden)
                        }
                        Content::Box(_) if is_first => Some(item.width),
                        _ => None,
                    };
                    if let Some(width) = kept {
                        end = Some(item.x + width);
                        beside = item.content.node();
                        break;
                    }
                }
                if is_first {
                    break;
                }
                match item.content {
                    Content::Break => {}
                    Content::Text(fragment) => {
                        let item = self.text_fragments[fragment];
                        hidden.glyphs.extend(self.glyphs_between(item));
                        removed.insert(fragment);
                    }
                    Content::Box(node) => {
                        hidden.boxes.insert(node);
                    }
                }
            }
            if let Some(end) = end {
                let x = if is_rtl {
                    room - start - end - length
                } else {
                    start + end
                };
                self.place_ellipsis(ellipsis, index, x, beside);
            }
        }
        let mut number = 0;
        self.text_fragments.retain(|_| {
            number += 1;
            !removed.contains(&(number - 1))
        });
        hidden
    }

    /// 정렬하면서 줄을 시작하는 쪽에서 옮긴 거리입니다. 들여쓰기는 넣지 않습니다.
    fn alignment_offset(&self, index: usize) -> f32 {
        let line = &self.lines[index];
        let start = match self.direction {
            TextDirection::Rtl => self.available_width - line.visible_x - line.visible_width,
            _ => line.visible_x,
        };
        start - line.indent
    }

    /// 줄을 끝낸 강제 줄바꿈입니다. 줄에 놓인 것의 뒤에 있습니다.
    fn forced_break(&self, index: usize) -> Option<Item> {
        let line = &self.lines[index];
        if !self.text[..line.text_range.end].ends_with('\n') {
            return None;
        }
        // 줄바꿈을 품은 요소가 있으면 그 여백과 테두리의 앞에 놓인다.
        let is_rtl = self.direction == TextDirection::Rtl;
        let elements = self.elements_around_break(index);
        let inside = elements.iter().rev().find_map(|node| {
            let mut boxes = self.inline_boxes.iter();
            boxes.find(|item| item.node == *node && item.line_index == index)
        });
        let x = match (inside, is_rtl) {
            (Some(item), true) => item.rect.x + item.insets[0],
            (Some(item), false) => item.rect.x + item.rect.width - item.insets[1],
            (None, true) => line.visible_x,
            (None, false) => line.visible_x + line.visible_width,
        };
        Some(Item {
            x,
            width: 0.0,
            content: Content::Break,
        })
    }

    /// 줄이 상자의 너비에 들어가는지 확인합니다.
    fn line_fits(&self, index: usize, wraps: bool) -> bool {
        let is_rtl = self.direction == TextDirection::Rtl;
        let fits = |[left, right]: [f32; 2]| {
            let outside = if is_rtl {
                -left
            } else {
                right - self.available_width
            };
            outside <= UNIT
        };
        let line = &self.lines[index];
        if fits([line.visible_x, line.visible_x + line.visible_width]) {
            return true;
        }
        // 줄을 나누는 문단에서 줄 끝에 넘친 채로 남는 글이 없는 요소는 세지 않는다.
        let mut staying = match wraps {
            true => self.trailing_empty_elements(index),
            false => BTreeSet::new(),
        };
        // 줄바꿈을 품은 요소는 줄바꿈까지만 센다. 바로 뒤에서 끝나는 여백은 세지 않는다.
        let around_break = self.elements_around_break(index);
        staying.extend(&around_break);
        if staying.is_empty() {
            return false;
        }
        // 상자나 공백 바로 뒤의 줄바꿈은 줄을 나누는 문단에서 다음 줄로 넘어갈 수 있으므로 세지 않는다.
        let is_loose = wraps
            && self.text[..line.text_range.end]
                .strip_suffix('\n')
                .is_some_and(|text| text.ends_with([' ', BOX_CHARACTER]));
        let break_at = self
            .break_position(index, &around_break)
            .filter(|_| !is_loose);
        fits(self.bounds_without(index, &staying)) && break_at.is_none_or(|x| fits([x, x]))
    }

    fn items_of(&self, line: usize) -> Vec<Item> {
        let texts = self.text_fragments.iter().enumerate();
        let texts = texts.filter(|(_, item)| self.runs[item.first_glyph.0].line_index == line);
        let texts = texts.map(|(index, item)| Item {
            x: item.x,
            width: item.width,
            content: Content::Text(index),
        });
        let boxes = self.placed_boxes.iter();
        let boxes = boxes.filter(|item| item.line_index == line);
        // Chrome은 상자의 자리를 테두리에서 재면서 너비에는 바깥 여백을 넣는다.
        let boxes = boxes.map(|item| Item {
            x: item.rect.x + item.margin_left,
            width: item.rect.width,
            content: Content::Box(item.node),
        });
        texts.chain(boxes).collect()
    }

    /// 줄의 마지막 글자나 상자보다 뒤에 있는 글이 없는 요소와, 그것을 감싼 요소입니다. 앞의 낱말에 붙어 있어서
    /// 함께 넘어가야 하는 요소는 뺍니다.
    fn trailing_empty_elements(&self, line: usize) -> BTreeSet<NodeId> {
        let sources = self.sources.iter();
        let sources = sources.filter(|source| !source.paragraph_utf8.is_empty());
        let empties: BTreeMap<_, _> = sources
            .filter(|source| is_empty_element(source))
            .map(|source| (source.paragraph_utf8.start, source))
            .collect();
        let range = self.lines[line].text_range.clone();
        let is_empty = |index: usize| empties.contains_key(&index);
        let mut end = range.end;
        while end > range.start && !is_empty(end - 1) && self.text[..end].ends_with([' ', '\n']) {
            end -= 1;
        }
        let mut start = end;
        while start > range.start && is_empty(start - 1) {
            start -= 1;
        }
        let before = self.text[..start].chars().next_back();
        let after = self.text[end..].chars().next();
        let stays = match after {
            Some('\n') => matches!(before, None | Some(BOX_CHARACTER)),
            Some(' ') => matches!(before, None | Some(' ' | '\n' | BOX_CHARACTER)),
            _ => true,
        };
        let trailing = empties.range(start..end).filter(|_| stays);
        let owners = trailing.flat_map(|(_, source)| &source.inline_ancestors);
        owners.copied().collect()
    }

    /// 줄을 끝내는 강제 줄바꿈을 품은 요소입니다.
    fn elements_around_break(&self, line: usize) -> Vec<NodeId> {
        let end = self.lines[line].text_range.end;
        if !self.text[..end].ends_with('\n') {
            return Vec::new();
        }
        let mut sources = self.sources.iter();
        let source = sources.find(|source| source.paragraph_utf8.contains(&(end - 1)));
        source.map_or(Vec::new(), |source| source.inline_ancestors.clone())
    }

    /// 줄바꿈을 품은 `elements`가 있을 때 줄바꿈이 놓인 자리입니다. 줄바꿈의 앞에 있는 글은 따로 세므로 글이
    /// 없다고 보고 요소의 오른쪽에서 잽니다.
    fn break_position(&self, line: usize, elements: &[NodeId]) -> Option<f32> {
        let mut inner_first = elements.iter().rev();
        inner_first.find_map(|node| {
            let mut boxes = self.inline_boxes.iter();
            let item = boxes.find(|item| item.node == *node && item.line_index == line)?;
            Some(item.rect.x + item.rect.width - item.insets[1])
        })
    }

    /// 줄에서 `excluded`를 뺀 글자와 상자, 인라인 요소의 왼쪽 끝과 오른쪽 끝입니다.
    fn bounds_without(&self, line: usize, excluded: &BTreeSet<NodeId>) -> [f32; 2] {
        let items = self.items_of(line).into_iter();
        let items = items.map(|item| [item.x, item.x + item.width]);
        let elements = self.inline_boxes.iter();
        let elements = elements
            .filter(|item| item.line_index == line && !excluded.contains(&item.node))
            .map(|item| {
                let [left, right] = item.margins;
                [item.rect.x - left, item.rect.x + item.rect.width + right]
            });
        items
            .chain(elements)
            .reduce(|a, b| [a[0].min(b[0]), a[1].max(b[1])])
            .unwrap_or_default()
    }

    fn text_start(&self, content: &Content) -> usize {
        let start = match content {
            Content::Text(index) => {
                let places = self.glyphs_between(self.text_fragments[*index]).into_iter();
                let starts =
                    places.map(|(run, i)| self.runs[run].glyphs[i].cluster_text_range.start);
                starts.min()
            }
            Content::Box(node) => {
                let mut boxes = self.placed_boxes.iter();
                let found = boxes.find(|item| item.node == *node);
                found.map(|item| item.text_range.start)
            }
            // 줄바꿈의 앞에는 언제나 글이 없는 요소만 있다.
            Content::Break => return usize::MAX,
        };
        start.unwrap_or_default()
    }

    /// 줄에서 `before`보다 앞에 자리를 차지하는 글이 없는 인라인 요소가 있는지 여부입니다.
    fn has_empty_element(&self, line: usize, before: usize) -> bool {
        let start = self.lines[line].text_range.start;
        let mut sources = self.sources.iter();
        sources.any(|source| {
            let at = source.paragraph_utf8.start;
            let mut boxes = self.inline_boxes.iter();
            is_empty_element(source)
                && (start..before).contains(&at)
                && boxes.any(|item| {
                    item.node == source.node && item.line_index == line && item.rect.width > 0.0
                })
        })
    }

    fn glyphs_between(&self, item: TextNodeFragment) -> Vec<(usize, usize)> {
        let runs = item.first_glyph.0..=item.last_glyph.0;
        let glyphs = runs.flat_map(|run| (0..self.runs[run].glyphs.len()).map(move |i| (run, i)));
        glyphs
            .filter(|place| (item.first_glyph..=item.last_glyph).contains(place))
            .collect()
    }

    /// 구간에서 `space`에 들어가는 글자만 남기고 남은 너비를 돌려줍니다. 한 글자도 들어가지 않으면 줄의 첫
    /// 구간에서만 한 글자를 남깁니다.
    fn cut(
        &mut self,
        fragment: usize,
        space: f32,
        is_rtl: bool,
        is_first: bool,
        hidden: &mut HiddenContent,
    ) -> Option<f32> {
        let item = self.text_fragments[fragment];
        // 한 글자를 여러 모양으로 그리기도 하므로 글자마다 묶는다.
        let mut letters = Vec::<(f32, Vec<(usize, usize)>)>::new();
        let mut last = None;
        for place in self.glyphs_between(item) {
            let glyph = &self.runs[place.0].glyphs[place.1];
            let letter = Some((place.0, glyph.cluster_text_range.clone()));
            if last != letter {
                letters.push((0.0, Vec::new()));
                last = letter;
            }
            if let Some((width, places)) = letters.last_mut() {
                *width += glyph.advance;
                places.push(place);
            }
        }
        // 양쪽 맞춤으로 늘린 공백은 뒤에 있는 글자의 자리로 잰다.
        let total: f32 = letters.iter().map(|(width, _)| width).sum();
        let is_stretched = (total - item.width).abs() > UNIT;
        if is_stretched {
            let mut right = item.x + item.width;
            for (width, places) in letters.iter_mut().rev() {
                let left = places.iter().map(|&(run, i)| self.runs[run].glyphs[i].x);
                let left = left.fold(f32::INFINITY, f32::min);
                *width = right - left;
                right = left;
            }
        }
        // 글자는 왼쪽부터 놓여 있다. 줄이 시작하는 쪽부터 센다.
        if is_rtl {
            letters.reverse();
        }
        // Chrome은 남은 자리를 배치 단위로 내림한다. 양쪽 맞춤으로 꽉 채운 줄에서만 이 차이가 드러난다.
        let limit = if is_stretched {
            ((space + ROUNDING) / UNIT).floor() * UNIT + ROUNDING
        } else {
            space + UNIT / 2.0
        };
        let mut width = 0.0;
        let mut kept = 0;
        for (advance, _) in &letters {
            if width + advance > limit {
                break;
            }
            width += advance;
            kept += 1;
        }
        if kept == 0 || kept == letters.len() {
            if !is_first {
                return None;
            }
            kept = if kept == 0 { 1 } else { kept - 1 };
        }
        if letters.len() <= 1 {
            return Some(item.width);
        }
        width = letters[..kept].iter().map(|(advance, _)| advance).sum();
        let cut = letters[kept..].iter().flat_map(|(_, places)| places);
        hidden.glyphs.extend(cut.copied());
        let mut shown: Vec<_> = letters
            .drain(..kept)
            .flat_map(|(_, places)| places)
            .collect();
        shown.sort_unstable();
        if let (Some(&first), Some(&last)) = (shown.first(), shown.last()) {
            self.text_fragments[fragment] = TextNodeFragment {
                x: if is_rtl {
                    item.x + item.width - width
                } else {
                    item.x
                },
                width,
                first_glyph: first,
                last_glyph: last,
            };
        }
        Some(width)
    }

    /// 줄임표를 `x`에 놓습니다. Chrome은 줄임표를 문단의 색과 선으로 그리지만, 상자의 바로 뒤에 놓이면 그
    /// 상자의 글자색으로 그리고 선을 긋지 않습니다. `beside`가 그 상자입니다.
    fn place_ellipsis(
        &mut self,
        ellipsis: &TextLayoutSnapshot,
        line: usize,
        x: f32,
        beside: Option<NodeId>,
    ) {
        let Some(own) = ellipsis.lines.first() else {
            return;
        };
        let below = self.lines[line].baseline - own.baseline;
        // 줄임표는 문단의 글 뒤에 덧붙인 글자를 가리킨다.
        let base = self.text.len();
        self.text.push_str(&ellipsis.text);
        let moved = |source: &TextSourceRange| TextSourceRange {
            paragraph_utf8: shifted(&source.paragraph_utf8, base),
            inline_ancestors: beside.into_iter().collect(),
            ..source.clone()
        };
        self.sources.extend(ellipsis.sources.iter().map(moved));
        for run in &ellipsis.runs {
            let mut run = run.clone();
            run.line_index = line;
            run.text_range = shifted(&run.text_range, base);
            run.sources = run.sources.iter().map(moved).collect();
            run.baseline += below;
            for glyph in &mut run.glyphs {
                glyph.x += x - own.visible_x;
                glyph.y += below;
                glyph.cluster_text_range = shifted(&glyph.cluster_text_range, base);
                glyph.sources = glyph.sources.iter().map(moved).collect();
            }
            let Some(last) = run.glyphs.len().checked_sub(1) else {
                continue;
            };
            let number = self.runs.len();
            let left = run.glyphs[0].x;
            if beside.is_none() {
                self.text_fragments.push(TextNodeFragment {
                    x: left,
                    width: run.glyphs[last].x + run.glyphs[last].advance - left,
                    first_glyph: (number, 0),
                    last_glyph: (number, last),
                });
            }
            self.runs.push(run);
        }
    }
}

/// 글이 없는 인라인 요소는 자신이 글을 가진 것으로 적혀 있습니다.
fn is_empty_element(source: &TextSourceRange) -> bool {
    source.inline_ancestors.last() == Some(&source.node)
}

fn shifted(range: &Range<usize>, base: usize) -> Range<usize> {
    range.start + base..range.end + base
}
