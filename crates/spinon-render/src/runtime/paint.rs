use crate::OpaqueCssSrgb;

use super::RuntimeRenderError;

/// encoded sRGB 색과 CSS alpha를 보존하는 내부 paint 색입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RuntimeSrgbColor {
    red: f32,
    green: f32,
    blue: f32,
    alpha: f32,
}

impl RuntimeSrgbColor {
    pub fn new(red: f32, green: f32, blue: f32, alpha: f32) -> Result<Self, RuntimeRenderError> {
        if [red, green, blue, alpha]
            .iter()
            .any(|component| !component.is_finite() || !(0.0..=1.0).contains(component))
        {
            return Err(RuntimeRenderError::InvalidPaintColor);
        }
        Ok(Self {
            red,
            green,
            blue,
            alpha,
        })
    }

    pub const fn red(self) -> f32 {
        self.red
    }

    pub const fn green(self) -> f32 {
        self.green
    }

    pub const fn blue(self) -> f32 {
        self.blue
    }

    pub const fn alpha(self) -> f32 {
        self.alpha
    }
}

/// 투명, 불투명 sRGB 또는 alpha가 있는 sRGB 단색 배경 paint입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RuntimePaint {
    None,
    Opaque(OpaqueCssSrgb),
    Color(RuntimeSrgbColor),
}

impl RuntimePaint {
    /// 칠할 색입니다. 칠하지 않으면 `None`입니다.
    pub fn color(self) -> Option<RuntimeSrgbColor> {
        match self {
            Self::None => None,
            Self::Color(color) => Some(color),
            Self::Opaque(color) => {
                let channel = |value: u8| f32::from(value) / 255.0;
                Some(RuntimeSrgbColor {
                    red: channel(color.red()),
                    green: channel(color.green()),
                    blue: channel(color.blue()),
                    alpha: 1.0,
                })
            }
        }
    }
}
