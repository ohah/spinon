use taffy::{CoreStyle, MaybeResolve, ResolveOrZero};

use crate::{LayoutEdges, compact_taffy_style::CompactTaffyStyle};

use super::{
    Edges, EffectiveRatio, LayoutBoxSizing, LayoutDimension, LayoutError, LayoutLengthPercentage,
    LayoutStyle, NodeId, RatioBasis, Size, UsedReplacedSize, dimension_to_content,
};

impl super::ReplacedSizingInput {
    /// 부모 콘텐츠나 Grid 영역이 달라질 수 있어 측정마다 입력 사본에서만 계산한다.
    /// Taffy에 전달한 핸들을 그대로 사용해 노드와 속성에 연결된 식을 평가한다.
    pub(in crate::calc_tree) fn resolve_dimensions(
        &mut self,
        projected: &CompactTaffyStyle,
        parent: Size<Option<f32>>,
        min_content_width: bool,
        resolve: impl Fn(*const (), f32) -> f32,
    ) {
        // 백분율 안쪽 여백은 네 면 모두 부모의 너비로 계산한다.
        let padding = projected.padding().resolve_or_zero(parent.width, &resolve);
        let px = LayoutLengthPercentage::LengthPx;
        self.style.padding = LayoutEdges {
            top: px(padding.top),
            right: px(padding.right),
            bottom: px(padding.bottom),
            left: px(padding.left),
        };
        let size = projected.size();
        for (axis, value, basis) in [
            (&mut self.style.width, size.width, parent.width),
            (&mut self.style.height, size.height, parent.height),
        ] {
            // 미정인 축은 최소 콘텐츠 측정과 일반 측정의 처리가 다르므로 식을 남긴다.
            if matches!(axis, LayoutDimension::Calc(_))
                && let Some(size) = value.maybe_resolve(basis, &resolve)
            {
                *axis = LayoutDimension::Fixed(size);
            }
        }
        if !self.has_html_size_limits {
            return;
        }
        let min = projected.min_size();
        let max = projected.max_size();
        // 이미지의 최소 너비 기여분에서는 백분율 상한을 0 기준으로 해석한다.
        // <https://www.w3.org/TR/css-sizing-3/#replaced-percentage-min-contribution>
        let max_width_basis = parent.width.or(min_content_width.then_some(0.0));
        for (bound, value, basis) in [
            (&mut self.style.min_width, min.width, parent.width),
            (&mut self.style.max_width, max.width, max_width_basis),
            (&mut self.style.min_height, min.height, parent.height),
            (&mut self.style.max_height, max.height, parent.height),
        ] {
            if matches!(
                bound,
                LayoutDimension::Percent(_) | LayoutDimension::Calc(_)
            ) {
                // 미정인 축은 보류하고, 확정된 0에는 계산식의 길이 항을 적용한다.
                *bound = match value.maybe_resolve(basis, &resolve) {
                    Some(size) if matches!(bound, LayoutDimension::Percent(_)) => {
                        LayoutDimension::Fixed(super::layout_unit(size))
                    }
                    Some(size) => LayoutDimension::Fixed(size),
                    None => LayoutDimension::Auto,
                };
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Constraints {
    pub(super) min_width: Option<f32>,
    pub(super) max_width: Option<f32>,
    pub(super) min_height: Option<f32>,
    pub(super) max_height: Option<f32>,
}

impl Constraints {
    pub(super) fn from_style(
        node: NodeId,
        style: LayoutStyle,
        edges: Edges,
    ) -> Result<Self, LayoutError> {
        let width_edge = if style.box_sizing == LayoutBoxSizing::BorderBox {
            edges.width
        } else {
            0.0
        };
        let height_edge = if style.box_sizing == LayoutBoxSizing::BorderBox {
            edges.height
        } else {
            0.0
        };
        let min_width = dimension_to_content(node, "min-width", style.min_width, width_edge)?;
        let max_width = dimension_to_content(node, "max-width", style.max_width, width_edge)?;
        let min_height = dimension_to_content(node, "min-height", style.min_height, height_edge)?;
        let max_height = dimension_to_content(node, "max-height", style.max_height, height_edge)?;
        Ok(Self {
            min_width,
            max_width: normalize_max(min_width, max_width),
            min_height,
            max_height: normalize_max(min_height, max_height),
        })
    }
}

pub(super) fn normalize_max(minimum: Option<f32>, maximum: Option<f32>) -> Option<f32> {
    maximum.map(|maximum| minimum.map_or(maximum, |minimum| maximum.max(minimum)))
}

pub(super) fn clamp_to_ratio(
    natural: UsedReplacedSize,
    ratio: EffectiveRatio,
    constraints: Constraints,
    edges: Edges,
) -> (f32, f32) {
    let (width, height) = (natural.content_width, natural.content_height);
    if matches!(ratio.basis, RatioBasis::ContentBox) {
        return clamp_replaced_ratio_size(width, height, ratio.value, constraints);
    }
    // 테두리 상자의 비율에는 여백과 테두리까지 포함한다. 한쪽 길이가 0이어도
    // 상자의 최솟값은 그 축의 테두리와 안쪽 여백보다 작아질 수 없다.
    let bounds = Constraints {
        min_width: Some(constraints.min_width.unwrap_or_default() + edges.width),
        max_width: constraints.max_width.map(|v| v + edges.width),
        min_height: Some(constraints.min_height.unwrap_or_default() + edges.height),
        max_height: constraints.max_height.map(|v| v + edges.height),
    };
    let (w, h) = clamp_replaced_ratio_size(
        width + edges.width,
        height + edges.height,
        ratio.value,
        bounds,
    );
    ((w - edges.width).max(0.), (h - edges.height).max(0.))
}

pub(super) fn clamp_replaced_ratio_size(
    width: f32,
    height: f32,
    ratio: f32,
    constraints: Constraints,
) -> (f32, f32) {
    let min_width = constraints.min_width.unwrap_or(0.0);
    let min_height = constraints.min_height.unwrap_or(0.0);
    let max_width = constraints.max_width.unwrap_or(f32::INFINITY);
    let max_height = constraints.max_height.unwrap_or(f32::INFINITY);
    let width_too_large = width > max_width;
    let width_too_small = width < min_width;
    let height_too_large = height > max_height;
    let height_too_small = height < min_height;

    match (
        width_too_large || width_too_small,
        height_too_large || height_too_small,
    ) {
        (false, false) => (width, height),
        (true, false) if width_too_large => (max_width, (max_width / ratio).max(min_height)),
        (true, false) => (min_width, (min_width / ratio).min(max_height)),
        (false, true) if height_too_large => ((max_height * ratio).max(min_width), max_height),
        (false, true) => ((min_height * ratio).min(max_width), min_height),
        (true, true) if width_too_large && height_too_large => {
            if max_width / width <= max_height / height {
                (max_width, min_height.max(max_width / ratio))
            } else {
                (min_width.max(max_height * ratio), max_height)
            }
        }
        (true, true) if width_too_small && height_too_small => {
            if min_width / width <= min_height / height {
                (max_width.min(min_height * ratio), min_height)
            } else {
                (min_width, max_height.min(min_width / ratio))
            }
        }
        (true, true) if width_too_small && height_too_large => (min_width, max_height),
        (true, true) => (max_width, min_height),
    }
}

pub(super) fn clamp(value: f32, minimum: Option<f32>, maximum: Option<f32>) -> f32 {
    let value = maximum.map_or(value, |maximum| value.min(maximum));
    minimum.map_or(value, |minimum| value.max(minimum))
}
