use style::values::computed::{BorderCornerRadius, Length, LengthPercentage};

/// 기본 HTML 상자의 `border-radius`입니다. 왼쪽 위부터 시계 방향으로 놓습니다.
/// 레이아웃 전에는 백분율의 기준을 알 수 없으므로 계산식을 그대로 둡니다.
#[derive(Clone, Debug, PartialEq)]
pub struct ComputedCornerRadii(pub(crate) [BorderCornerRadius; 4]);

impl ComputedCornerRadii {
    /// 테두리 상자의 너비와 높이에서 모서리마다 가로와 세로 반지름을 구합니다.
    pub fn resolve_css_px(&self, [width, height]: [f32; 2]) -> Option<[[f32; 2]; 4]> {
        let radii = self.0.each_ref().map(|corner| {
            let size = &corner.0;
            [
                size.width.0.resolve(Length::new(width)).px().max(0.0),
                size.height.0.resolve(Length::new(height)).px().max(0.0),
            ]
        });
        let is_finite = radii.iter().flatten().all(|radius| radius.is_finite());
        is_finite.then_some(radii)
    }

    pub(crate) fn is_zero(&self) -> bool {
        let is_zero = |radius: &LengthPercentage| {
            let length = radius.to_length();
            length.is_some_and(|length| length.px() == 0.0)
        };
        self.0
            .iter()
            .all(|corner| is_zero(&corner.0.width.0) || is_zero(&corner.0.height.0))
    }
}
