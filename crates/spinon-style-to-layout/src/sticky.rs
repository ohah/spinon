//! 고정 상자의 배치와 그리기에서 같은 제약을 검사합니다.

use spinon_style::{ComputedCssSpacingValue, ComputedElementStyle};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StickyDistance {
    LengthPx(f32),
    /// Stylo에서 얻은 비율을 보존합니다. 25%는 0.25입니다.
    Percentage(f32),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StickyInset {
    Top(StickyDistance),
    Bottom(StickyDistance),
    Left(StickyDistance),
    Right(StickyDistance),
}

/// 위·아래·왼쪽·오른쪽 순서로 고정 거리와 auto를 구분합니다.
pub fn sticky_insets(
    style: &ComputedElementStyle,
) -> Result<[Option<StickyInset>; 4], &'static str> {
    use ComputedCssSpacingValue::{Auto, LengthPx, Percentage};
    let insets = &style.layout_insets;
    let mut selected = [None; 4];
    for (slot, (name, offset, edge)) in selected.iter_mut().zip([
        (
            "top",
            insets.top,
            StickyInset::Top as fn(StickyDistance) -> StickyInset,
        ),
        ("bottom", insets.bottom, StickyInset::Bottom),
        ("left", insets.left, StickyInset::Left),
        ("right", insets.right, StickyInset::Right),
    ]) {
        if style.layout_math_values.contains_key(name) {
            return Err(name);
        }
        let distance = match offset {
            Auto => continue,
            LengthPx(v) if v.is_finite() && v >= 0. => StickyDistance::LengthPx(v),
            Percentage(v) if v.is_finite() && v >= 0. => StickyDistance::Percentage(v),
            _ => return Err(name),
        };
        *slot = Some(edge(distance));
    }
    if selected.iter().all(Option::is_none) {
        return Err("top");
    }
    Ok(selected)
}
