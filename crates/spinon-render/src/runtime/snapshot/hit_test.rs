use super::{RuntimePaintCommand, RuntimeRenderBox, RuntimeRenderSnapshot};
use crate::runtime::{CssAxisClip, CssClip, CssRect};

#[cfg(test)]
mod tests;

impl RuntimeRenderSnapshot {
    /// 화면 안에서 입력 영역과 겹친 상자 중 입력 순서가 가장 높은 대상을 반환합니다.
    /// 글자와 이미지는 그리는 순서대로, 먼저 그린 상자보다 위에서 입력을 받습니다.
    pub fn hit_test_css_point(&self, x: f32, y: f32) -> Option<&RuntimeRenderBox> {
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
        let transform = self.page_scale_transform;
        let scale = transform.map_or(1., |transform| f64::from(transform.physical_scale()));
        let query = Query::new([x, y], scale);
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
                    below = item.hit_test_order();
                    let clip = item.hit_test_clip_css_px();
                    let frame = item.frame_css_px();
                    let radii = item.corner_radii();
                    let is_inside = radii.is_zero() || radii.intersects(frame, query.at, scale);
                    let is_inside = is_inside && self.is_unmasked(item.rounded_clip(), &query);
                    let target = (is_inside && query.covers(frame, clip)).then_some(item);
                    covering.extend(target);
                    ((below, 0), target)
                }
                RuntimePaintCommand::DrawImage { index } => {
                    let node = self.images[index].node_id();
                    let owner = covering.iter().find(|b| b.node_id() == node);
                    ((below, sequence), owner.copied())
                }
                RuntimePaintCommand::DrawText { index } => {
                    let text = &self.texts[index];
                    let clip = text.clip_css_px();
                    let mut areas = text.hit_areas_css_px();
                    let is_inside = areas.any(|area| query.covers_text(area, clip))
                        && self.is_unmasked(text.rounded_clip(), &query);
                    let owner = is_inside
                        .then(|| self.boxes.iter().find(|b| b.node_id() == text.node_id()));
                    ((below, sequence), owner.flatten())
                }
                // 아우트라인은 입력을 받지 않는다.
                RuntimePaintCommand::DrawOutline { .. }
                | RuntimePaintCommand::BeginGroup { .. }
                | RuntimePaintCommand::FillGroup { .. }
                | RuntimePaintCommand::EndGroup => continue,
            };
            if let Some(target) = target
                && hit.is_none_or(|(current, _)| current < order)
            {
                hit = Some((order, target));
            }
        }
        let (_, hit) = hit?;
        match hit.anonymous_text_owner() {
            Some(owner) => self.boxes.iter().find(|b| b.node_id() == owner),
            None => Some(hit),
        }
    }
}

impl RuntimeRenderSnapshot {
    /// 둥글게 잘려 나간 자리에서는 자식이 입력을 받지 않습니다.
    fn is_unmasked(&self, clip: Option<u32>, query: &Query) -> bool {
        let mask = self.rounded_mask(clip, [query.scale; 2]);
        mask.is_empty() || mask.touches(query.at)
    }
}

/// 점 조회에 쓰는 영역입니다. Blink처럼 기기의 1/64픽셀 단위로 내린 자리에서 1픽셀 크기로 만듭니다.
struct Query {
    /// 기기의 픽셀로 잰 왼쪽 위
    at: [f64; 2],
    scale: f64,
}

impl Query {
    fn new(point: [f32; 2], scale: f64) -> Self {
        let at = point.map(|css| (f64::from(css) * scale * 64.).floor() / 64.);
        Self { at, scale }
    }

    fn covers(&self, area: CssRect, clip: CssClip) -> bool {
        self.intersects(0, area.x(), area.width(), clip.x())
            && self.intersects(1, area.y(), area.height(), clip.y())
    }

    /// 글자는 오른쪽과 아래쪽 끝을 기기의 픽셀에 맞춘 자리까지만 입력을 받습니다. 왼쪽 끝은 맞추어도 정수
    /// 픽셀의 점에서 결과가 같습니다.
    fn covers_text(&self, area: CssRect, clip: CssClip) -> bool {
        let snapped = |css: f32| self.units(css).round();
        self.at[0] < snapped(area.x() + area.width())
            && self.at[1] < snapped(area.y() + area.height())
            && self.covers(area, clip)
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
        lo < hi && self.at[axis] < to && self.at[axis] + 1. > from
    }
}
