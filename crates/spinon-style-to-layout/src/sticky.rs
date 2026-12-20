//! 고정 상자의 배치와 그리기에서 같은 제약을 검사합니다.

use spinon_style::{ComputedCssSpacingValue, ComputedElementStyle};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StickyInset {
    Top(f32),
    Bottom(f32),
    Left(f32),
}

/// 한쪽 경계만 선택하고, 거부한 속성 이름을 반환합니다.
pub fn sticky_inset(style: &ComputedElementStyle) -> Result<StickyInset, &'static str> {
    use ComputedCssSpacingValue::{Auto, LengthPx};
    let insets = &style.layout_insets;
    let mut selected = None;
    for (name, offset, edge) in [
        (
            "top",
            insets.top,
            StickyInset::Top as fn(f32) -> StickyInset,
        ),
        ("bottom", insets.bottom, StickyInset::Bottom),
        ("left", insets.left, StickyInset::Left),
    ] {
        if style.layout_math_values.contains_key(name) {
            return Err(name);
        }
        if offset == Auto {
            continue;
        }
        let LengthPx(value) = offset else {
            return Err(name);
        };
        if selected.is_some() || !value.is_finite() || value < 0. {
            return Err(name);
        }
        selected = Some(edge(value));
    }
    if insets.right != Auto || style.layout_math_values.contains_key("right") {
        return Err("right");
    }
    selected.ok_or("top")
}
