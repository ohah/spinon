use style::values::computed::{Length, position::Position};

/// 기본 HTML 이미지에 적용된 두 축의 위치식입니다.
/// 레이아웃 전에는 백분율의 기준을 알 수 없으므로 계산식을 그대로 둡니다.
#[derive(Clone, Debug, PartialEq)]
pub struct ComputedObjectPosition(pub(crate) Position);

impl ComputedObjectPosition {
    /// 두 축이 모두 백분율이면 그림의 크기가 바뀌어도 같은 비율을 쓸 수 있습니다.
    pub fn percentages(&self) -> Option<[f32; 2]> {
        let x = self.0.horizontal.to_percentage()?.0;
        let y = self.0.vertical.to_percentage()?.0;
        Some([x * 100., y * 100.])
    }

    /// 콘텐츠 크기에서 맞춤 후 그림 크기를 뺀 값으로 위치를 계산합니다.
    /// cover로 인해 여유 공간이 음수가 되어도 0으로 제한하지 않습니다.
    pub fn resolve_css_px(&self, space: [f32; 2]) -> Option<[f32; 2]> {
        if !space.into_iter().all(f32::is_finite) {
            return None;
        }
        let offset = [
            self.0.horizontal.resolve(Length::new(space[0])).px(),
            self.0.vertical.resolve(Length::new(space[1])).px(),
        ];
        offset.into_iter().all(f32::is_finite).then_some(offset)
    }
}
