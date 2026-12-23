use spinon_core::NodeId;
use taffy::{AvailableSpace, geometry::Size};

use crate::{
    LayoutBoxSizing, LayoutDimension, LayoutError, LayoutIntrinsicSize, LayoutLengthPercentage,
    LayoutStyle,
};

use self::constraints::{Constraints, clamp, clamp_to_ratio};
use self::intrinsic_contribution::{PreferredDimensionInput, preferred_dimension_to_content};

#[path = "replaced_sizing/constraints.rs"]
mod constraints;
#[path = "replaced_sizing/intrinsic_contribution.rs"]
mod intrinsic_contribution;
#[cfg(test)]
#[path = "replaced_sizing/tests.rs"]
mod tests;

const DEFAULT_OBJECT_WIDTH: f32 = 300.0;
const DEFAULT_OBJECT_HEIGHT: f32 = 150.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ReplacedSizingInput {
    pub(super) node: NodeId,
    pub(super) style: LayoutStyle,
    pub(super) natural: LayoutIntrinsicSize,
    pub(super) grid_item: bool,
    pub(super) root_html_image: bool,
    // 측정 중 부모 크기가 미정이라 제한이 보류되어도 원래 지정 여부를 유지한다.
    pub(super) has_html_size_limits: bool,
}

impl ReplacedSizingInput {
    pub(super) fn new(
        node: NodeId,
        style: LayoutStyle,
        natural: LayoutIntrinsicSize,
        root_html_image: bool,
    ) -> Self {
        let has_html_size_limits = root_html_image
            && [
                style.min_width,
                style.max_width,
                style.min_height,
                style.max_height,
            ]
            .into_iter()
            .any(|axis| axis != LayoutDimension::Auto);
        Self {
            node,
            style,
            natural,
            root_html_image,
            has_html_size_limits,
            grid_item: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct UsedReplacedSize {
    pub(super) content_width: f32,
    pub(super) content_height: f32,
    /// Taffy leaf size is the outer border box size.
    pub(super) width: f32,
    pub(super) height: f32,
}

#[derive(Clone, Copy)]
struct EffectiveRatio {
    value: f32,
    basis: RatioBasis,
}

#[derive(Clone, Copy)]
enum RatioBasis {
    ContentBox,
    BorderBox,
}

// 1/64 CSS px보다 f32의 간격이 커지는 구간에서는 값을 그대로 사용한다.
pub(super) fn layout_unit(value: f32) -> f32 {
    if value < 131_072.0 {
        (value * 64.0).floor() / 64.0
    } else {
        value
    }
}

pub(super) fn resolve_used_size(
    node: NodeId,
    input: ReplacedSizingInput,
    known_dimensions: Size<Option<f32>>,
    inherent_size: bool,
    parent_size: Size<Option<f32>>,
    available_space: Size<AvailableSpace>,
) -> Result<UsedReplacedSize, LayoutError> {
    let mut style = input.style;
    // 부모 크기 확정 전에는 크기 제한이 있는 이미지의 백분율도 자동으로 측정한다.
    // 최소 너비 기여분은 0 기준을 유지한다.
    // Taffy가 가용 공간을 바꿔 다시 측정할 수 있으므로 매 호출의 입력으로 판단한다.
    if input.root_html_image || input.grid_item || style.aspect_ratio.is_some() {
        for (size, parent, space, block) in [
            (
                &mut style.width,
                parent_size.width,
                available_space.width,
                false,
            ),
            (
                &mut style.height,
                parent_size.height,
                available_space.height,
                true,
            ),
        ] {
            if parent.is_some() {
                continue;
            }
            if input.root_html_image && matches!(size, LayoutDimension::Calc(_)) {
                *size = if space == AvailableSpace::MinContent && !block {
                    LayoutDimension::Fixed(0.0)
                } else {
                    LayoutDimension::Auto
                };
            } else if matches!(size, LayoutDimension::Percent(_))
                && (input.grid_item
                    || style.aspect_ratio.is_some()
                    || input.has_html_size_limits
                    || input.root_html_image && !block && space == AvailableSpace::MaxContent)
                && (space != AvailableSpace::MinContent || block)
            {
                *size = LayoutDimension::Auto;
            }
        }
    }
    if input.root_html_image {
        // 이미지의 `min-content`, `max-content`, `fit-content`는 모두 같은 크기이다.
        // 반대 축의 크기나 제한이 정해지면 `auto`처럼 비율로 구한다.
        for size in [&mut style.width, &mut style.height] {
            if matches!(
                size,
                LayoutDimension::MinContent
                    | LayoutDimension::MaxContent
                    | LayoutDimension::FitContent
            ) {
                *size = LayoutDimension::Auto;
            }
        }
    }
    let edges = edge_sums(node, style)?;
    let ratio = style
        .aspect_ratio
        .map(|value| EffectiveRatio {
            value,
            basis: match style.box_sizing {
                LayoutBoxSizing::ContentBox => RatioBasis::ContentBox,
                LayoutBoxSizing::BorderBox => RatioBasis::BorderBox,
            },
        })
        .or_else(|| {
            input
                .natural
                .natural_aspect_ratio()
                .map(|value| EffectiveRatio {
                    value,
                    basis: RatioBasis::ContentBox,
                })
        });
    let natural_width = input.natural.width;
    let natural_height = input.natural.height;

    let known_width = known_dimensions
        .width
        .map(|value| outer_to_content(node, "width", value, edges.width))
        .transpose()?;
    let known_height = known_dimensions
        .height
        .map(|value| outer_to_content(node, "height", value, edges.height))
        .transpose()?;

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
    let css_width = if inherent_size && known_width.is_none() {
        preferred_dimension_to_content(PreferredDimensionInput {
            node,
            property: "width",
            dimension: style.width,
            edge: width_edge,
            containing_basis: parent_size.width,
            available_space: available_space.width,
            natural: input.natural,
            ratio,
            edges,
        })?
    } else {
        None
    };
    let css_height = if inherent_size && known_height.is_none() {
        preferred_dimension_to_content(PreferredDimensionInput {
            node,
            property: "height",
            dimension: style.height,
            edge: height_edge,
            containing_basis: parent_size.height,
            available_space: available_space.height,
            natural: input.natural,
            ratio,
            edges,
        })?
    } else {
        None
    };
    // 비율로 반대 축을 구하기 전후에 Grid의 1/64 CSS px 단위와 맞춘다.
    let snap = |axis: LayoutDimension, v: f32| {
        if input.grid_item && matches!(axis, LayoutDimension::Percent(_)) {
            layout_unit(v)
        } else {
            v
        }
    };
    let width = known_width.or(css_width).map(|v| snap(style.width, v));
    let height = known_height.or(css_height).map(|v| snap(style.height, v));
    let constraints = Constraints::from_style(node, style, edges)?;

    let (width, height) = match (width, height) {
        (Some(width), Some(height)) => (
            clamp(width, constraints.min_width, constraints.max_width),
            clamp(height, constraints.min_height, constraints.max_height),
        ),
        (Some(width), None) => {
            let width = clamp(width, constraints.min_width, constraints.max_width);
            let height = ratio
                .map(|ratio| height_from_width(width, ratio, edges))
                .or(natural_height)
                .unwrap_or(DEFAULT_OBJECT_HEIGHT);
            let height = snap(style.width, height);
            (
                width,
                clamp(height, constraints.min_height, constraints.max_height),
            )
        }
        (None, Some(height)) => {
            let height = clamp(height, constraints.min_height, constraints.max_height);
            let width = ratio
                .map(|ratio| width_from_height(height, ratio, edges))
                .or(natural_width)
                .unwrap_or(DEFAULT_OBJECT_WIDTH);
            let width = snap(style.height, width);
            (
                clamp(width, constraints.min_width, constraints.max_width),
                height,
            )
        }
        (None, None) => {
            let natural = unconstrained_size(node, natural_width, natural_height, ratio, edges)?;
            if let Some(ratio) = ratio {
                if input.root_html_image {
                    clamp_to_ratio(natural, ratio, constraints, edges)
                } else {
                    constraints::clamp_replaced_ratio_size(
                        natural.content_width,
                        natural.content_height,
                        ratio.value,
                        constraints,
                    )
                }
            } else {
                (
                    clamp(
                        natural.content_width,
                        constraints.min_width,
                        constraints.max_width,
                    ),
                    clamp(
                        natural.content_height,
                        constraints.min_height,
                        constraints.max_height,
                    ),
                )
            }
        }
    };

    validate_used_size(node, width, height)?;
    let outer_width = width + edges.width;
    let outer_height = height + edges.height;
    validate_used_size(node, outer_width, outer_height)?;
    Ok(UsedReplacedSize {
        content_width: width,
        content_height: height,
        width: outer_width,
        height: outer_height,
    })
}

#[derive(Clone, Copy, Debug, Default)]
struct Edges {
    width: f32,
    height: f32,
}

fn edge_sums(node: NodeId, style: LayoutStyle) -> Result<Edges, LayoutError> {
    let lengths = [
        ("padding-top", style.padding.top),
        ("padding-right", style.padding.right),
        ("padding-bottom", style.padding.bottom),
        ("padding-left", style.padding.left),
    ];
    let mut padding = [0.0; 4];
    for (position, (field, value)) in lengths.into_iter().enumerate() {
        padding[position] = match value {
            LayoutLengthPercentage::LengthPx(value) if value.is_finite() && value >= 0.0 => value,
            LayoutLengthPercentage::LengthPx(_) => {
                return Err(LayoutError::InvalidStyle { node, field });
            }
            LayoutLengthPercentage::Auto
            | LayoutLengthPercentage::Percentage(_)
            | LayoutLengthPercentage::Calc(_) => {
                return Err(unsupported(node, "padding은 절대 CSS px만 지원합니다"));
            }
        };
    }
    let border = [
        ("border-top", style.border.top),
        ("border-right", style.border.right),
        ("border-bottom", style.border.bottom),
        ("border-left", style.border.left),
    ];
    let mut border_px = [0.0; 4];
    for (position, (field, value)) in border.into_iter().enumerate() {
        if !value.is_finite() || value < 0.0 {
            return Err(LayoutError::InvalidStyle { node, field });
        }
        border_px[position] = value;
    }
    let edges = Edges {
        width: padding[1] + padding[3] + border_px[1] + border_px[3],
        height: padding[0] + padding[2] + border_px[0] + border_px[2],
    };
    if !edges.width.is_finite() || !edges.height.is_finite() {
        return Err(unsupported(
            node,
            "padding과 border 합계가 유한 CSS px가 아닙니다",
        ));
    }
    Ok(edges)
}

fn dimension_to_content(
    node: NodeId,
    property: &'static str,
    dimension: LayoutDimension,
    edge: f32,
) -> Result<Option<f32>, LayoutError> {
    match dimension {
        LayoutDimension::Auto => Ok(None),
        LayoutDimension::Fixed(value) if value.is_finite() && value >= 0.0 => {
            Ok(Some((value - edge).max(0.0)))
        }
        LayoutDimension::Fixed(_) => Err(LayoutError::InvalidStyle {
            node,
            field: dimension_field(property),
        }),
        LayoutDimension::Percent(_)
        | LayoutDimension::CyclicMinContentPercent(_)
        | LayoutDimension::MinContent
        | LayoutDimension::MaxContent
        | LayoutDimension::FitContent
        | LayoutDimension::Calc(_) => Err(unsupported(
            node,
            "width/height/min/max는 절대 CSS px만 지원합니다",
        )),
    }
}

fn dimension_field(property: &'static str) -> &'static str {
    match property {
        "width" => "width",
        "height" => "height",
        "min-width" => "min_width",
        "max-width" => "max_width",
        "min-height" => "min_height",
        "max-height" => "max_height",
        _ => "width",
    }
}

fn outer_to_content(
    node: NodeId,
    axis: &'static str,
    value: f32,
    edge: f32,
) -> Result<f32, LayoutError> {
    if !value.is_finite() || value < 0.0 {
        return Err(LayoutError::InvalidIntrinsicSize { node, axis });
    }
    Ok((value - edge).max(0.0))
}

fn unconstrained_size(
    node: NodeId,
    natural_width: Option<f32>,
    natural_height: Option<f32>,
    ratio: Option<EffectiveRatio>,
    edges: Edges,
) -> Result<UsedReplacedSize, LayoutError> {
    let size = match (natural_width, natural_height, ratio) {
        (Some(width), Some(_height), Some(ratio)) => UsedReplacedSize {
            content_width: width,
            content_height: height_from_width(width, ratio, edges),
            width: 0.0,
            height: 0.0,
        },
        (Some(width), Some(height), None) => UsedReplacedSize {
            content_width: width,
            content_height: height,
            width: 0.0,
            height: 0.0,
        },
        (Some(width), None, Some(ratio)) => UsedReplacedSize {
            content_width: width,
            content_height: height_from_width(width, ratio, edges),
            width: 0.0,
            height: 0.0,
        },
        (None, Some(height), Some(ratio)) => UsedReplacedSize {
            content_width: width_from_height(height, ratio, edges),
            content_height: height,
            width: 0.0,
            height: 0.0,
        },
        (Some(width), None, None) => UsedReplacedSize {
            content_width: width,
            content_height: DEFAULT_OBJECT_HEIGHT,
            width: 0.0,
            height: 0.0,
        },
        (None, Some(height), None) => UsedReplacedSize {
            content_width: DEFAULT_OBJECT_WIDTH,
            content_height: height,
            width: 0.0,
            height: 0.0,
        },
        (None, None, Some(_)) => {
            return Err(unsupported(
                node,
                "ratio만 있는 auto/auto intrinsic contribution은 지원하지 않습니다",
            ));
        }
        (None, None, None) => UsedReplacedSize {
            content_width: DEFAULT_OBJECT_WIDTH,
            content_height: DEFAULT_OBJECT_HEIGHT,
            width: 0.0,
            height: 0.0,
        },
    };
    validate_used_size(node, size.content_width, size.content_height)?;
    Ok(size)
}

fn height_from_width(width: f32, ratio: EffectiveRatio, edges: Edges) -> f32 {
    match ratio.basis {
        RatioBasis::ContentBox => width / ratio.value,
        RatioBasis::BorderBox => ((width + edges.width) / ratio.value - edges.height).max(0.0),
    }
}

fn width_from_height(height: f32, ratio: EffectiveRatio, edges: Edges) -> f32 {
    match ratio.basis {
        RatioBasis::ContentBox => height * ratio.value,
        RatioBasis::BorderBox => ((height + edges.height) * ratio.value - edges.width).max(0.0),
    }
}

fn validate_used_size(node: NodeId, width: f32, height: f32) -> Result<(), LayoutError> {
    for (axis, value) in [("width", width), ("height", height)] {
        if !value.is_finite() || value < 0.0 {
            return Err(LayoutError::InvalidIntrinsicSize { node, axis });
        }
    }
    Ok(())
}

fn unsupported(node: NodeId, reason: &'static str) -> LayoutError {
    LayoutError::UnsupportedIntrinsicSizing { node, reason }
}
