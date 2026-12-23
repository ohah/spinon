use crate::stylo_dom::cascade::snapshot::{
    ComputedAspectRatioSizingBox, ComputedLayoutAspectRatio, ComputedStyleProfile,
};
use spinon_core::NodeId;
use style::{properties::ComputedValues, values::generics::position::PreferredRatio};

use crate::stylo_dom::cascade::CssCascadeError;

pub(crate) fn computed_layout_aspect_ratio(
    computed: &ComputedValues,
    node: NodeId,
    profile: ComputedStyleProfile,
    is_html_image: bool,
) -> Result<Option<ComputedLayoutAspectRatio>, CssCascadeError> {
    let value = computed.clone_aspect_ratio();
    let PreferredRatio::Ratio(ratio) = value.ratio else {
        return Ok(None);
    };

    // 원본이 있는 이미지의 auto 비율은 디코드한 크기를 우선한다.
    // 계산값 직렬화는 보존하고, 레이아웃에서 자연 비율을 대체하지 않는다.
    if value.auto && is_html_image && profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 {
        return Ok(None);
    }
    if ratio.is_degenerate() {
        return Ok(None);
    }
    if value.auto
        && !matches!(
            profile,
            ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
                | ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
        )
    {
        return Err(CssCascadeError::UnsupportedComputedAspectRatio {
            node,
            reason: "auto <ratio>의 content-box 의미는 기본 HTML과 C11.4 direct-text fixture profile에서만 보존합니다"
                .into(),
        });
    }

    let numerator = (ratio.0).0;
    let denominator = (ratio.1).0;
    let width_over_height = numerator / denominator;
    // Chrome은 나눈 값이 0이나 무한대가 되는 비율을 쓰지 않는다.
    if profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
        && (width_over_height == 0.0 || width_over_height.is_infinite())
    {
        return Ok(None);
    }
    if !numerator.is_finite()
        || !denominator.is_finite()
        || numerator <= 0.0
        || denominator <= 0.0
        || !width_over_height.is_finite()
        || width_over_height <= 0.0
    {
        return Err(CssCascadeError::UnsupportedComputedAspectRatio {
            node,
            reason: format!("ratio가 유한한 양수 f32가 아닙니다: {numerator} / {denominator}"),
        });
    }

    Ok(Some(ComputedLayoutAspectRatio {
        ratio: width_over_height,
        numerator,
        denominator,
        sizing_box: if value.auto {
            ComputedAspectRatioSizingBox::ContentBox
        } else {
            ComputedAspectRatioSizingBox::BoxSizing
        },
    }))
}

/// 계산값의 표시 정밀도만 맞춘다. 레이아웃은 Stylo의 원래 수치를 사용한다.
fn ratio_component(value: f32) -> String {
    if value.abs() <= 8.0 * f32::EPSILON {
        return "0".to_owned();
    }
    if !value.is_finite() {
        return value.to_string();
    }

    // 반올림으로 자릿수가 늘어나는 경우에도 반올림 후의 지수로 표기를 정한다.
    let rounded = format!("{value:.5e}");
    let (mantissa, exponent) = rounded.split_once('e').expect("유한한 수의 지수 표기");
    let exponent: i32 = exponent.parse().expect("f32의 십진 지수");
    if !(-4..=5).contains(&exponent) {
        let mantissa = mantissa.trim_end_matches('0').trim_end_matches('.');
        return format!("{mantissa}e{exponent:+03}");
    }
    let decimals = (5 - exponent) as usize;
    let fixed = format!("{value:.decimals$}");
    if decimals == 0 {
        fixed
    } else {
        fixed.trim_end_matches('0').trim_end_matches('.').to_owned()
    }
}

/// 퇴화 비율은 크기 계산에서만 auto와 같고 스냅샷에는 숫자 쌍을 남긴다.
pub(crate) fn computed_aspect_ratio_serialization(computed: &ComputedValues) -> String {
    let value = computed.clone_aspect_ratio();
    let ratio = match value.ratio {
        PreferredRatio::None => return "auto".to_owned(),
        PreferredRatio::Ratio(ratio) => ratio,
    };
    let numerator = (ratio.0).0;
    let denominator = (ratio.1).0;
    let pair = format!(
        "{} / {}",
        ratio_component(numerator),
        ratio_component(denominator)
    );
    if value.auto {
        format!("auto {pair}")
    } else {
        pair
    }
}

#[cfg(test)]
mod tests {
    use super::ratio_component;

    #[test]
    fn chrome_ratio_component_precision() {
        for (number, expected) in [
            (16.0 / 9.0, "1.77778"),
            (-0.0, "0"),
            (8.0 * f32::EPSILON, "0"),
            (9.536_744e-7, "9.53674e-07"),
            (1.0e-5, "1e-05"),
            (1.0e-4, "0.0001"),
            (9.999_996e-5, "0.0001"),
            (0.003_141_6, "0.0031416"),
            (9.999_999, "10"),
            (100_000.5, "100000"),
            (123_455.5, "123456"),
            (123_456.5, "123456"),
            (999_999.9, "1e+06"),
            (12_345_678.0, "1.23457e+07"),
            (1.0e21, "1e+21"),
        ] {
            assert_eq!(ratio_component(number), expected, "{number}");
        }
    }
}
