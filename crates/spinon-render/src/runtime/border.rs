use super::dashes::DashStyle;
use super::{RuntimePaint, RuntimeRenderError, RuntimeSrgbColor};

/// 테두리의 모양입니다. 너비가 0인 변에는 의미가 없습니다.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum RuntimeBorderStyle {
    #[default]
    Solid,
    Double,
    Groove,
    Ridge,
    Inset,
    Outset,
    Dashed,
    Dotted,
}

/// 한 물리 방향 테두리 변의 너비와 모양, 색입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RuntimeBorderSide {
    width_css_px: f32,
    paint: RuntimePaint,
    style: RuntimeBorderStyle,
}

impl RuntimeBorderSide {
    pub fn new(width_css_px: f32, paint: RuntimePaint) -> Result<Self, RuntimeRenderError> {
        if !width_css_px.is_finite() || width_css_px < 0.0 {
            return Err(RuntimeRenderError::InvalidBorderWidth);
        }
        Ok(Self {
            width_css_px,
            paint,
            style: RuntimeBorderStyle::Solid,
        })
    }

    pub const fn with_style(mut self, style: RuntimeBorderStyle) -> Self {
        self.style = style;
        self
    }

    pub const fn none() -> Self {
        Self {
            width_css_px: 0.0,
            paint: RuntimePaint::None,
            style: RuntimeBorderStyle::Solid,
        }
    }

    pub const fn width_css_px(self) -> f32 {
        self.width_css_px
    }

    pub const fn paint(self) -> RuntimePaint {
        self.paint
    }

    pub const fn style(self) -> RuntimeBorderStyle {
        self.style
    }

    /// 빈틈없이 불투명해서 아래의 배경이 보이지 않는지 여부입니다.
    pub fn hides_background(self) -> bool {
        let is_opaque = self.paint.color().is_some_and(|color| color.alpha() == 1.0);
        self.width_css_px > 0.0
            && is_opaque
            && !matches!(
                self.style,
                RuntimeBorderStyle::Double
                    | RuntimeBorderStyle::Dashed
                    | RuntimeBorderStyle::Dotted
            )
    }

    pub(super) const fn dash_style(self) -> Option<DashStyle> {
        match self.style {
            RuntimeBorderStyle::Dashed => Some(DashStyle::Dashed),
            RuntimeBorderStyle::Dotted => Some(DashStyle::Dotted),
            _ => None,
        }
    }
}

/// 네 변의 테두리입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RuntimeBorder {
    top: RuntimeBorderSide,
    right: RuntimeBorderSide,
    bottom: RuntimeBorderSide,
    left: RuntimeBorderSide,
}

/// 기기 픽셀에 맞춘 단색 사각형입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RuntimePixelRect {
    /// 왼쪽, 위, 오른쪽, 아래 끝
    pub edges: [i32; 4],
    pub color: RuntimeSrgbColor,
}

impl RuntimeBorder {
    pub const fn none() -> Self {
        Self {
            top: RuntimeBorderSide::none(),
            right: RuntimeBorderSide::none(),
            bottom: RuntimeBorderSide::none(),
            left: RuntimeBorderSide::none(),
        }
    }

    pub const fn new(
        top: RuntimeBorderSide,
        right: RuntimeBorderSide,
        bottom: RuntimeBorderSide,
        left: RuntimeBorderSide,
    ) -> Self {
        Self {
            top,
            right,
            bottom,
            left,
        }
    }

    pub const fn top(self) -> RuntimeBorderSide {
        self.top
    }

    pub const fn right(self) -> RuntimeBorderSide {
        self.right
    }

    pub const fn bottom(self) -> RuntimeBorderSide {
        self.bottom
    }

    pub const fn left(self) -> RuntimeBorderSide {
        self.left
    }

    /// 상자의 크기가 `size` 픽셀일 때 위, 오른쪽, 아래, 왼쪽 변이 차지하는 픽셀 수입니다.
    pub(super) fn pixel_widths(self, [width, height]: [i32; 2], scale: [f64; 2]) -> [i32; 4] {
        let pixels = |side: RuntimeBorderSide, scale: f64| {
            let width = f64::from(side.width_css_px);
            if width > 0.0 {
                ((width * scale).round() as i32).max(1)
            } else {
                0
            }
        };
        let top = pixels(self.top, scale[1]).min(height);
        let bottom = pixels(self.bottom, scale[1]).min(height - top);
        let left = pixels(self.left, scale[0]).min(width);
        let right = pixels(self.right, scale[0]).min(width - left);
        [top, right, bottom, left]
    }

