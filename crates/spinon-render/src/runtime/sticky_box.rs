//! 스크롤해도 창의 가장자리에 붙어 있는 상자가 놓이는 자리입니다.

use super::{CssClip, RuntimeRenderError};

/// 상자의 자리를 재는 단위가 한 픽셀에 들어가는 개수입니다.
pub(super) const SUBPIXELS: f64 = 64.0;

/// 스크롤해도 창의 가장자리에 붙어 있는 상자입니다. CSS의 `position:sticky`입니다. 좌표는 스크롤하지 않았을 때 문서의
/// CSS px입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RuntimeStickyBox {
    pub(super) parent: Option<u32>,
    pub(super) clip: CssClip,
    frame: [f32; 4],
    bounds: [f32; 4],
    limits: [Option<f32>; 4],
}

impl RuntimeStickyBox {
    /// `frame`은 상자의 테두리이고, `bounds`는 테두리가 벗어날 수 없는 범위입니다. 둘 다 왼쪽, 위, 오른쪽, 아래 끝입니다.
    /// `limits`는 가장 가까운 스크롤 상자나 화면의 창에서 이 상자가 지켜야 하는 왼쪽, 위, 오른쪽, 아래 끝이고 정하지
    /// 않은 쪽에는 없습니다. `clip`과 `parent`는 스크롤 상자와 같습니다.
    pub fn new(
        parent: Option<u32>,
        clip: CssClip,
        frame: [f32; 4],
        bounds: [f32; 4],
        limits: [Option<f32>; 4],
    ) -> Result<Self, RuntimeRenderError> {
        let mut edges = frame.iter().chain(&bounds).chain(limits.iter().flatten());
        if !edges.all(|edge| edge.is_finite()) {
            return Err(RuntimeRenderError::InvalidScrollState);
        }
        Ok(Self {
            parent,
            clip,
            frame,
            bounds,
            limits,
        })
    }

    /// 이 축에서 상자를 옮길 거리(1/64픽셀)로 나올 수 있는 값입니다. 앞은 창에 붙은 거리이고, 뒤는 바깥에 있는 붙은
    /// 상자를 따라가면서 더 옮긴 거리입니다. 스크롤한 정수 픽셀은 빼고 셉니다.
    pub(super) fn places(&self, axis: usize, scale: f64) -> [Vec<i64>; 2] {
        let between = |from: f32, to: f32| {
            let distance = (f64::from(to) - f64::from(from)) * scale;
            (distance * SUBPIXELS).round() as i64
        };
        let (mut stuck, mut pushed) = (Vec::new(), vec![0]);
        for (side, opposite) in [(axis, axis + 2), (axis + 2, axis)] {
            if let Some(limit) = self.limits[side] {
                stuck.push(between(self.frame[side], limit));
                pushed.push(between(self.frame[opposite], self.bounds[opposite]));
            }
        }
        [stuck, pushed]
    }

    /// 창이 원래 자리에서 `moved`(기기의 픽셀)만큼 오른쪽과 아래로 옮겨졌을 때 상자를 오른쪽과 아래로 옮길
    /// 거리입니다.
    pub(super) fn shift_px(&self, moved: [f64; 2], scale: f64) -> [f64; 2] {
        [0, 1].map(|axis| {
            let px = |edges: [f32; 4], side: usize| f64::from(edges[axis + side]) * scale;
            let (start, end) = (px(self.frame, 0), px(self.frame, 2));
            let limit = |side: usize| {
                let limit = self.limits[axis + side];
                limit.map(|limit| f64::from(limit) * scale + moved[axis])
            };
            let mut shift = 0.0;
            // 양쪽을 모두 정하면 왼쪽과 위를 나중에 맞춰 그쪽을 먼저 지킨다.
            if let Some(limit) = limit(2) {
                let room = (px(self.bounds, 0) - start).min(0.0);
                shift = (limit - end).min(0.0).max(room);
            }
            if let Some(limit) = limit(0) {
                let room = (px(self.bounds, 2) - (end + shift)).max(0.0);
                shift += (limit - (start + shift)).max(0.0).min(room);
            }
            // Blink처럼 1/64픽셀까지만 남긴다.
            (shift * SUBPIXELS).round() / SUBPIXELS
        })
    }
}
