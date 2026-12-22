use taffy::LayoutPartialTree;
use taffy::{
    AvailableSpace, CoreStyle, Dimension, MaybeResolve, NodeId, ResolveOrZero, Size,
    style::BoxSizing,
};

use super::{CalcLayoutTree, text::TextMeasureResult};
use crate::LayoutError;

impl CalcLayoutTree {
    /// 줄바꿈 후 가장 긴 줄의 길이와 문단이 차지하는 너비는 서로 다를 수 있다.
    /// Flex가 주축 길이를 이미 정했으면 해당 너비를 그대로 사용한다.
    pub(super) fn measure_text_box(
        &self,
        id: NodeId,
        known: Option<f32>,
        parent: Option<f32>,
        mut space: Size<AvailableSpace>,
    ) -> Result<TextMeasureResult, LayoutError> {
        // 여백이 상자보다 넓어도 콘텐츠 너비는 0보다 작아지지 않는다.
        if let AvailableSpace::Definite(width) = &mut space.width {
            *width = width.max(0.);
        }
        let item = self.node(id);
        let style = &item.style;
        let axis = style.size().width;
        let column = item.column_text;
        let AvailableSpace::Definite(limit) = space.width else {
            return self.measure_text(id, space);
        };
        if known.is_some()
            || !(axis == Dimension::fit_content()
                || column
                    && (axis.is_auto()
                        || axis == Dimension::min_content()
                        || axis == Dimension::max_content()))
        {
            return self.measure_text(id, space);
        }
        let sizes = self.text_intrinsic_inline_sizes(id, self.text_paragraphs[&id].node)?;
        let intrinsic = if axis == Dimension::min_content() {
            sizes.min_content()
        } else if axis == Dimension::max_content() {
            sizes.max_content()
        } else {
            sizes.min_content().max(sizes.max_content().min(limit))
        };
        let resolve = |handle, basis| self.resolve_calc_value(handle, basis);
        let edge = if style.box_sizing() == BoxSizing::BorderBox {
            let padding = style.padding().resolve_or_zero(parent, resolve);
            let border = style.border().resolve_or_zero(parent, resolve);
            padding.left + padding.right + border.left + border.right
        } else {
            0.
        };
        let min = style
            .min_size()
            .width
            .maybe_resolve(parent, resolve)
            .map_or(0., |w| (w - edge).max(0.));
        let max = style
            .max_size()
            .width
            .maybe_resolve(parent, resolve)
            .map_or(f32::INFINITY, |w| (w - edge).max(0.));
        let width = intrinsic.min(max).max(min);
        space.width = AvailableSpace::Definite(width);
        let mut result = self.measure_text(id, space)?;
        result.size.width = width;
        Ok(result)
    }
}
