//! 세로 고정 상자의 배치와 그리기에서 같은 제약을 검사합니다.

use spinon_style::{ComputedCssSpacingValue, ComputedElementStyle};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum VerticalStickyInset {
    Top(f32),
    Bottom(f32),
}

/// 상단과 하단 중 한쪽만 선택합니다. 오류에는 거부한 속성 이름을 담습니다.
pub fn vertical_sticky_inset(
    style: &ComputedElementStyle,
) -> Result<VerticalStickyInset, &'static str> {
    use ComputedCssSpacingValue::{Auto, LengthPx};
    let insets = &style.layout_insets;
    let bottom = insets.top == Auto && insets.bottom != Auto;
    let (property, active, other, inactive) = if bottom {
        ("bottom", insets.bottom, "top", insets.top)
    } else {
        ("top", insets.top, "bottom", insets.bottom)
    };
    let LengthPx(value) = active else {
        return Err(property);
    };
    if !value.is_finite() || value < 0. || style.layout_math_values.contains_key(property) {
        return Err(property);
    }
    for (name, offset) in [
        ("right", insets.right),
        (other, inactive),
        ("left", insets.left),
    ] {
        if offset != Auto || style.layout_math_values.contains_key(name) {
            return Err(name);
        }
    }
    Ok(if bottom {
        VerticalStickyInset::Bottom(value)
    } else {
        VerticalStickyInset::Top(value)
    })
}
