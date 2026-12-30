use spinon_layout::{LayoutBorder, LayoutUsedBoxEdges};
use spinon_render::{
    RuntimeBackgroundBox, RuntimeBackgroundEdges, RuntimeBackgroundLayer, RuntimeBackgroundRepeat,
    RuntimeGradient, RuntimeGradientDirection, RuntimeGradientShape, RuntimeGradientStop,
    RuntimeLength, RuntimePaint, RuntimeRadialSize, RuntimeSrgbColor,
};
use spinon_style::{
    ComputedBackgroundBox, ComputedBackgroundLayers, ComputedBackgroundPaint,
    ComputedBackgroundRepeat, ComputedGradient, ComputedGradientShape, ComputedLength,
    ComputedRadialSize,
};

use super::{StyleRenderError, computed_paint_to_runtime};

/// 상자의 배경에 놓을 그러데이션을 위에 있는 것부터 구합니다.
///
/// 배경색을 테두리 안쪽에만 칠해야 하면 `color`를 색이 하나인 그러데이션으로 바꿔 맨 아래에 놓고
/// 비웁니다.
pub(super) fn layers(
    backgrounds: &ComputedBackgroundLayers,
    edges: LayoutUsedBoxEdges,
    color: &mut RuntimePaint,
) -> Result<Vec<RuntimeBackgroundLayer>, StyleRenderError> {
    let sides = |edges: LayoutBorder| [edges.top, edges.right, edges.bottom, edges.left];
    let edges = RuntimeBackgroundEdges {
        border: sides(edges.border),
        padding: sides(edges.padding),
    };
    let mut layers = Vec::with_capacity(backgrounds.layers.len() + 1);
    for layer in &backgrounds.layers {
        layers.push(RuntimeBackgroundLayer {
            image: match &layer.image {
                spinon_style::ComputedBackgroundImage::Gradient(value) => {
                    spinon_render::RuntimeBackgroundImage::Gradient(gradient(value)?)
                }
                spinon_style::ComputedBackgroundImage::Png { url, cover } => {
                    spinon_render::RuntimeBackgroundImage::GraphPng {
                        url: url.clone(),
                        cover: *cover,
                    }
                }
            },
            position: layer.position.map(length),
            size: layer.size.map(|size| size.map(length)),
            repeat: layer.repeat.map(|repeat| match repeat {
                ComputedBackgroundRepeat::Repeat => RuntimeBackgroundRepeat::Repeat,
                ComputedBackgroundRepeat::NoRepeat => RuntimeBackgroundRepeat::NoRepeat,
                ComputedBackgroundRepeat::Space => RuntimeBackgroundRepeat::Space,
                ComputedBackgroundRepeat::Round => RuntimeBackgroundRepeat::Round,
            }),
            origin: area(layer.origin),
            clip: area(layer.clip),
            edges,
        });
    }
    if let (true, Some(solid)) = (
        backgrounds.color_clip != ComputedBackgroundBox::Border,
        color.color(),
    ) {
        *color = RuntimePaint::None;
        let clip = area(backgrounds.color_clip);
        layers.push(RuntimeBackgroundLayer::solid(solid, clip, edges));
    }
    Ok(layers)
}

/// 페이지에 번진 배경의 그러데이션을 위에 있는 것부터 구합니다. `edges`는 `html`의 것입니다.
pub(super) fn page_layers(
    backgrounds: &ComputedBackgroundLayers,
    edges: LayoutUsedBoxEdges,
) -> Result<Vec<RuntimeBackgroundLayer>, StyleRenderError> {
    // 색은 화면을 지울 때 이미 칠했다.
    let mut layers = layers(backgrounds, edges, &mut RuntimePaint::None)?;
    for layer in &mut layers {
        layer.clip = RuntimeBackgroundBox::Page;
    }
    Ok(layers)
}

fn area(area: ComputedBackgroundBox) -> RuntimeBackgroundBox {
    match area {
        ComputedBackgroundBox::Border => RuntimeBackgroundBox::Border,
        ComputedBackgroundBox::Padding => RuntimeBackgroundBox::Padding,
        ComputedBackgroundBox::Content => RuntimeBackgroundBox::Content,
        ComputedBackgroundBox::Text => RuntimeBackgroundBox::Text,
    }
}

fn length(length: ComputedLength) -> RuntimeLength {
    RuntimeLength {
        part: length.part,
        css_px: length.css_px,
    }
}

fn gradient(gradient: &ComputedGradient) -> Result<RuntimeGradient, StyleRenderError> {
    let shape = match gradient.shape {
        ComputedGradientShape::Angle(degrees) => {
            RuntimeGradientShape::Linear(RuntimeGradientDirection::Degrees(degrees))
        }
        ComputedGradientShape::Corner(ends) => {
            RuntimeGradientShape::Linear(RuntimeGradientDirection::Corner(ends))
        }
        ComputedGradientShape::Radial {
            is_circle,
            size,
            center,
        } => RuntimeGradientShape::Radial {
            is_circle,
            size: match size {
                ComputedRadialSize::Side { is_farthest } => RuntimeRadialSize::Side { is_farthest },
                ComputedRadialSize::Corner { is_farthest } => {
                    RuntimeRadialSize::Corner { is_farthest }
                }
                ComputedRadialSize::Lengths(radii) => RuntimeRadialSize::Lengths(radii.map(length)),
            },
            center: center.map(length),
        },
        ComputedGradientShape::Conic {
            from_degrees,
            center,
        } => RuntimeGradientShape::Conic {
            from_degrees,
            center: center.map(length),
        },
    };
    let mut stops = Vec::with_capacity(gradient.stops.len());
    for stop in &gradient.stops {
        let between = stop.between.iter();
        let between = between.map(|(share, paint)| Ok((*share, color(*paint)?)));
        stops.push(RuntimeGradientStop {
            color: stop.color.map(color).transpose()?,
            position: stop.position.map(length),
            between: between.collect::<Result<_, StyleRenderError>>()?,
        });
    }
    Ok(RuntimeGradient::new(shape, stops, gradient.repeats)?)
}

/// 투명한 색도 다른 색과 섞이므로 남깁니다.
fn color(paint: ComputedBackgroundPaint) -> Result<RuntimeSrgbColor, StyleRenderError> {
    match computed_paint_to_runtime(paint)?.color() {
        Some(color) => Ok(color),
        None => Ok(RuntimeSrgbColor::new(0.0, 0.0, 0.0, 0.0)?),
    }
}
