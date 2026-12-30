//! 기본 HTML 상자의 배경에 놓는 그러데이션입니다.

use style::{
    color::{
        AbsoluteColor,
        mix::{ColorInterpolationMethod, ColorMixItem, mix_many},
    },
    computed_values::{
        background_attachment::single_value::T as Attachment,
        background_origin::single_value::T as Origin,
    },
    properties::ComputedValues,
    values::{
        computed::{
            AngleOrPercentage, BackgroundClip, BackgroundRepeat, BackgroundSize, CSSPixelLength,
            Color, LengthPercentage,
            image::{EndingShape, Gradient, Image, LineDirection},
        },
        generics::{
            color::ColorMixFlags,
            image::{
                Circle, Ellipse, GradientCompatMode, GradientFlags, GradientItem, ShapeExtent,
            },
            length::GenericLengthPercentageOrAuto,
        },
        specified::{
            background::BackgroundRepeatKeyword,
            position::{HorizontalPositionKeyword, VerticalPositionKeyword},
        },
    },
};

use crate::{ComputedBackgroundPaint, ComputedCssColor, ComputedSrgbColor, OpaqueCssSrgb};

/// 기준 길이의 비율과 CSS 길이를 더한 값입니다.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ComputedLength {
    pub part: f32,
    pub css_px: f32,
}

/// 그러데이션의 모양입니다. 각도는 위에서 시계 방향으로 잰 도입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ComputedGradientShape {
    Angle(f32),
    /// 오른쪽인지와 아래쪽인지
    Corner([bool; 2]),
    Radial {
        is_circle: bool,
        size: ComputedRadialSize,
        center: [ComputedLength; 2],
    },
    Conic {
        from_degrees: f32,
        center: [ComputedLength; 2],
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ComputedRadialSize {
    Side { is_farthest: bool },
    Corner { is_farthest: bool },
    Lengths([ComputedLength; 2]),
}

/// 색이 놓인 자리입니다. 색이 없으면 앞뒤 색의 가운데가 놓일 자리만 정합니다.
#[derive(Clone, Debug, PartialEq)]
pub struct ComputedGradientStop {
    pub color: Option<ComputedBackgroundPaint>,
    pub position: Option<ComputedLength>,
    /// 다음 색까지 가는 길의 비율과 그 자리의 색. sRGB가 아닌 색 공간에서 섞을 때만 있다.
    pub between: Vec<(f32, ComputedBackgroundPaint)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ComputedGradient {
    pub shape: ComputedGradientShape,
    pub stops: Vec<ComputedGradientStop>,
    pub repeats: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ComputedBackgroundRepeat {
    Repeat,
    NoRepeat,
    Space,
    Round,
}

/// 배경의 기준이 되는 상자입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ComputedBackgroundBox {
    Border,
    Padding,
    Content,
    /// 요소의 글이 덮은 자리. 칠할 자리에만 쓴다.
    Text,
}

/// 배경에 놓을 그림입니다. PNG는 실제 문서의 그래프에서만 찾습니다.
#[derive(Clone, Debug, PartialEq)]
pub enum ComputedBackgroundImage {
    Gradient(ComputedGradient),
    Png {
        url: String,
        /// 비율을 보존하는 크기라면 덮기(true) 또는 맞추기(false)입니다.
        cover: Option<bool>,
    },
}

/// 배경 그림 한 층입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct ComputedBackgroundLayer {
    pub image: ComputedBackgroundImage,
    pub position: [ComputedLength; 2],
    /// 정하지 않은 축은 놓을 자리만큼 넓다.
    pub size: [Option<ComputedLength>; 2],
    pub repeat: [ComputedBackgroundRepeat; 2],
    pub origin: ComputedBackgroundBox,
    pub clip: ComputedBackgroundBox,
}

/// 상자의 배경 그림과, 배경색을 칠하는 자리입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct ComputedBackgroundLayers {
    /// 위에 있는 것부터 놓은 그러데이션
    pub layers: Vec<ComputedBackgroundLayer>,
    pub color_clip: ComputedBackgroundBox,
}

impl Default for ComputedBackgroundLayers {
    fn default() -> Self {
        Self {
            layers: Vec::new(),
            color_clip: ComputedBackgroundBox::Border,
        }
    }
}

/// 지원하지 않는 배경의 속성 이름과 이유입니다.
pub(crate) type UnsupportedBackground = (&'static str, &'static str);

/// 색 공간을 바꿔 섞을 때 두 색 사이를 처음에 나누는 수와, 그 하나를 다시 반으로 나누는 횟수입니다.
const MIX_STEPS: u8 = 8;
const MIX_DEPTH: u8 = 6;

