//! 문단에서 입력을 받는 영역입니다.

use std::collections::BTreeSet;

use spinon_core::NodeId;
use spinon_layout::{PlacedParagraphBox, TextLayoutSnapshot};
use spinon_render::{CssRect, RuntimeBlankArea, RuntimeCornerRadii};

use super::{
    Paragraph, RuntimeLayoutFailure, StyleColors, glyph_color, inline_paint::GlyphPlace,
    layout_failure, part_of,
};

/// 문단이 입력을 받는 영역입니다. 영역마다 앞에 놓인 글 사이의 상자의 개수를 함께 둡니다.
pub(super) struct HitAreas {
    /// 글자가 없는 줄의 빈 곳
    blanks: Vec<(usize, RuntimeBlankArea)>,
    /// 글자와 인라인 요소의 상자. 위에 있는 것을 뒤에 놓는다.
    areas: Vec<(usize, (CssRect, NodeId))>,
}

impl HitAreas {
    /// 줄의 빈 곳은 문단의 나머지에만 남깁니다. 따로 그리는 층은 글자와 요소만 입력을 받습니다.
    pub(super) fn remove_blanks(&mut self) {
        self.blanks.clear();
    }

    /// 상자를 `part`개 지난 뒤의 영역입니다.
    pub(super) fn of(&self, part: usize) -> (Vec<(CssRect, NodeId)>, Vec<RuntimeBlankArea>) {
        fn here<T: Copy>(areas: &[(usize, T)], part: usize) -> Vec<T> {
            let areas = areas.iter().filter(|(index, _)| *index == part);
            areas.map(|(_, area)| *area).collect()
        }
        (here(&self.areas, part), here(&self.blanks, part))
    }
}

/// 크기가 `size`인 영역에 맞춘, 글을 담은 상자의 모서리입니다.
fn corner_radii(
    paragraph: &Paragraph<'_>,
    size: [f32; 2],
) -> Result<RuntimeCornerRadii, RuntimeLayoutFailure> {
    let Some(radii) = paragraph.corner_radii else {
        return Ok(RuntimeCornerRadii::NONE);
    };
    let radii = radii.resolve_css_px(size);
    let radii = radii.and_then(|radii| RuntimeCornerRadii::new(radii).ok());
    radii.ok_or_else(|| {
        layout_failure(
            "root_html_default_render_corner_radius_invalid",
            Some(paragraph.owner.get()),
            None,
        )
    })
}