    fn has_dashes(self) -> bool {
        let sides = [self.top, self.right, self.bottom, self.left];
        let is_visible = |side: &RuntimeBorderSide| {
            side.width_css_px > 0.0 && side.paint.color().is_some_and(|color| color.alpha() > 0.0)
        };
        let mut visible = sides.iter().filter(|side| is_visible(side));
        visible.any(|side| side.dash_style().is_some())
    }

    /// 테두리를 기기 픽셀에 맞춘 사각형으로 나눕니다. 사각형은 서로 겹치지 않습니다.
    ///
    /// `outer`는 픽셀에 맞춘 테두리 상자의 왼쪽, 위, 오른쪽, 아래 끝이고 `scale`은 CSS 1px이
    /// 차지하는 가로와 세로 픽셀 수입니다. 맞닿은 두 변은 바깥 모서리와 안쪽 모서리를 잇는
    /// 대각선에서 나눕니다. 대각선이 지나는 픽셀은 Chrome처럼 네 점을 찍어 색을 섞습니다.
    pub fn pixel_rects(self, outer: [i32; 4], scale: [f64; 2]) -> Vec<RuntimePixelRect> {
        let mut rects = Vec::new();
        let [left, top, right, bottom] = outer;
        let (width, height) = (right.saturating_sub(left), bottom.saturating_sub(top));
        if width <= 0 || height <= 0 {
            return rects;
        }
        if self.has_dashes() {
            return super::rounded_pixel_rects(None, self, Default::default(), outer, scale);
        }
        let [top_width, right_width, bottom_width, left_width] =
            self.pixel_widths([width, height], scale);
        let [top_side, bottom_side] = [
            (self.top, top_width, true),
            (self.bottom, bottom_width, false),
        ]
        .map(|(side, width, leads)| Side::new(side, width, leads));
        let [left_side, right_side] = [
            (self.left, left_width, true),
            (self.right, right_width, false),
        ]
        .map(|(side, width, leads)| Side::new(side, width, leads));

        for (horizontal, flips_y) in [(&top_side, false), (&bottom_side, true)] {
            let mut ends = [0, width];
            for (vertical, flips_x) in [(&left_side, false), (&right_side, true)] {
                let corner = Corner {
                    horizontal,
                    vertical,
                    flips: [flips_x, flips_y],
                };
                if corner.is_continuous() {
                    continue;
                }
                corner.add_to(&mut rects, |[from_x, from_y, to_x, to_y]| {
                    let (from_x, to_x) = match flips_x {
                        false => (left + from_x, left + to_x),
                        true => (right - to_x, right - from_x),
                    };
                    let (from_y, to_y) = match flips_y {
                        false => (top + from_y, top + to_y),
                        true => (bottom - to_y, bottom - from_y),
                    };
                    [from_x, from_y, to_x, to_y]
                });
                match flips_x {
                    false => ends[0] = vertical.width,
                    true => ends[1] = width - vertical.width,
                }
            }
            for stripe in horizontal.stripes() {
                let (from, to) = match flips_y {
                    false => (top + stripe.from, top + stripe.to),
                    true => (bottom - stripe.to, bottom - stripe.from),
                };
                add(
                    &mut rects,
                    [left + ends[0], from, left + ends[1], to],
                    stripe.color,
                );
            }
        }
        for (vertical, flips_x) in [(&left_side, false), (&right_side, true)] {
            for stripe in vertical.stripes() {
                let (from, to) = match flips_x {
                    false => (left + stripe.from, left + stripe.to),
                    true => (right - stripe.to, right - stripe.from),
                };
                add(
                    &mut rects,
                    [from, top + top_width, to, bottom - bottom_width],
                    stripe.color,
                );
            }
        }
        rects
    }
}

/// 네 꼭짓점과 색입니다.
pub(super) type Quad = ([[f64; 2]; 4], RuntimeSrgbColor);

