/// 한 요소와 자손을 합친 색에 적용하는 CSS 함수입니다. 비율의 단위는 1, 각도의 단위는 도입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ColorFilter {
    Brightness(f32),
    Contrast(f32),
    Grayscale(f32),
    HueRotate(f32),
    Invert(f32),
    Opacity(f32),
    Saturate(f32),
    Sepia(f32),
}

impl ColorFilter {
    /// 한 묶음의 함수 개수입니다. GPU와 화면을 만들기 전의 검증에 같은 한도를 씁니다.
    pub const MAX_COUNT: usize = 16;

    pub fn is_valid(self) -> bool {
        match self {
            Self::Brightness(v) | Self::Contrast(v) | Self::Saturate(v) => v.is_finite() && v >= 0.,
            Self::Grayscale(v) | Self::Invert(v) | Self::Opacity(v) | Self::Sepia(v) => {
                (0.0..=1.0).contains(&v)
            }
            Self::HueRotate(v) => v.is_finite(),
        }
    }
}
