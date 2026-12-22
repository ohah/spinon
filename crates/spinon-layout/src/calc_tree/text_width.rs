use taffy::{AvailableSpace, NodeId, Size};

use super::{CalcLayoutTree, text::TextMeasureResult};
use crate::LayoutError;

impl CalcLayoutTree {
    /// 줄바꿈 후 가장 긴 줄의 길이와 문단이 차지하는 너비는 서로 다를 수 있다.
    /// 너비가 정해지지 않았으면 남은 폭 안에서 내용에 맞춘 너비를 먼저 구한다.
    pub(super) fn measure_text_box(
        &self,
        id: NodeId,
        known: Option<f32>,
        mut space: Size<AvailableSpace>,
    ) -> Result<TextMeasureResult, LayoutError> {
        // 여백이 상자보다 넓어도 콘텐츠 너비는 0보다 작아지지 않는다.
        if let AvailableSpace::Definite(width) = &mut space.width {
            *width = width.max(0.);
        }
        let AvailableSpace::Definite(limit) = space.width else {
            return self.measure_text(id, space);
        };
        if known.is_some() {
            return self.measure_text(id, space);
        }
        let sizes = self.text_intrinsic_inline_sizes(id, self.text_paragraphs[&id].node)?;
        let width = sizes.min_content().max(sizes.max_content().min(limit));
        space.width = AvailableSpace::Definite(width);
        let mut result = self.measure_text(id, space)?;
        result.size.width = width;
        Ok(result)
    }
}