impl RuntimeBorder {
    /// 각진 상자의 테두리를 변마다 사다리꼴로 나눕니다. 맞닿은 두 변은 바깥 모서리와 안쪽 모서리를 잇는 대각선에서
    /// 만나고, 두 줄인 변은 줄마다 나눕니다. 점선이 있으면 없습니다.
    pub(super) fn quads(self, outer: [i32; 4], scale: [f64; 2]) -> Option<Vec<Quad>> {
        if self.has_dashes() {
            return None;
        }
        let [left, top, right, bottom] = outer.map(f64::from);
        let widths = self.pixel_widths([outer[2] - outer[0], outer[3] - outer[1]], scale);
        let [top_width, right_width, bottom_width, left_width] = widths;
        // 변마다, 바깥에서 안쪽으로 가는 방향의 두 끝과 이웃한 두 변의 너비
        let sides = [
            (
                self.top,
                top_width,
                true,
                [[left, top], [right, top]],
                [left_width, right_width],
                [1.0, 1.0],
            ),
            (
                self.right,
                right_width,
                false,
                [[right, top], [right, bottom]],
                [top_width, bottom_width],
                [-1.0, 1.0],
            ),
            (
                self.bottom,
                bottom_width,
                false,
                [[left, bottom], [right, bottom]],
                [left_width, right_width],
                [1.0, -1.0],
            ),
            (
                self.left,
                left_width,
                true,
                [[left, top], [left, bottom]],
                [top_width, bottom_width],
                [1.0, 1.0],
            ),
        ];
        let quads = sides.into_iter().enumerate().flat_map(
            |(index, (side, width, leads, [start, end], beside, toward))| {
                let is_vertical = index % 2 == 1;
                // 바깥쪽 끝에서 `depth`만큼 들어간 선의 두 끝
                let line = move |depth: i32| {
                    let part = f64::from(depth) / f64::from(width);
                    let [from, to] = beside.map(|width| f64::from(width) * part);
                    let depth = f64::from(depth);
                    match is_vertical {
                        true => [
                            [start[0] + depth * toward[0], start[1] + from],
                            [end[0] + depth * toward[0], end[1] - to],
                        ],
                        false => [
                            [start[0] + from, start[1] + depth * toward[1]],
                            [end[0] - to, end[1] + depth * toward[1]],
                        ],
                    }
                };
                let stripes = Side::new(side, width, leads).stripes;
                stripes.into_iter().flatten().map(move |stripe| {
                    let ([a, b], [d, c]) = (line(stripe.from), line(stripe.to));
                    ([a, b, c, d], stripe.color)
                })
            },
        );
        Some(quads.collect())
    }
}

/// 기기 픽셀로 잰 좌표를 가장 가까운 픽셀 경계로 옮깁니다. 반 픽셀은 오른쪽과 아래로 옮깁니다.
///
/// CSS 좌표를 오가며 생긴 오차로 반 픽셀보다 아주 조금 작아진 좌표도 반 픽셀로 봅니다. 아주 먼 좌표는
/// 정수의 끝에서 멈춥니다.
pub fn snap_to_pixel(px: f64) -> i32 {
    const SLACK: f64 = 1.0 / 1024.0;
    (px + 0.5 + SLACK).floor() as i32
}

/// 기기 픽셀로 잰 사각형의 왼쪽, 위, 오른쪽, 아래 끝을 [`snap_to_pixel`]로 옮깁니다. 이웃한 상자의 맞닿은 끝은 언제나
/// 같은 자리로 가므로 틈이 생기지 않습니다. 가는 상자가 사라지지 않도록, 1/16픽셀보다 넓으면 적어도 한 픽셀을 차지합니다.
pub fn snap_edges([left, top, right, bottom]: [f64; 4]) -> [i32; 4] {
    let snap = |start: f64, end: f64| {
        let (first, last) = (snap_to_pixel(start), snap_to_pixel(end));
        // 크기는 1/64픽셀 단위로 버린 다음에 견준다.
        let units = ((end - start) * 64.0 + 1.0 / 128.0).floor();
        let is_thin = first == last && units > 4.0;
        (first, last.saturating_add(i32::from(is_thin)))
    };
    let ((left, right), (top, bottom)) = (snap(left, right), snap(top, bottom));
    [left, top, right, bottom]
}

fn add(rects: &mut Vec<RuntimePixelRect>, edges: [i32; 4], color: RuntimeSrgbColor) {
    if edges[0] < edges[2] && edges[1] < edges[3] {
        rects.push(RuntimePixelRect { edges, color });
    }
}

/// 바깥쪽 끝에서 잰 깊이가 같은 색으로 이어지는 띠입니다.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Stripe {
    from: i32,
    to: i32,
    pub(super) color: RuntimeSrgbColor,
}

/// 기기 픽셀로 바꾼 한 변입니다.
pub(super) struct Side {
    width: i32,
    pub(super) stripes: [Option<Stripe>; 2],
}

