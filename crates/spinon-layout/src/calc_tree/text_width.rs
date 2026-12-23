use taffy::{
    AvailableSpace, BoxSizing, CoreStyle, LayoutPartialTree, MaybeResolve, NodeId, ResolveOrZero,
    Size,
};

use spinon_core::WritingMode;

use super::{CalcLayoutTree, text::TextMeasureResult};
use crate::{LayoutError, compact_taffy_style::CompactTaffyStyle};

impl CalcLayoutTree {
    /// `min-width`와 `max-width`를 안쪽 여백과 테두리를 뺀 글자 영역의 너비로 돌려준다.
    pub(super) fn text_width_limits(
        &self,
        style: &CompactTaffyStyle,
        parent_width: Option<f32>,
    ) -> [Option<f32>; 2] {
        let resolve = |value, basis| self.resolve_calc_value(value, basis);
        let edges = if style.box_sizing() == BoxSizing::ContentBox {
            0.
        } else {
            (style.padding().resolve_or_zero(parent_width, resolve)
                + style.border().resolve_or_zero(parent_width, resolve))
            .horizontal_axis_sum()
        };
        [style.min_size().width, style.max_size().width].map(|limit| {
            limit
                .maybe_resolve(parent_width, resolve)
                .map(|width: f32| (width - edges).max(0.))
        })
    }

    /// 줄바꿈 후 가장 긴 줄의 길이와 문단이 차지하는 너비는 서로 다를 수 있다.
    /// 너비가 정해지지 않았으면 남은 폭 안에서 내용에 맞춘 너비를 먼저 구한다.
    /// `limits`는 안쪽 여백과 테두리를 뺀 `min-width`와 `max-width`다.
    pub(super) fn measure_text_box(
        &self,
        id: NodeId,
        known: Option<f32>,
        [min, max]: [Option<f32>; 2],
        mut space: Size<AvailableSpace>,
    ) -> Result<TextMeasureResult, LayoutError> {
        // 여백이 상자보다 넓어도 콘텐츠 너비는 0보다 작아지지 않는다.
        if let AvailableSpace::Definite(width) = &mut space.width {
            *width = width.max(0.);
        }
        let definite = matches!(space.width, AvailableSpace::Definite(_));
        let paragraph = &self.text_paragraphs[&id];
        if known.is_some()
            || (!definite && min.is_none() && max.is_none())
            || paragraph.style.writing_mode != WritingMode::HorizontalTb
        {
            return self.measure_text(id, space);
        }
        let sizes = self.text_intrinsic_inline_sizes(id, paragraph.node)?;
        let content = match space.width {
            AvailableSpace::Definite(limit) => {
                sizes.min_content().max(sizes.max_content().min(limit))
            }
            AvailableSpace::MinContent => sizes.min_content(),
            AvailableSpace::MaxContent => sizes.max_content(),
        };
        // 가장 긴 단어가 상한보다 넓으면 상한이 이긴다. 글자는 상자 밖으로 넘친다.
        let width = max
            .map_or(content, |max| content.min(max))
            .max(min.unwrap_or(0.));
        if width == content && !definite {
            return self.measure_text(id, space);
        }
        space.width = AvailableSpace::Definite(width);
        let mut result = self.measure_text(id, space)?;
        result.size.width = width;
        Ok(result)
    }
}
