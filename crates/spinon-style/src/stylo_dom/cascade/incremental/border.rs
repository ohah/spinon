use std::collections::BTreeMap;

use style::properties::ComputedValues;

use crate::stylo_dom::cascade::ComputedLayoutBorder;

pub(crate) fn computed_layout_border(
    computed: &ComputedValues,
    source_widths: &BTreeMap<&'static str, f32>,
    step_css_px: f64,
) -> ComputedLayoutBorder {
    ComputedLayoutBorder {
        top: used_width(
            source_widths
                .get("border-top-width")
                .copied()
                .unwrap_or_else(|| computed.clone_border_top_width().0.to_f32_px()),
            computed.clone_border_top_style().none_or_hidden(),
            step_css_px,
        ),
        right: used_width(
            source_widths
                .get("border-right-width")
                .copied()
                .unwrap_or_else(|| computed.clone_border_right_width().0.to_f32_px()),
            computed.clone_border_right_style().none_or_hidden(),
            step_css_px,
        ),
        bottom: used_width(
            source_widths
                .get("border-bottom-width")
                .copied()
                .unwrap_or_else(|| computed.clone_border_bottom_width().0.to_f32_px()),
            computed.clone_border_bottom_style().none_or_hidden(),
            step_css_px,
        ),
        left: used_width(
            source_widths
                .get("border-left-width")
                .copied()
                .unwrap_or_else(|| computed.clone_border_left_width().0.to_f32_px()),
            computed.clone_border_left_style().none_or_hidden(),
            step_css_px,
        ),
    }
}

/// 보이는 테두리나 아우트라인의 너비를 기기의 픽셀에 맞춥니다.
pub(crate) fn used_width(
    computed_width_css_px: f32,
    style_is_none_or_hidden: bool,
    step_css_px: f64,
) -> f32 {
    if !computed_width_css_px.is_finite() || computed_width_css_px < 0.0 {
        // 손상된 typed value를 style gate나 floor가 0/1px으로 숨기지 않게 둡니다.
        // Layout DTO 검증이 node·side 오류로 전체 계산을 거부합니다.
        computed_width_css_px
    } else if style_is_none_or_hidden || computed_width_css_px == 0.0 {
        0.0
    } else {
        // Chrome은 0보다 큰 너비를 기기의 픽셀 단위로 내림하고 적어도 한 픽셀을 둡니다. 배율을 흉내
        // 낸 화면에서는 CSS 픽셀 단위로 내림하고, 고정 장면은 그 화면을 기준으로 검사합니다.
        // Stylo의 값은 1/60px 단위로 반올림되어 있어 원본의 너비로 다시 계산합니다.
        let steps = (f64::from(computed_width_css_px) / step_css_px + 1.0e-6)
            .floor()
            .max(1.0);
        (steps * step_css_px) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::used_width;

    #[test]
    fn none_and_hidden_suppress_only_their_used_border_width() {
        assert_eq!(used_width(6.0, true, 1.0), 0.0);
        assert_eq!(used_width(0.0, false, 1.0), 0.0);
        assert_eq!(used_width(0.25, false, 1.0), 1.0);
        assert_eq!(used_width(1.75, false, 1.0), 1.0);
        assert_eq!(used_width(2.5, false, 1.0), 2.0);
        assert_eq!(used_width(3.5, false, 1.0), 3.0);
        assert_eq!(used_width(-1.0, false, 1.0), -1.0);
        assert_eq!(used_width(-1.0, true, 1.0), -1.0);
        assert!(used_width(f32::NAN, false, 1.0).is_nan());
        assert_eq!(used_width(f32::INFINITY, false, 1.0), f32::INFINITY);
    }

    #[test]
    fn widths_are_floored_to_device_pixels() {
        let pixel = 1.0 / 2.625;
        for (width, pixels) in [
            (0.01, 1),
            (0.5, 1),
            (1.0, 2),
            (1.15, 3),
            (2.0, 5),
            (12.0, 31),
        ] {
            let used = used_width(width, false, pixel);
            assert!(
                (f64::from(used) / pixel - f64::from(pixels)).abs() < 1.0e-5,
                "{width}"
            );
        }
        // 픽셀에 맞춘 너비를 다시 넣어도 그대로다.
        let used = used_width(12.0, false, pixel);
        assert_eq!(used_width(used, false, pixel), used);
    }
}
