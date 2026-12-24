//! 글 사이의 요소와 상자를 줄 안에서 위아래로 놓는 자리를 읽습니다.

use spinon_core::NodeId;
use style::{
    properties::{ComputedValues, LonghandId, PropertyDeclarationId},
    values::{
        computed::{Length, LengthPercentage},
        generics::box_::{BaselineShift, BaselineShiftKeyword},
        specified::{AlignmentBaseline, BaselineSource},
    },
};

use super::super::{ComputedCssVerticalAlign, CssCascadeError};

pub(super) fn computed_vertical_align(
    computed: &ComputedValues,
    node: NodeId,
) -> Result<ComputedCssVerticalAlign, CssCascadeError> {
    use ComputedCssVerticalAlign as Align;
    let shift = computed.clone_baseline_shift();
    let alignment = computed.clone_alignment_baseline();
    let is_shifted = match &shift {
        BaselineShift::Keyword(_) => true,
        BaselineShift::Length(length) => length_and_percent(length) != Some((0.0, 0.0)),
    };
    let supported = match alignment {
        // Chrome은 기준을 둘 이상 적은 값을 버린다.
        _ if computed.clone_baseline_source() != BaselineSource::Auto => None,
        AlignmentBaseline::Baseline => match &shift {
            BaselineShift::Keyword(BaselineShiftKeyword::Sub) => Some(Align::Sub),
            BaselineShift::Keyword(BaselineShiftKeyword::Super) => Some(Align::Super),
            BaselineShift::Keyword(BaselineShiftKeyword::Top) => Some(Align::Top),
            BaselineShift::Keyword(BaselineShiftKeyword::Bottom) => Some(Align::Bottom),
            BaselineShift::Keyword(BaselineShiftKeyword::Center) => None,
            BaselineShift::Length(_) if !is_shifted => Some(Align::Baseline),
            BaselineShift::Length(length) => {
                length_and_percent(length).map(|(px, percent)| Align::Length { px, percent })
            }
        },
        _ if is_shifted => None,
        AlignmentBaseline::TextTop => Some(Align::TextTop),
        AlignmentBaseline::TextBottom => Some(Align::TextBottom),
        AlignmentBaseline::Middle => Some(Align::Middle),
    };
    supported.ok_or_else(|| {
        let longhands = [
            LonghandId::BaselineSource,
            LonghandId::AlignmentBaseline,
            LonghandId::BaselineShift,
        ];
        let values = longhands
            .map(|id| computed.computed_value_to_string(PropertyDeclarationId::Longhand(id)));
        CssCascadeError::UnsupportedComputedProperty {
            node,
            property: "vertical-align",
            value: values.join(" "),
        }
    })
}

/// 길이와 백분율을 더한 값으로 나타냅니다. `min()`처럼 기준에 비례하지 않는 값은 나타낼 수 없습니다.
fn length_and_percent(value: &LengthPercentage) -> Option<(f32, f32)> {
    const BASIS: f32 = 1024.0;
    let at = |basis: f32| value.resolve(Length::new(basis)).px();
    let px = at(0.0);
    let percent = (at(BASIS) - px) / BASIS;
    let is_linear = [0.125, 4.0].into_iter().all(|scale| {
        let expected = px + percent * BASIS * scale;
        (at(BASIS * scale) - expected).abs() <= expected.abs().max(1.0) * 1.0e-4
    });
    is_linear.then_some((px, percent))
}
