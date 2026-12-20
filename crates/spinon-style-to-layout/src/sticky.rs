//! 고정 상자의 배치와 그리기에서 같은 제약을 검사합니다.

use spinon_style::{ComputedCssSpacingValue, ComputedElementStyle};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StickyInset {
    Top(f32),
    Bottom(f32),
    Left(f32),
    Right(f32),
}

/// 위·아래·왼쪽·오른쪽 순서로 고정 거리와 auto를 구분합니다.
pub fn sticky_insets(
    style: &ComputedElementStyle,
) -> Result<[Option<StickyInset>; 4], &'static str> {
    use ComputedCssSpacingValue::{Auto, LengthPx};
    let insets = &style.layout_insets;
    let mut selected = [None; 4];
    for (slot, (name, offset, edge)) in selected.iter_mut().zip([
        (
            "top",
            insets.top,
            StickyInset::Top as fn(f32) -> StickyInset,
        ),
        ("bottom", insets.bottom, StickyInset::Bottom),
        ("left", insets.left, StickyInset::Left),
        ("right", insets.right, StickyInset::Right),
    ]) {
        if style.layout_math_values.contains_key(name) {
            return Err(name);
        }
        if offset == Auto {
            continue;
        }
        let LengthPx(value) = offset else {
            return Err(name);
        };
        if !value.is_finite() || value < 0. {
            return Err(name);
        }
        *slot = Some(edge(value));
    }
    if selected.iter().all(Option::is_none) {
        return Err("top");
    }
    Ok(selected)
}
