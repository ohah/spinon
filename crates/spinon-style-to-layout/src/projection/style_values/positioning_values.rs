//! Runtime CSS `position`과 물리 inset 값을 typed layout 입력으로 변환합니다.

use spinon_layout::{LayoutEdges, LayoutPosition, LayoutPositioning};
use spinon_style::{ComputedCssPosition, ComputedCssSpacingValue, ComputedElementStyle};

use super::super::typed_math::{CssMathProjector, length_at};
use super::{
    primitive_values::{required, unsupported_value},
    spacing_values::{layout_math_property, parse_inset},
};
use crate::StyleLayoutError;

/// 붙은 상자가 창의 왼쪽, 위, 오른쪽, 아래 끝에서 지켜야 하는 거리(CSS px)입니다. `auto`인 쪽에는 없습니다. `port`는 창의
/// 너비와 높이입니다.
pub fn sticky_distances(
    element: &ComputedElementStyle,
    port: [f32; 2],
) -> Result<[Option<f32>; 4], StyleLayoutError> {
    let insets = &element.layout_insets;
    let sides = [
        ("left", insets.left, port[0]),
        ("top", insets.top, port[1]),
        ("right", insets.right, port[0]),
        ("bottom", insets.bottom, port[1]),
    ];
    let mut distances = [None; 4];
    for (distance, (name, value, basis)) in distances.iter_mut().zip(sides) {
        let math = element.layout_math_values.get(name);
        let length = match (math, value) {
            (Some(math), _) => {
                let property = layout_math_property(element.node_id, name)?;
                length_at(math, basis, property)
            }
            (None, ComputedCssSpacingValue::Auto) => continue,
            (None, ComputedCssSpacingValue::LengthPx(px)) => Some(px),
            (None, ComputedCssSpacingValue::Percentage(ratio)) => Some(ratio * basis),
            _ => None,
        };
        let length = length.filter(|length| length.is_finite());
        let value = required(element, name)?;
        *distance = Some(length.ok_or_else(|| unsupported_value(element.node_id, name, value))?);
    }
    Ok(distances)
}

pub(super) fn parse_positioning(
    element: &ComputedElementStyle,
    projector: &mut CssMathProjector,
    supports_absolute: bool,
    supports_fixed: bool,
    supports_sticky: bool,
    is_root_html: bool,
) -> Result<LayoutPositioning, StyleLayoutError> {
    #[cfg(not(feature = "c12-5-sticky-fixture-test"))]
    let _ = supports_sticky;
    match element.layout_position {
        ComputedCssPosition::Static => Ok(LayoutPositioning::default()),
        ComputedCssPosition::Relative => Ok(LayoutPositioning {
            position: LayoutPosition::Relative,
            inset: LayoutEdges {
                top: parse_inset(
                    element.node_id,
                    "top",
                    required(element, "top")?,
                    element.layout_insets.top,
                    element.layout_math_values.get("top"),
                    projector,
                )?,
                right: parse_inset(
                    element.node_id,
                    "right",
                    required(element, "right")?,
                    element.layout_insets.right,
                    element.layout_math_values.get("right"),
                    projector,
                )?,
                bottom: parse_inset(
                    element.node_id,
                    "bottom",
                    required(element, "bottom")?,
                    element.layout_insets.bottom,
                    element.layout_math_values.get("bottom"),
                    projector,
                )?,
                left: parse_inset(
                    element.node_id,
                    "left",
                    required(element, "left")?,
                    element.layout_insets.left,
                    element.layout_math_values.get("left"),
                    projector,
                )?,
            },
        }),
        ComputedCssPosition::Absolute if supports_absolute => Ok(LayoutPositioning {
            position: LayoutPosition::Absolute,
            inset: LayoutEdges {
                top: parse_inset(
                    element.node_id,
                    "top",
                    required(element, "top")?,
                    element.layout_insets.top,
                    element.layout_math_values.get("top"),
                    projector,
                )?,
                right: parse_inset(
                    element.node_id,
                    "right",
                    required(element, "right")?,
                    element.layout_insets.right,
                    element.layout_math_values.get("right"),
                    projector,
                )?,
                bottom: parse_inset(
                    element.node_id,
                    "bottom",
                    required(element, "bottom")?,
                    element.layout_insets.bottom,
                    element.layout_math_values.get("bottom"),
                    projector,
                )?,
                left: parse_inset(
                    element.node_id,
                    "left",
                    required(element, "left")?,
                    element.layout_insets.left,
                    element.layout_math_values.get("left"),
                    projector,
                )?,
            },
        }),
        ComputedCssPosition::Fixed if supports_fixed => Ok(LayoutPositioning {
            position: LayoutPosition::Fixed,
            inset: LayoutEdges {
                top: parse_inset(
                    element.node_id,
                    "top",
                    required(element, "top")?,
                    element.layout_insets.top,
                    element.layout_math_values.get("top"),
                    projector,
                )?,
                right: parse_inset(
                    element.node_id,
                    "right",
                    required(element, "right")?,
                    element.layout_insets.right,
                    element.layout_math_values.get("right"),
                    projector,
                )?,
                bottom: parse_inset(
                    element.node_id,
                    "bottom",
                    required(element, "bottom")?,
                    element.layout_insets.bottom,
                    element.layout_math_values.get("bottom"),
                    projector,
                )?,
                left: parse_inset(
                    element.node_id,
                    "left",
                    required(element, "left")?,
                    element.layout_insets.left,
                    element.layout_math_values.get("left"),
                    projector,
                )?,
            },
        }),
        ComputedCssPosition::Sticky if is_root_html => {
            // 붙을 자리는 스크롤할 때마다 그리면서 정한다. 여기서는 계산할 수 없는 거리만 찾는다.
            sticky_distances(element, [0.0; 2])?;
            // 흐름에서는 옮기지 않은 `relative`와 같다.
            Ok(LayoutPositioning {
                position: LayoutPosition::Relative,
                ..Default::default()
            })
        }
        #[cfg(feature = "c12-5-sticky-fixture-test")]
        ComputedCssPosition::Sticky if supports_sticky => {
            if let Err(property) = crate::sticky_insets(element) {
                return Err(unsupported_value(
                    element.node_id,
                    property,
                    required(element, property)?,
                ));
            }
            // Sticky는 Taffy에 normal-flow block으로 전달하고, 위치 제약은 render snapshot에서 적용합니다.
            Ok(LayoutPositioning::default())
        }
        position @ (ComputedCssPosition::Absolute
        | ComputedCssPosition::Fixed
        | ComputedCssPosition::Sticky) => Err(unsupported_value(
            element.node_id,
            "position",
            match position {
                ComputedCssPosition::Absolute => "absolute",
                ComputedCssPosition::Fixed => "fixed",
                ComputedCssPosition::Sticky => "sticky",
                ComputedCssPosition::Static | ComputedCssPosition::Relative => unreachable!(),
            },
        )),
    }
}