impl Side {
    /// `leads`는 위쪽이나 왼쪽 변인지 나타냅니다.
    pub(super) fn new(side: RuntimeBorderSide, width: i32, leads: bool) -> Self {
        let Some(color) = side.paint.color().filter(|_| width > 0) else {
            return Self {
                width,
                stripes: [None; 2],
            };
        };
        let stripe = |from, to, color| Some(Stripe { from, to, color });
        let stripes = match side.style {
            RuntimeBorderStyle::Double if width >= 3 => {
                let third = (width + 1) / 3;
                [stripe(0, third, color), stripe(width - third, width, color)]
            }
            RuntimeBorderStyle::Groove | RuntimeBorderStyle::Ridge if width >= 2 => {
                let is_groove = side.style == RuntimeBorderStyle::Groove;
                // 너비가 홀수이면 위와 왼쪽은 바깥쪽이, 아래와 오른쪽은 안쪽이 넓다.
                let half = if leads { (width + 1) / 2 } else { width / 2 };
                [
                    stripe(0, half, shaded(color, is_groove == leads)),
                    stripe(half, width, shaded(color, is_groove != leads)),
                ]
            }
            RuntimeBorderStyle::Inset => [stripe(0, width, shaded(color, leads)), None],
            RuntimeBorderStyle::Outset => [stripe(0, width, shaded(color, !leads)), None],
            _ => [stripe(0, width, color), None],
        };
        Self { width, stripes }
    }

    fn stripes(&self) -> impl Iterator<Item = Stripe> + '_ {
        self.stripes.iter().flatten().copied()
    }

    /// 한 색으로 채운 변의 색입니다. 투명한 변은 `Some(None)`입니다.
    fn fill(&self) -> Option<Option<RuntimeSrgbColor>> {
        match self.stripes {
            [None, None] => Some(None),
            [Some(stripe), None] => Some(Some(stripe.color)),
            _ => None,
        }
    }

    fn color_at(&self, depth: i32) -> Option<RuntimeSrgbColor> {
        self.stripes()
            .find(|stripe| (stripe.from..stripe.to).contains(&depth))
            .map(|stripe| stripe.color)
    }
}

/// Chrome이 맞닿은 두 변을 나눌 때 픽셀마다 찍는 점입니다. GPU가 정한 표준 위치입니다.
pub(super) const SAMPLES: [[f64; 2]; 4] = [
    [0.375, 0.125],
    [0.875, 0.375],
    [0.125, 0.625],
    [0.625, 0.875],
];

/// 가로 변과 세로 변이 만나는 모서리입니다. 좌표는 바깥 모서리에서 안쪽으로 잽니다.
struct Corner<'a> {
    horizontal: &'a Side,
    vertical: &'a Side,
    /// 오른쪽과 아래쪽 모서리인지 여부
    flips: [bool; 2],
}

impl Corner<'_> {
    /// 두 변을 나눌 필요가 없어 가로 변을 그대로 이어도 되는지 확인합니다.
    fn is_continuous(&self) -> bool {
        self.vertical.width == 0
            || self.horizontal.width == 0
            || self
                .horizontal
                .fill()
                .is_some_and(|fill| self.vertical.fill() == Some(fill))
    }

    /// 픽셀에 찍은 네 점 가운데 대각선을 기준으로 가로 변 쪽에 있는 비율입니다.
    fn horizontal_share(&self, pixel: [i32; 2]) -> f64 {
        let widths = [self.vertical.width, self.horizontal.width].map(f64::from);
        let is_horizontal = |sample: &&[f64; 2]| {
            let [across, down] = [0, 1].map(|axis| {
                let inside = match self.flips[axis] {
                    true => 1.0 - sample[axis],
                    false => sample[axis],
                };
                (f64::from(pixel[axis]) + inside) / widths[axis]
            });
            // 대각선 위에 놓인 점은 대각선의 오른쪽에 있는 변의 것이다.
            down < across || down == across && !self.flips[0]
        };
        SAMPLES.iter().filter(is_horizontal).count() as f64 / SAMPLES.len() as f64
    }

    fn add_to(&self, rects: &mut Vec<RuntimePixelRect>, place: impl Fn([i32; 4]) -> [i32; 4]) {
        let (width, height) = (self.vertical.width, self.horizontal.width);
        for depth in 0..height {
            let row_color = self.horizontal.color_at(depth);
            // 이 줄에서 대각선이 지나는 픽셀은 `from..to`이다.
            let crossing = |depth: i32| i64::from(depth) * i64::from(width);
            let from = (crossing(depth) / i64::from(height)) as i32;
            let to = ((crossing(depth + 1) + i64::from(height) - 1) / i64::from(height)) as i32;
            for stripe in self.vertical.stripes() {
                let edges = [stripe.from, depth, stripe.to.min(from), depth + 1];
                add(rects, place(edges), stripe.color);
            }
            for column in from..to {
                let share = self.horizontal_share([column, depth]);
                if let Some(color) = mixed(row_color, self.vertical.color_at(column), share) {
                    add(rects, place([column, depth, column + 1, depth + 1]), color);
                }
            }
            if let Some(color) = row_color {
                add(rects, place([to, depth, width, depth + 1]), color);
            }
        }
    }
}

