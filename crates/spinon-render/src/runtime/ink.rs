//! 글이 덮은 자리로 배경을 오려 냅니다. CSS의 `background-clip:text`입니다.

use std::sync::Arc;

use spinon_core::NodeId;

use super::{
    RuntimeBackgroundPaint, RuntimeRenderSnapshot, RuntimeRenderText, RuntimeScrollPlace,
    snap_edges, snap_text_origin,
};

/// 배경의 층을 오려 낼 글입니다.
#[derive(Clone, Debug, PartialEq)]
pub enum RuntimeInk {
    /// 배경을 가진 요소. 장면을 그릴 때 이 요소의 글을 찾는다.
    Of(NodeId),
    Mask(Arc<RuntimeInkMask>),
}

/// 픽셀마다 글이 덮은 비율입니다. 자리는 층의 자리와 같은 곳에서 잽니다.
#[derive(Clone, Debug, PartialEq)]
pub struct RuntimeInkMask {
    /// 왼쪽, 위, 오른쪽, 아래 끝
    pub edges: [i32; 4],
    /// 왼쪽 위부터 한 줄씩 놓은 비율. 255가 모두 덮은 것이다.
    pub coverage: Vec<u8>,
}

/// 문단 하나에서 `owner`의 배경을 오려 내는 글자와 선의 번호입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct RuntimeTextInk {
    pub owner: NodeId,
    pub glyphs: Vec<u32>,
    /// `RuntimeRenderText::rects`의 번호와, 선이 픽셀을 덮은 비율. 255가 모두 덮은 것이다.
    pub rects: Vec<(u32, u8)>,
}

impl RuntimeInkMask {
    fn new(edges: [i32; 4]) -> Option<Self> {
        let [width, height] = [edges[2] - edges[0], edges[3] - edges[1]]
            .map(|length| usize::try_from(length).unwrap_or_default());
        let count = width.checked_mul(height).filter(|count| *count > 0)?;
        Some(Self {
            edges,
            coverage: vec![0; count],
        })
    }

    pub fn width(&self) -> i32 {
        self.edges[2] - self.edges[0]
    }

    /// 왼쪽 위가 `pixel`인 픽셀을 덮은 비율입니다.
    pub(super) fn at(&self, [x, y]: [i32; 2]) -> f64 {
        let [left, top, right, _] = self.edges;
        let is_inside = (left..right).contains(&x) && y >= top;
        let index = is_inside.then(|| (y - top) as usize * self.width() as usize);
        let covered = index.and_then(|row| self.coverage.get(row + (x - left) as usize));
        f64::from(covered.copied().unwrap_or(0)) / 255.0
    }

    /// 겹친 글자는 합친 넓이만큼 덮는다.
    fn add(&mut self, [x, y]: [i32; 2], covered: u8) {
        let [left, top, right, bottom] = self.edges;
        if !(left..right).contains(&x) || !(top..bottom).contains(&y) {
            return;
        }
        let index = (y - top) as usize * self.width() as usize + (x - left) as usize;
        let below = u32::from(self.coverage[index]);
        let above = u32::from(covered);
        self.coverage[index] = (below + above - (below * above + 127) / 255) as u8;
    }

    /// 글자와 선을 문서의 픽셀에서 `by`만큼 옮긴 자리에 더합니다.
    fn add_text(
        &mut self,
        text: &RuntimeRenderText,
        ink: &RuntimeTextInk,
        by: [i32; 2],
        scale: [f64; 2],
    ) {
        let origin = [text.origin_x_css_px(), text.origin_y_css_px()].map(f64::from);
        let start = [0, 1].map(|axis| {
            let snapped = snap_text_origin(origin[axis], scale[axis]) * scale[axis];
            snapped.round() as i32 + by[axis]
        });
        let glyphs = ink.glyphs.iter();
        for glyph in glyphs.filter_map(|index| text.glyphs().get(*index as usize)) {
            let left = start[0] + glyph.origin_x_px() + glyph.left_px();
            let top = start[1] + glyph.baseline_y_px() + glyph.top_px();
            let width = glyph.width_px().max(1) as usize;
            let stride = if glyph.is_rgba() { 4 } else { 1 };
            for (index, covered) in glyph
                .pixels()
                .iter()
                .skip(stride - 1)
                .step_by(stride)
                .enumerate()
            {
                if *covered > 0 {
                    let at = [index % width, index / width].map(|px| px as i32);
                    self.add([left + at[0], top + at[1]], *covered);
                }
            }
        }
        for (index, covered) in &ink.rects {
            let Some(rect) = text.rects().get(*index as usize) else {
                continue;
            };
            let rect = rect.rect_css_px();
            let [x, y] = [
                origin[0] + f64::from(rect.x()),
                origin[1] + f64::from(rect.y()),
            ];
            let [left, top, right, bottom] = snap_edges([
                x * scale[0],
                y * scale[1],
                (x + f64::from(rect.width())) * scale[0],
                (y + f64::from(rect.height())) * scale[1],
            ]);
            for y in top.max(self.edges[1] - by[1])..bottom.min(self.edges[3] - by[1]) {
                for x in left..right {
                    self.add([x + by[0], y + by[1]], *covered);
                }
            }
        }
    }
}

impl RuntimeRenderSnapshot {
    /// 배경의 층마다 요소의 글을 찾아 오려 낼 마스크로 바꿉니다. 글이 없는 층은 뺍니다. 칠할 조각은 `place`의 문서
    /// 픽셀에 있고 층은 `origin`에서 잽니다.
    pub(super) fn with_ink_masks(
        &self,
        paints: Vec<RuntimeBackgroundPaint>,
        place: RuntimeScrollPlace<'_>,
        origin: [i32; 2],
        scale: [f64; 2],
    ) -> Vec<RuntimeBackgroundPaint> {
        let paints = paints.into_iter().filter_map(|mut paint| {
            let edge = |side: usize| paint.rects.iter().map(move |rect| rect.edges[side]);
            let area = [
                edge(0).min()? - origin[0],
                edge(1).min()? - origin[1],
                edge(2).max()? - origin[0],
                edge(3).max()? - origin[1],
            ];
            paint.fills.retain_mut(|fill| {
                let Some(RuntimeInk::Of(owner)) = fill.ink else {
                    return true;
                };
                let mask = self.ink_mask(owner, area, place, origin, scale);
                fill.ink = mask.map(|mask| RuntimeInk::Mask(Arc::new(mask)));
                fill.ink.is_some()
            });
            (!paint.fills.is_empty()).then_some(paint)
        });
        paints.collect()
    }

    fn ink_mask(
        &self,
        owner: NodeId,
        area: [i32; 4],
        place: RuntimeScrollPlace<'_>,
        origin: [i32; 2],
        scale: [f64; 2],
    ) -> Option<RuntimeInkMask> {
        let mut mask = RuntimeInkMask::new(area)?;
        // Chrome은 요소 안에 있는 상자를 스크롤해도 스크롤하기 전의 자리에서 배경을 드러낸다.
        let (shown, drawn) = (place.scroll_px(), place.text_scroll_px());
        let by = [0, 1].map(|axis| shown[axis] - drawn[axis] - origin[axis]);
        let mut is_found = false;
        for text in self.texts() {
            let own = self.text_place(text.node_id());
            let text = own.shown_text(text);
            for ink in text.inks().iter().filter(|ink| ink.owner == owner) {
                mask.add_text(&text, ink, by, scale);
                is_found = true;
            }
        }
        is_found.then_some(mask)
    }
}

#[cfg(test)]
#[path = "ink_tests.rs"]
mod tests;
