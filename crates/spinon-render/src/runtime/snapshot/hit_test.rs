use super::{RuntimeRenderBox, RuntimeRenderSnapshot};
use crate::runtime::CssAxisClip;

#[cfg(test)]
mod tests;

impl RuntimeRenderSnapshot {
    /// 화면 안에서 입력 영역과 겹친 상자 중 입력 순서가 가장 높은 대상을 반환합니다.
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
        let x = hit_origin(x);
        let y = hit_origin(y);
        let hit = self
            .boxes
            .iter()
            .filter(|b| {
                let frame = b.frame_css_px();
                let clip = b.hit_test_clip_css_px();
                intersects(x, frame.x(), frame.width(), clip.x())
                    && intersects(y, frame.y(), frame.height(), clip.y())
            })
            .max_by_key(|b| b.hit_test_order())?;
        match hit.anonymous_text_owner() {
            Some(owner) => self.boxes.iter().find(|b| b.node_id() == owner),
            None => Some(hit),
        }
    }
}

// Blink의 점 조회는 1/64 CSS px 단위로 내린 좌표에서 1×1 영역을 만듭니다.
fn hit_origin(value: f32) -> f64 {
    (f64::from(value) * 64.).floor() / 64.
}

fn intersects(query: f64, start: f32, length: f32, clip: Option<CssAxisClip>) -> bool {
    let end = start + length;
    let (lo, hi) = match clip {
        Some(clip) => (start.max(clip.min()), end.min(clip.max())),
        None => (start, end),
    };
    // 잘린 결과가 비어 있거나 경계만 맞닿을 때는 대상이 없습니다.
    lo < hi && query < f64::from(hi) && query + 1. > f64::from(lo)
}