/// 두 색을 넓이의 비율로 섞습니다. 투명한 쪽은 뒤에 있는 색을 그대로 비춥니다.
fn mixed(
    first: Option<RuntimeSrgbColor>,
    second: Option<RuntimeSrgbColor>,
    share: f64,
) -> Option<RuntimeSrgbColor> {
    let weigh = |color: Option<RuntimeSrgbColor>, share: f64| {
        color.map_or(([0.0; 3], 0.0), |color| {
            let alpha = f64::from(color.alpha()) * share;
            let channels = [color.red(), color.green(), color.blue()];
            (channels.map(|channel| f64::from(channel) * alpha), alpha)
        })
    };
    let ((first, first_alpha), (second, second_alpha)) =
        (weigh(first, share), weigh(second, 1.0 - share));
    let alpha = first_alpha + second_alpha;
    if alpha <= 0.0 {
        return None;
    }
    let channel = |index: usize| ((first[index] + second[index]) / alpha).clamp(0.0, 1.0) as f32;
    RuntimeSrgbColor::new(channel(0), channel(1), channel(2), alpha.min(1.0) as f32).ok()
}

/// 입체로 보이는 테두리의 어두운 쪽이나 밝은 쪽 색입니다. Chrome이 쓰는 식을 따릅니다.
fn shaded(color: RuntimeSrgbColor, is_dark: bool) -> RuntimeSrgbColor {
    const STEP: f32 = 0.33;
    let brightest = |color: RuntimeSrgbColor| color.red().max(color.green()).max(color.blue());
    let scaled = |color: RuntimeSrgbColor, factor: f32| {
        // Chrome은 결과를 8비트로 버림한다.
        let channel = |value: f32| ((value * factor * 255.999_98).floor() / 255.0).clamp(0.0, 1.0);
        RuntimeSrgbColor::new(
            channel(color.red()),
            channel(color.green()),
            channel(color.blue()),
            color.alpha(),
        )
        .unwrap_or(color)
    };
    let lighter = |color: RuntimeSrgbColor| {
        let value = brightest(color);
        if value == 0.0 {
            // 검은색에는 곱할 수 없으므로 같은 밝기의 회색을 쓴다.
            let gray = 84.0 / 255.0;
            RuntimeSrgbColor::new(gray, gray, gray, color.alpha()).unwrap_or(color)
        } else {
            scaled(color, (value + STEP).min(1.0) / value)
        }
    };
    // 거의 검은색은 더 어둡게 할 수 없으므로 두 쪽을 모두 밝게 하고, 거의 흰색은 밝은 쪽을 그대로
    // 둔다. 기준은 #202020과 #ebebeb의 휘도다.
    const DARKEST_LUMINANCE: f64 = 0.014_443_844;
    const BRIGHTEST_LUMINANCE: f64 = 0.830_77;
    let luminance = luminance(color);
    if luminance <= DARKEST_LUMINANCE {
        let first = lighter(color);
        return if is_dark { first } else { lighter(first) };
    }
    if !is_dark {
        return if luminance > BRIGHTEST_LUMINANCE {
            color
        } else {
            lighter(color)
        };
    }
    let value = brightest(color);
    scaled(color, ((value - STEP) / value).max(0.0))
}

/// sRGB 색의 상대 휘도입니다.
fn luminance(color: RuntimeSrgbColor) -> f64 {
    let linear = |channel: f32| {
        let channel = f64::from(channel);
        if channel <= 0.040_45 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(color.red()) + 0.7152 * linear(color.green()) + 0.0722 * linear(color.blue())
}

#[cfg(test)]
#[path = "border_tests.rs"]
pub(super) mod tests;