/// 줄마다 글이 놓인 너비와 줄 높이만큼의 빈 곳과, 글꼴의 ascent와 descent가 차지하는 구간의 영역을 만듭니다.
/// Chrome처럼 줄 끝에서 접힌 공백은 제외합니다. 인라인 요소의 상자는 안쪽 여백과 테두리까지 입력을
/// 받습니다. 숨긴 글자와 요소는 입력을 받지 않습니다. `hidden`은 줄임표 뒤에 숨긴 글자이고, `element_of_owner`는
/// 인라인 요소 밖에 있는 글이 가리키는 요소입니다.
pub(super) fn hit_areas(
    owner: NodeId,
    element_of_owner: NodeId,
    layout: &TextLayoutSnapshot,
    paragraph: &Paragraph<'_>,
    hidden: &BTreeSet<GlyphPlace>,
    style_colors: &StyleColors,
    scale: f32,
) -> Result<HitAreas, RuntimeLayoutFailure> {
    let [offset_x, offset_y] = paragraph.offset;
    let frame = paragraph.frame;
    let in_pixels = |length: f32| (length * scale).round() / scale;
    let mut blanks = Vec::new();
    // 숨긴 상자에서 다시 보이게 한 글자는 줄의 빈 곳까지 입력을 받지 않는다.
    let is_visible = !matches!(style_colors.get(&owner), Some(None));
    for (index, line) in layout.lines.iter().enumerate().filter(|_| is_visible) {
        let before = |item: &&PlacedParagraphBox| item.line_index < index;
        let part = layout.placed_boxes.iter().take_while(before).count();
        let rect = |[width, height]: [f32; 2]| {
            let (x, y) = (line.visible_x + offset_x, line.line_top + offset_y);
            CssRect::new(x, y, width, height).ok()
        };
        let line_size = [line.visible_width, line.line_height];
        let container_size = [frame.width, frame.height];
        let line = rect(line_size).filter(|area| area.width() > 0.0 && area.height() > 0.0);
        if let Some((line, container)) = line.zip(rect(container_size)) {
            let area = RuntimeBlankArea {
                line,
                line_radii: corner_radii(paragraph, line_size)?,
                container,
                container_radii: corner_radii(paragraph, container_size)?,
            };
            blanks.push((part, area));
        }
    }
    // 먼저 그리는 것부터 차례를 붙인다. 상자의 차례는 자기 위에 처음 그리는 글자와 같다.
    let mut areas = Vec::new();
    for (index, run) in layout.runs.iter().enumerate() {
        let part = part_of(layout, (index, 0));
        let fragments = layout.text_fragments.iter();
        let fragments =
            fragments.filter(|item| (item.first_glyph.0..=item.last_glyph.0).contains(&index));
        let fragments: Vec<_> = fragments.collect();
        // 접힌 공백은 구간에 들어 있지 않다.
        let is_placed = |glyph: usize| {
            let place = (index, glyph);
            let mut fragments = fragments.iter();
            fragments.any(|item| (item.first_glyph..=item.last_glyph).contains(&place))
        };
        let (ascent, descent) = (run.font_metrics.ascent, run.font_metrics.descent);
        let (ascent, descent) = (in_pixels(ascent), in_pixels(descent));
        // 입력을 받는 글자가 가리키는 가장 안쪽 요소
        let mut targets = Vec::with_capacity(run.glyphs.len());
        for (number, glyph) in run.glyphs.iter().enumerate() {
            let color = glyph_color(owner, &glyph.sources, style_colors)?;
            let is_hidden = hidden.contains(&(index, number));
            let is_shown = color.is_some() && !is_hidden && is_placed(number);
            let source = glyph.sources.first();
            let element = source.and_then(|source| source.inline_ancestors.last());
            targets.push(is_shown.then(|| element.copied().unwrap_or(element_of_owner)));
        }
        let glyphs: Vec<_> = run.glyphs.iter().zip(targets).enumerate().collect();
        for group in glyphs.chunk_by(|(_, a), (_, b)| a.1 == b.1) {
            let (first, (_, Some(element))) = group[0] else {
                continue;
            };
            let left = group.iter().map(|(_, (glyph, _))| glyph.x);
            let right = group.iter().map(|(_, (glyph, _))| glyph.x + glyph.advance);
            let left = left.fold(f32::INFINITY, f32::min);
            let right = right.fold(f32::NEG_INFINITY, f32::max);
            let area = CssRect::new(left, run.baseline - ascent, right - left, ascent + descent);
            areas.extend(area.map(|area| ((index, first), part, (area, element))));
        }
    }
    let boxes = layout.inline_boxes.iter();
    let boxes = boxes.filter(|item| !matches!(style_colors.get(&item.node), Some(None)));
    areas.extend(boxes.filter_map(|item| {
        let rect = item.rect;
        let area = CssRect::new(
            rect.x + offset_x,
            rect.y + offset_y,
            rect.width,
            rect.height,
        );
        let area = (area.ok()?, item.node);
        Some((item.first_glyph, item.placed_boxes_before, area))
    }));
    // 차례가 같으면 글자와 바깥 상자, 안쪽 상자의 차례로 둔다. 글자의 요소는 가장 안쪽 상자의 요소와 같다.
    areas.sort_by_key(|(place, ..)| *place);
    let areas = areas.into_iter().map(|(_, part, area)| (part, area));
    Ok(HitAreas {
        blanks,
        areas: areas.collect(),
    })
}
