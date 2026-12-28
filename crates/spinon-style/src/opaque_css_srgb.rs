use style::color::AbsoluteColor;

use crate::ComputedCssColor;

/// 불투명한 encoded sRGB 색입니다. CSS `#RRGGBB` paint 경계에서 사용합니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OpaqueCssSrgb {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

/// 런타임 단색 배경 페인트입니다. 완전 투명은 draw 생략으로 표현합니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ComputedBackgroundPaint {
    Transparent,
    Opaque(OpaqueCssSrgb),
    Translucent(ComputedSrgbColor),
}

/// 부분 alpha가 있는 sRGB 색입니다. 기본 HTML의 채널은 페이지의 바탕에 섞을 수 있도록 자르기 전의
/// 값이며 0..1을 벗어날 수 있습니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ComputedSrgbColor {
    pub red: f32,
    pub green: f32,
    pub blue: f32,
    pub alpha: f32,
}

impl OpaqueCssSrgb {
    pub(crate) fn from_absolute_color(color: AbsoluteColor) -> Result<Self, &'static str> {
        let color = color.into_srgb_legacy();
        let [red, green, blue, alpha] = *color.raw_components();
        if alpha != 1.0 {
            return Err("computed background-color alpha가 1이 아닙니다");
        }

        Ok(Self {
            red: to_srgb_byte(red)?,
            green: to_srgb_byte(green)?,
            blue: to_srgb_byte(blue)?,
        })
    }

    pub(crate) fn runtime_paint_from_absolute_color(
        color: AbsoluteColor,
    ) -> Result<ComputedBackgroundPaint, &'static str> {
        let color = color.into_srgb_legacy();
        let [red, green, blue, alpha] = *color.raw_components();
        if alpha == 0.0 {
            return Ok(ComputedBackgroundPaint::Transparent);
        }
        if alpha != 1.0 {
            return Err("computed background-color alpha가 0 또는 1이 아닙니다");
        }
        Ok(ComputedBackgroundPaint::Opaque(Self {
            red: to_srgb_byte(red)?,
            green: to_srgb_byte(green)?,
            blue: to_srgb_byte(blue)?,
        }))
    }

    /// 기본 HTML 화면에 칠하는 색입니다. 색 공간과 관계없이 Chrome이 화면에 칠하는 sRGB로 바꿉니다.
    pub(crate) fn displayed_paint_from_absolute_color(
        color: AbsoluteColor,
    ) -> Result<ComputedBackgroundPaint, &'static str> {
        Ok(Self::displayed_paint(
            ComputedCssColor::from_absolute_color(color)?,
        ))
    }

    pub(crate) fn displayed_paint(color: ComputedCssColor) -> ComputedBackgroundPaint {
        let [red, green, blue, alpha] = color.unclipped_displayed_srgb();
        // 범위를 벗어난 값은 정수로 바꾸면서 잘린다.
        let byte = |component: f32| (component * 255.0).round() as u8;
        if alpha == 0.0 {
            ComputedBackgroundPaint::Transparent
        } else if alpha == 1.0 {
            ComputedBackgroundPaint::Opaque(Self {
                red: byte(red),
                green: byte(green),
                blue: byte(blue),
            })
        } else {
            ComputedBackgroundPaint::Translucent(ComputedSrgbColor {
                red,
                green,
                blue,
                alpha,
            })
        }
    }

    pub(crate) fn c19_runtime_paint_from_absolute_color(
        color: AbsoluteColor,
    ) -> Result<ComputedBackgroundPaint, &'static str> {
        let color = ComputedCssColor::from_absolute_color(color)?;
        let [red, green, blue, alpha] = color.gamut_mapped_srgb;
        if alpha == 0.0 {
            return Ok(ComputedBackgroundPaint::Transparent);
        }
        if alpha == 1.0 {
            return Ok(ComputedBackgroundPaint::Opaque(Self {
                red: to_srgb_byte(red)?,
                green: to_srgb_byte(green)?,
                blue: to_srgb_byte(blue)?,
            }));
        }
        if !alpha.is_finite() || !(0.0..=1.0).contains(&alpha) {
            return Err("computed background-color alpha가 유한한 0..1 값이 아닙니다");
        }
        Ok(ComputedBackgroundPaint::Translucent(ComputedSrgbColor {
            red,
            green,
            blue,
            alpha,
        }))
    }
}

fn to_srgb_byte(component: f32) -> Result<u8, &'static str> {
    if !component.is_finite() || !(0.0..=1.0).contains(&component) {
        return Err("computed sRGB 채널이 유한한 0..1 값이 아닙니다");
    }
    Ok((component * 255.0).round() as u8)
}

#[cfg(test)]
mod tests {
    use style::color::AbsoluteColor;

    use super::{ComputedBackgroundPaint, OpaqueCssSrgb};

    #[test]
    fn encoded_srgb_bytes_are_preserved() {
        let color = AbsoluteColor::srgb_legacy(0x11, 0x28, 0x39, 1.0);
        assert_eq!(
            OpaqueCssSrgb::from_absolute_color(color),
            Ok(OpaqueCssSrgb {
                red: 0x11,
                green: 0x28,
                blue: 0x39,
            })
        );
    }

    #[test]
    fn transparency_is_rejected() {
        let color = AbsoluteColor::srgb_legacy(255, 0, 0, 0.5);
        assert_eq!(
            OpaqueCssSrgb::from_absolute_color(color),
            Err("computed background-color alpha가 1이 아닙니다")
        );
    }

    #[test]
    fn legacy_runtime_paint_rejects_partial_alpha() {
        let color = AbsoluteColor::srgb_legacy(1, 2, 3, 0.5);
        assert_eq!(
            OpaqueCssSrgb::runtime_paint_from_absolute_color(color),
            Err("computed background-color alpha가 0 또는 1이 아닙니다")
        );
    }

    #[test]
    fn c19_runtime_paint_preserves_partial_alpha_and_mapped_srgb() {
        let color = AbsoluteColor::srgb_legacy(1, 2, 3, 0.5);
        let paint = OpaqueCssSrgb::c19_runtime_paint_from_absolute_color(color).unwrap();
        let ComputedBackgroundPaint::Translucent(color) = paint else {
            panic!("partial alpha must be preserved")
        };
        assert!((color.red - 1.0 / 255.0).abs() < 0.00001);
        assert!((color.green - 2.0 / 255.0).abs() < 0.00001);
        assert!((color.blue - 3.0 / 255.0).abs() < 0.00001);
        assert_eq!(color.alpha, 0.5);
    }
}