impl ComputedBackgroundLayers {
    pub(crate) fn from_computed(computed: &ComputedValues) -> Result<Self, UnsupportedBackground> {
        let background = computed.get_background();
        // 값의 수가 그림보다 적으면 처음부터 되풀이해서 쓴다.
        let clips = &background.background_clip.0;
        let count = background.background_image.0.len();
        let clip_at = |index: usize| match clips[index % clips.len()] {
            BackgroundClip::BorderBox => ComputedBackgroundBox::Border,
            BackgroundClip::PaddingBox => ComputedBackgroundBox::Padding,
            BackgroundClip::ContentBox => ComputedBackgroundBox::Content,
            // 원문의 `text`를 이 이름으로 바꿔 읽었다.
            BackgroundClip::BorderArea => ComputedBackgroundBox::Text,
        };
        let mut layers = Vec::new();
        for (index, image) in background.background_image.0.iter().enumerate() {
            let sizes = &background.background_size.0;
            let sizing = &sizes[index % sizes.len()];
            let image = match image {
                Image::None => continue,
                Image::Gradient(gradient) => {
                    ComputedBackgroundImage::Gradient(gradient_from(gradient, computed)?)
                }
                Image::Url(url) => {
                    let url = url
                        .url()
                        .map(|url| url.as_str())
                        .filter(|url| {
                            url.strip_prefix("spinon:///images/")
                                .and_then(|key| key.strip_suffix(".png"))
                                .is_some_and(|key| {
                                    key.len() == 64
                                        && key.bytes().all(|b| {
                                            b.is_ascii_digit() || (b'a'..=b'f').contains(&b)
                                        })
                                })
                        })
                        .ok_or(("background-image", "그래프 PNG 주소가 아닌 그림"))?;
                    ComputedBackgroundImage::Png {
                        url: url.to_owned(),
                        cover: match sizing {
                            BackgroundSize::Cover => Some(true),
                            BackgroundSize::Contain => Some(false),
                            _ => None,
                        },
                    }
                }
                _ => return Err(("background-image", "지원하지 않는 그림")),
            };
            let attachments = &background.background_attachment.0;
            if attachments[index % attachments.len()] == Attachment::Fixed {
                return Err(("background-attachment", "화면에 붙은 배경"));
            }
            let across = &background.background_position_x.0;
            let down = &background.background_position_y.0;
            let repeats = &background.background_repeat.0;
            let origins = &background.background_origin.0;
            let BackgroundRepeat(repeat_x, repeat_y) = repeats[index % repeats.len()];
            layers.push(ComputedBackgroundLayer {
                image,
                position: [
                    length(&across[index % across.len()])?,
                    length(&down[index % down.len()])?,
                ],
                size: size(sizing)?,
                repeat: [repeat_x, repeat_y].map(repeat),
                origin: match origins[index % origins.len()] {
                    Origin::BorderBox => ComputedBackgroundBox::Border,
                    Origin::PaddingBox => ComputedBackgroundBox::Padding,
                    Origin::ContentBox => ComputedBackgroundBox::Content,
                },
                clip: clip_at(index),
            });
        }
        Ok(Self {
            layers,
            color_clip: clip_at(count.saturating_sub(1)),
        })
    }
}

fn repeat(keyword: BackgroundRepeatKeyword) -> ComputedBackgroundRepeat {
    match keyword {
        BackgroundRepeatKeyword::Repeat => ComputedBackgroundRepeat::Repeat,
        BackgroundRepeatKeyword::NoRepeat => ComputedBackgroundRepeat::NoRepeat,
        BackgroundRepeatKeyword::Space => ComputedBackgroundRepeat::Space,
        BackgroundRepeatKeyword::Round => ComputedBackgroundRepeat::Round,
    }
}

fn size(size: &BackgroundSize) -> Result<[Option<ComputedLength>; 2], UnsupportedBackground> {
    let BackgroundSize::ExplicitSize { width, height } = size else {
        // 그러데이션에는 고유한 비율이 없어서 `cover`와 `contain`도 자리를 가득 채운다.
        return Ok([None; 2]);
    };
    let axis = |value: &GenericLengthPercentageOrAuto<_>| match value {
        GenericLengthPercentageOrAuto::Auto => Ok(None),
        GenericLengthPercentageOrAuto::LengthPercentage(value) => {
            let value: &style::values::generics::NonNegative<LengthPercentage> = value;
            length(&value.0).map(Some)
        }
    };
    Ok([axis(width)?, axis(height)?])
}

