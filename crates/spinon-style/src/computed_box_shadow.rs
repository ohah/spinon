use crate::ComputedBackgroundPaint;

/// 기본 HTML 상자의 `box-shadow` 하나입니다. 길이의 단위는 CSS px입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ComputedBoxShadow {
    /// 오른쪽과 아래로 옮긴 거리
    pub offset: [f32; 2],
    /// CSS에 쓰는 흐림 반지름
    pub blur: f32,
    pub spread: f32,
    pub color: ComputedBackgroundPaint,
    pub is_inset: bool,
}
