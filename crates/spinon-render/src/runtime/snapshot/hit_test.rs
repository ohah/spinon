use spinon_core::NodeId;

use super::{RuntimePaintCommand, RuntimeRenderBox, RuntimeRenderSnapshot};
use crate::runtime::{
    CssAxisClip, CssClip, CssRect, RuntimeBlankArea, RuntimeCornerRadii, RuntimePixelMap,
    RuntimeScrollPlace,
};

#[cfg(test)]
mod tests;

impl RuntimeRenderSnapshot {
    /// 화면 안에서 입력 영역과 겹친 상자 중 입력 순서가 가장 높은 대상을 반환합니다.
    /// 글자와 이미지는 그리는 순서대로, 먼저 그린 상자보다 위에서 입력을 받습니다.
    pub fn hit_test_css_point(&self, x: f32, y: f32) -> Option<&RuntimeRenderBox> {
        let (hit, _) = self.hit_test(x, y)?;
        match hit.anonymous_text_owner() {
            Some(owner) => self.boxes.iter().find(|b| b.node_id() == owner),
            None => Some(hit),
        }
    }

    /// 화면의 점에서 입력을 받는 가장 안쪽 요소입니다. 글 위에서는 글을 감싼 인라인 요소입니다.
    pub fn hit_test_element(&self, x: f32, y: f32) -> Option<NodeId> {
        self.hit_test(x, y).map(|(_, element)| element)
    }

    /// 입력을 받는 상자와 그 자리의 가장 안쪽 요소입니다.
    fn hit_test(&self, x: f32, y: f32) -> Option<(&RuntimeRenderBox, NodeId)> {
        // 화면 포함 여부만 반올림합니다. 상자 판정에는 소수 좌표를 보존합니다.
        if !x.is_finite()
            || !y.is_finite()
            || x.round() < 0.0
            || y.round() < 0.0
            || x.round() >= self.viewport_css_px.width().round()
            || y.round() >= self.viewport_css_px.height().round()
        {
            return None;
        }
        let scale = self.physical_scale();
        let on_screen = Query::new([x, y], scale);
        // 스크롤 상자의 창이나 둥근 영역 밖에 있는 내용은 입력을 받지 않는다.
        let is_shown = |place: RuntimeScrollPlace<'_>, clip: Option<u32>, query: &Query| {
            if place.map().is_some() {
                let mask = place.screen_mask(CssClip::unconstrained(), clip, [scale; 2]);
                return mask.touches(on_screen.at);
            }
            let mut ports = place.ports();
            is_unmasked(place, clip, query)
                && ports.all(|(clip, scroll)| on_screen.scrolled(scroll).is_in(clip))
        };
        // 화면의 점이 변환하고 스크롤하기 전의 문서에서 가리키는 자리
        let local = |place: RuntimeScrollPlace<'_>| match place.map() {
            Some(map) => Some(on_screen.before(map.back()?)),
            None => Some(on_screen.scrolled(place.scroll_px())),
        };
        // `pointer-events:none`인 요소의 자리에서는 아래에 있는 요소가 입력을 받는다.
        let ignored = self.page().map(|page| &page.pointer().ignored);
        let is_ignored = |node: &NodeId| ignored.is_some_and(|ignored| ignored.contains(node));
        let with_element = |item| (item, element_of(item));
        // 상자는 자기 순서로, 내용은 바로 앞에 그린 상자의 순서로 비교한다.
        // 같은 상자 위에 여러 내용이 있으면 나중에 그린 것이 위에 있다.
        let mut hit = None;
        let mut below = 0;
        // 이미지의 상자는 이미지보다 먼저 그리므로 이 지점을 덮은 상자만 모아 둔다.
        let mut covering: Vec<&RuntimeRenderBox> = Vec::new();
        for (sequence, command) in self.paint_commands.iter().enumerate() {
            let (order, target) = match *command {
                RuntimePaintCommand::DrawBox { index } => {
                    let item = &self.boxes[index];
                    let place = self.box_place(item.node_id());
                    let shown = place.shown_box(item);
                    below = item.hit_test_order();
                    let clip = shown.hit_test_clip_css_px();
                    let frame = shown.frame_css_px();
                    let radii = item.corner_radii();
                    let is_inside = local(place).is_some_and(|query| {
                        query.covers(frame, clip)
                            && (radii.is_zero()
                                || radii.intersects(frame, [query.at, query.end], scale))
                            && is_shown(place, item.rounded_clip(), &query)
                    });
                    let target = is_inside.then_some(item);
                    covering.extend(target);
                    ((below, 0), target.map(with_element))
                }
                RuntimePaintCommand::DrawImage { index } => {
                    let node = self.images[index].node_id();
                    let owner = covering.iter().find(|b| b.node_id() == node);
                    ((below, sequence), owner.copied().map(with_element))
                }
                RuntimePaintCommand::DrawText { index } => {
                    let text = &self.texts[index];
                    let place = self.text_place(text.node_id());
                    let text = &*place.shown_text(text);
                    let clip = text.clip_css_px();
                    let Some(query) = local(place) else {
                        continue;
                    };
                    let areas = text.hit_targets_css_px();
                    let areas = areas
                        .filter(|(area, node)| query.covers_text(*area, clip) && !is_ignored(node));
                    let mut blanks = text.blank_areas_css_px();
                    let element = areas.last().map(|(_, node)| node);
                    let is_on_text = element.is_some();
                    let is_inside = (is_on_text
                        || blanks.any(|area| query.covers_blank(&area, clip)))
                        && is_shown(place, text.rounded_clip(), &query);
                    let owner = is_inside
                        .then(|| self.boxes.iter().find(|b| b.node_id() == text.node_id()));
                    let owner = owner.flatten();
                    let is_behind = text.has_blanks_behind() && !is_on_text;
                    let behind = owner.filter(|_| is_behind).map(|b| (b.hit_test_order(), 0));
                    let target =
                        owner.map(|item| (item, element.unwrap_or_else(|| element_of(item))));
                    (behind.unwrap_or((below, sequence)), target)
                }
                // 아우트라인은 입력을 받지 않는다.
                RuntimePaintCommand::DrawOutline { .. }
                | RuntimePaintCommand::BeginGroup { .. }
                | RuntimePaintCommand::FilterGroup(_)
                | RuntimePaintCommand::FillGroup { .. }
                | RuntimePaintCommand::EndGroup => continue,
            };
            if let Some(target) = target.filter(|(_, element)| !is_ignored(element))
                && hit.is_none_or(|(current, _)| current < order)
            {
                hit = Some((order, target));
            }
        }
        hit.map(|(_, target)| target)
    }
}