/// 백분율과 길이를 더한 값으로 바꿉니다. `min()`처럼 기준 길이에 따라 식이 바뀌는 값은 받지 않습니다.
fn length(value: &LengthPercentage) -> Result<ComputedLength, UnsupportedBackground> {
    let at = |basis: f32| value.resolve(CSSPixelLength::new(basis)).px();
    let css_px = at(0.0);
    let part = (at(1000.0) - css_px) / 1000.0;
    let is_linear = [1.0, 10.0, 100.0, 4000.0]
        .iter()
        .all(|basis| (at(*basis) - (css_px + part * basis)).abs() <= 0.01);
    is_linear
        .then_some(ComputedLength { part, css_px })
        .ok_or(("background-image", "기준 길이에 따라 식이 바뀌는 길이"))
}

fn gradient_from(
    gradient: &Gradient,
    computed: &ComputedValues,
) -> Result<ComputedGradient, UnsupportedBackground> {
    let (shape, method, flags, stops) = match gradient {
        Gradient::Linear {
            direction,
            color_interpolation_method,
            items,
            flags,
            compat_mode,
        } => {
            is_modern(*compat_mode)?;
            let stops = stops(items, computed, length)?;
            (line(*direction), *color_interpolation_method, *flags, stops)
        }
        Gradient::Radial {
            shape,
            position,
            color_interpolation_method,
            items,
            flags,
            compat_mode,
        } => {
            is_modern(*compat_mode)?;
            let (is_circle, size) = radial(shape)?;
            let shape = ComputedGradientShape::Radial {
                is_circle,
                size,
                center: [length(&position.horizontal)?, length(&position.vertical)?],
            };
            let stops = stops(items, computed, length)?;
            (shape, *color_interpolation_method, *flags, stops)
        }
        Gradient::Conic {
            angle,
            position,
            color_interpolation_method,
            items,
            flags,
        } => {
            let shape = ComputedGradientShape::Conic {
                from_degrees: angle.degrees(),
                center: [length(&position.horizontal)?, length(&position.vertical)?],
            };
            let turn = |value: &AngleOrPercentage| {
                let part = match value {
                    AngleOrPercentage::Angle(angle) => angle.degrees() / 360.0,
                    AngleOrPercentage::Percentage(percentage) => percentage.0,
                };
                Ok(ComputedLength { part, css_px: 0.0 })
            };
            let stops = stops(items, computed, turn)?;
            (shape, *color_interpolation_method, *flags, stops)
        }
    };
    Ok(ComputedGradient {
        shape,
        stops: displayed(stops, method)?,
        repeats: flags.contains(GradientFlags::REPEATING),
    })
}

fn is_modern(mode: GradientCompatMode) -> Result<(), UnsupportedBackground> {
    match mode {
        GradientCompatMode::Modern => Ok(()),
        _ => Err(("background-image", "접두사가 붙은 그러데이션")),
    }
}

fn line(direction: LineDirection) -> ComputedGradientShape {
    let is_right = |side| side == HorizontalPositionKeyword::Right;
    let is_bottom = |side| side == VerticalPositionKeyword::Bottom;
    match direction {
        LineDirection::Angle(angle) => ComputedGradientShape::Angle(angle.degrees()),
        LineDirection::Horizontal(side) => {
            ComputedGradientShape::Angle(if is_right(side) { 90.0 } else { 270.0 })
        }
        LineDirection::Vertical(side) => {
            ComputedGradientShape::Angle(if is_bottom(side) { 180.0 } else { 0.0 })
        }
        LineDirection::Corner(across, down) => {
            ComputedGradientShape::Corner([is_right(across), is_bottom(down)])
        }
    }
}

fn radial(shape: &EndingShape) -> Result<(bool, ComputedRadialSize), UnsupportedBackground> {
    let extent = |extent| match extent {
        ShapeExtent::ClosestSide | ShapeExtent::Contain => {
            ComputedRadialSize::Side { is_farthest: false }
        }
        ShapeExtent::FarthestSide => ComputedRadialSize::Side { is_farthest: true },
        ShapeExtent::ClosestCorner => ComputedRadialSize::Corner { is_farthest: false },
        ShapeExtent::FarthestCorner | ShapeExtent::Cover => {
            ComputedRadialSize::Corner { is_farthest: true }
        }
    };
    Ok(match shape {
        EndingShape::Circle(Circle::Radius(radius)) => {
            let radius = ComputedLength {
                part: 0.0,
                css_px: radius.0.px(),
            };
            (true, ComputedRadialSize::Lengths([radius; 2]))
        }
        EndingShape::Circle(Circle::Extent(size)) => (true, extent(*size)),
        EndingShape::Ellipse(Ellipse::Radii(across, down)) => {
            let radii = [length(&across.0)?, length(&down.0)?];
            (false, ComputedRadialSize::Lengths(radii))
        }
        EndingShape::Ellipse(Ellipse::Extent(size)) => (false, extent(*size)),
    })
}

