use spinon_core::NodeId;
use spinon_layout::{LayoutCalcId, LayoutCssMath, LayoutCssMathProperty, LayoutCssMathValue};
use spinon_style::ComputedCssMath;

use crate::StyleLayoutError;

#[derive(Default)]
pub(super) struct CssMathProjector {
    values: Vec<LayoutCssMathValue>,
}

/// 크기나 간격에 쓴 계산식
pub(super) enum ProjectedLength {
    /// 백분율이 없어 바로 정한 길이
    Fixed(f32),
    /// 배치할 때 부모 크기로 계산할 식
    Calc(LayoutCalcId),
}

impl CssMathProjector {
    pub(super) fn project_length(
        &mut self,
        node_id: NodeId,
        property: LayoutCssMathProperty,
        expression: &ComputedCssMath,
    ) -> Result<ProjectedLength, StyleLayoutError> {
        match owned_math(expression).fixed_length(property) {
            Some(length) => Ok(ProjectedLength::Fixed(length)),
            None => self
                .project(node_id, property, expression)
                .map(ProjectedLength::Calc),
        }
    }

    pub(super) fn project(
        &mut self,
        node_id: NodeId,
        property: LayoutCssMathProperty,
        expression: &ComputedCssMath,
    ) -> Result<LayoutCalcId, StyleLayoutError> {
        let id = LayoutCalcId(u32::try_from(self.values.len()).map_err(|_| {
            StyleLayoutError::UnsupportedComputedValue {
                node: node_id,
                property: property.name(),
                value: "레이아웃 계산식 ID 범위를 초과했습니다".to_owned(),
            }
        })?);
        self.values.push(LayoutCssMathValue {
            id,
            node_id,
            property,
            expression: owned_math(expression),
        });
        Ok(id)
    }

    pub(super) fn into_values(self) -> Vec<LayoutCssMathValue> {
        self.values
    }
}

/// 백분율의 기준이 `basis`일 때 계산식의 길이입니다.
pub(super) fn length_at(
    expression: &ComputedCssMath,
    basis: f32,
    property: LayoutCssMathProperty,
) -> Option<f32> {
    owned_math(expression).length_at(basis, property)
}

fn owned_math(value: &ComputedCssMath) -> LayoutCssMath {
    match value {
        ComputedCssMath::Number(value) => LayoutCssMath::Number(*value),
        ComputedCssMath::LengthPx(value) => LayoutCssMath::LengthPx(*value),
        ComputedCssMath::Percentage(value) => LayoutCssMath::Percentage(*value),
        ComputedCssMath::Sum(values) => LayoutCssMath::Sum(values.iter().map(owned_math).collect()),
        ComputedCssMath::Product(values) => {
            LayoutCssMath::Product(values.iter().map(owned_math).collect())
        }
        ComputedCssMath::Negate(value) => LayoutCssMath::Negate(Box::new(owned_math(value))),
        ComputedCssMath::Invert(value) => LayoutCssMath::Invert(Box::new(owned_math(value))),
        ComputedCssMath::Min(values) => LayoutCssMath::Min(values.iter().map(owned_math).collect()),
        ComputedCssMath::Max(values) => LayoutCssMath::Max(values.iter().map(owned_math).collect()),
        ComputedCssMath::Clamp { min, value, max } => LayoutCssMath::Clamp {
            min: Box::new(owned_math(min)),
            value: Box::new(owned_math(value)),
            max: Box::new(owned_math(max)),
        },
    }
}
