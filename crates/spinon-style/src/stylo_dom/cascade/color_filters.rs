//! Stylo가 변수와 계산식을 풀어 얻은 색상 필터를 선언 순서대로 보존합니다.

use super::CssCascadeError;
use spinon_core::{ColorFilter, NodeId};
use style::properties::{ComputedValues, LonghandId, PropertyDeclaration, PropertyDeclarationId};
use style::values::generics::effects::GenericFilter as Filter;

/// 색 이외에 이웃 픽셀을 읽거나 외부 자원을 불러와야 하는 함수는 지원하지 않습니다.
pub(super) fn supports(declaration: &PropertyDeclaration) -> bool {
    let PropertyDeclaration::Filter(list) = declaration else {
        return false;
    };
    list.0.len() <= ColorFilter::MAX_COUNT
        && list.0.iter().all(|item| {
            !matches!(
                item,
                Filter::Blur(_) | Filter::DropShadow(_) | Filter::Url(_)
            )
        })
}

pub(super) fn computed(
    style: &ComputedValues,
    node: NodeId,
) -> Result<Vec<ColorFilter>, CssCascadeError> {
    let invalid = || CssCascadeError::UnsupportedComputedProperty {
        node,
        property: "filter",
        value: style.computed_value_to_string(PropertyDeclarationId::Longhand(LonghandId::Filter)),
    };
    let filters = style.clone_filter();
    if filters.0.len() > ColorFilter::MAX_COUNT {
        return Err(invalid());
    }
    filters
        .0
        .iter()
        .map(|item| {
            let color = match item {
                Filter::Brightness(v) => ColorFilter::Brightness(v.0),
                Filter::Contrast(v) => ColorFilter::Contrast(v.0),
                Filter::Grayscale(v) => ColorFilter::Grayscale(v.0),
                Filter::HueRotate(angle) => ColorFilter::HueRotate(angle.degrees()),
                Filter::Invert(v) => ColorFilter::Invert(v.0),
                Filter::Opacity(v) => ColorFilter::Opacity(v.0),
                Filter::Saturate(v) => ColorFilter::Saturate(v.0),
                Filter::Sepia(v) => ColorFilter::Sepia(v.0),
                Filter::Blur(_) | Filter::DropShadow(_) | Filter::Url(_) => return Err(invalid()),
            };
            color.is_valid().then_some(color).ok_or_else(invalid)
        })
        .collect()
}