/// 상자가 나타내는 요소입니다. 이름 없는 상자에서는 그 상자를 담은 요소입니다.
fn element_of(item: &RuntimeRenderBox) -> NodeId {
    item.anonymous_text_owner().unwrap_or(item.node_id())
}

/// 둥글게 잘려 나간 자리에서는 자식이 입력을 받지 않습니다.
fn is_unmasked(place: RuntimeScrollPlace<'_>, clip: Option<u32>, query: &Query) -> bool {
    let mask = place.rounded_mask(clip, [query.scale; 2]);
    mask.is_empty() || mask.touches(query.at)
}

/// 점 조회에 쓰는 영역입니다. Blink처럼 기기의 1/64픽셀 단위로 내린 자리에서 1픽셀 크기로 만듭니다.
struct Query {
    /// 기기의 픽셀로 잰 점
    point: [f64; 2],
    /// 영역의 왼쪽 위와 오른쪽 아래. 변환하지 않았으면 점에서 시작하는 1픽셀이다.
    at: [f64; 2],
    end: [f64; 2],
    scale: f64,
}

impl Query {
    fn new(point: [f32; 2], scale: f64) -> Self {
        let at = point.map(|css| (f64::from(css) * scale * 64.).floor() / 64.);
        Self::of_pixel(at, scale)
    }

    fn of_pixel(at: [f64; 2], scale: f64) -> Self {
        Self {
            point: at,
            at,
            end: at.map(|edge| edge + 1.0),
            scale,
        }
    }

    /// 변환하기 전의 자리에서 찾을 영역입니다. Blink처럼 되돌린 픽셀을 담는 가장 작은 사각형을 씁니다.
    fn before(&self, back: RuntimePixelMap) -> Self {
        let ([left, top], [right, bottom]) = (self.at, self.end);
        let [left, top, right, bottom] = back.edges([left, top, right, bottom]);
        Self {
            point: back.point(self.point),
            at: [left, top],
            end: [right, bottom],
            scale: self.scale,
        }
    }

    /// 문서를 왼쪽과 위로 옮겼을 때 화면의 점이 가리키는 문서의 자리입니다.
    fn scrolled(&self, scroll: [i32; 2]) -> Self {
        let at = [0, 1].map(|axis| self.at[axis] + f64::from(scroll[axis]));
        Self::of_pixel(at, self.scale)
    }

    /// 점이 자르는 범위의 안에 있는지 여부입니다.
    fn is_in(&self, clip: CssClip) -> bool {
        let is_in = |axis: usize, clip: Option<CssAxisClip>| {
            clip.is_none_or(|clip| {
                let [from, to] = [clip.min(), clip.max()].map(|css| self.units(css));
                clip.min() < clip.max() && self.at[axis] < to && self.end[axis] > from
            })
        };
        is_in(0, clip.x()) && is_in(1, clip.y())
    }

    fn covers(&self, area: CssRect, clip: CssClip) -> bool {
        self.intersects(0, area.x(), area.width(), clip.x())
            && self.intersects(1, area.y(), area.height(), clip.y())
    }

    /// 글자는 오른쪽과 아래쪽 끝을 기기의 픽셀에 맞춘 자리까지만 입력을 받습니다. 왼쪽 끝은 맞추어도 정수
    /// 픽셀의 점에서 결과가 같습니다.
    fn covers_text(&self, area: CssRect, clip: CssClip) -> bool {
        let snapped = |css: f32| self.units(css).round();
        self.point[0] < snapped(area.x() + area.width())
            && self.point[1] < snapped(area.y() + area.height())
            && self.covers(area, clip)
    }

    fn covers_blank(&self, area: &RuntimeBlankArea, clip: CssClip) -> bool {
        let touches = |rect, radii: RuntimeCornerRadii| {
            radii.intersects(rect, [self.at, self.end], self.scale)
        };
        self.covers_text(area.line, clip)
            && touches(area.line, area.line_radii)
            && touches(area.container, area.container_radii)
    }

    /// CSS 좌표를 기기의 픽셀로 바꾸고 Blink가 다루는 1/64픽셀에 맞춥니다.
    fn units(&self, css: f32) -> f64 {
        (f64::from(css) * self.scale * 64.).round() / 64.
    }

    fn intersects(&self, axis: usize, start: f32, length: f32, clip: Option<CssAxisClip>) -> bool {
        let end = start + length;
        let (lo, hi) = match clip {
            Some(clip) => (start.max(clip.min()), end.min(clip.max())),
            None => (start, end),
        };
        let [from, to] = [lo, hi].map(|css| self.units(css));
        // 잘린 결과가 비어 있거나 경계만 맞닿을 때는 대상이 없습니다.
        lo < hi && self.at[axis] < to && self.end[axis] > from
    }
}
