use crate::{ComputedBackgroundPaint, ComputedBorderStyle};

/// 기본 HTML 요소의 `outline`입니다. 길이의 단위는 CSS px입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ComputedOutline {
    pub width: f32,
    /// 테두리 상자에서 선까지의 거리. 음수이면 상자의 안쪽에 그린다.
    pub offset: f32,
    pub color: ComputedBackgroundPaint,
    pub style: ComputedBorderStyle,
}