type Stop = (Option<AbsoluteColor>, Option<ComputedLength>);

fn stops<T>(
    items: &[GradientItem<Color, T>],
    computed: &ComputedValues,
    position: impl Fn(&T) -> Result<ComputedLength, UnsupportedBackground>,
) -> Result<Vec<Stop>, UnsupportedBackground> {
    let color = |color: &Color| Some(computed.resolve_color(color));
    let stops = items.iter().map(|item| {
        Ok(match item {
            GradientItem::SimpleColorStop(value) => (color(value), None),
            GradientItem::ComplexColorStop {
                color: value,
                position: at,
            } => (color(value), Some(position(at)?)),
            GradientItem::InterpolationHint(at) => (None, Some(position(at)?)),
        })
    });
    stops.collect()
}

/// 화면에 보이는 색으로 바꾸고, sRGB가 아닌 색 공간에서 섞은 색을 사이에 둡니다.
fn displayed(
    stops: Vec<Stop>,
    method: ColorInterpolationMethod,
) -> Result<Vec<ComputedGradientStop>, UnsupportedBackground> {
    let is_plain = method == ColorInterpolationMethod::srgb();
    let mut displayed = Vec::with_capacity(stops.len());
    for (index, (color, position)) in stops.iter().enumerate() {
        let next = stops[index + 1..]
            .iter()
            .find_map(|(color, _)| color.as_ref());
        let between = match (is_plain, color, next) {
            (false, Some(from), Some(to)) => mixed(method, from, to)?,
            _ => Vec::new(),
        };
        displayed.push(ComputedGradientStop {
            color: color.map(paint).transpose()?,
            position: *position,
            between,
        });
    }
    Ok(displayed)
}

/// 두 색 사이를, 이웃한 색을 sRGB에서 곧게 이어도 차이가 보이지 않을 때까지 나눕니다.
fn mixed(
    method: ColorInterpolationMethod,
    from: &AbsoluteColor,
    to: &AbsoluteColor,
) -> Result<Vec<(f32, ComputedBackgroundPaint)>, UnsupportedBackground> {
    let mix = |share: f32| {
        let items = [
            ColorMixItem::new(*from, 1.0 - share),
            ColorMixItem::new(*to, share),
        ];
        mix_many(method, items, ColorMixFlags::empty())
    };
    // 불투명도를 곱한, 화면에 보이는 색
    let shown = |share: f32| {
        let color = ComputedCssColor::from_absolute_color(mix(share))
            .map_err(|reason| ("background-image", reason))?;
        let [red, green, blue, alpha] = color.unclipped_displayed_srgb();
        let channels = [red, green, blue].map(|channel| channel.clamp(0.0, 1.0) * alpha);
        Ok::<_, UnsupportedBackground>([channels[0], channels[1], channels[2], alpha])
    };
    let mut shares = Vec::new();
    let steps = (0..MIX_STEPS).rev();
    let mut pending: Vec<_> = steps
        .map(|step| {
            (
                [step, step + 1].map(|at| f32::from(at) / f32::from(MIX_STEPS)),
                0,
            )
        })
        .collect();
    while let Some(([start, end], depth)) = pending.pop() {
        let middle = (start + end) / 2.0;
        let [before, inside, after] = [shown(start)?, shown(middle)?, shown(end)?];
        let is_straight = (0..4).all(|channel| {
            let straight = (before[channel] + after[channel]) / 2.0;
            (inside[channel] - straight).abs() <= 0.5 / 255.0
        });
        if is_straight || depth == MIX_DEPTH {
            shares.push(end);
        } else {
            pending.push(([middle, end], depth + 1));
            pending.push(([start, middle], depth + 1));
        }
    }
    // 마지막은 다음 색이다.
    shares.pop();
    let colors = shares.into_iter();
    colors
        .map(|share| Ok((share, paint(mix(share))?)))
        .collect()
}

/// 화면에 보이는 색입니다. 모두 투명한 색도 옆의 색과 섞이므로 빨강, 초록, 파랑을 남깁니다.
fn paint(color: AbsoluteColor) -> Result<ComputedBackgroundPaint, UnsupportedBackground> {
    let failed = |reason| ("background-image", reason);
    let displayed = OpaqueCssSrgb::displayed_paint_from_absolute_color(color);
    Ok(match displayed.map_err(failed)? {
        ComputedBackgroundPaint::Transparent => {
            let color = ComputedCssColor::from_absolute_color(color).map_err(failed)?;
            let [red, green, blue, alpha] = color.unclipped_displayed_srgb();
            ComputedBackgroundPaint::Translucent(ComputedSrgbColor {
                red,
                green,
                blue,
                alpha,
            })
        }
        paint => paint,
    })
}
