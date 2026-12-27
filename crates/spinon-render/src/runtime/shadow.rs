use super::rounded::Rounded;
use super::turned::grain;
use super::{
    RuntimeMaskedRect, RuntimePixelMap, RuntimeRenderBox, RuntimeRenderError,
    RuntimeRenderSnapshot, RuntimeRoundedMask, RuntimeScreenMask, RuntimeSrgbColor,
};

/// 표준 편차의 이 배수보다 먼 곳에는 그림자가 닿지 않는다고 봅니다.
const REACH: f64 = 3.0;

/// 상자의 그림자 하나입니다. 길이의 단위는 CSS px입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RuntimeBoxShadow {
    offset: [f32; 2],
    blur: f32,
    spread: f32,
    color: RuntimeSrgbColor,
    is_inset: bool,
}

impl RuntimeBoxShadow {
    /// `blur`는 CSS에 쓰는 흐림 반지름입니다. 가우시안의 표준 편차는 그 절반입니다.
    pub fn new(
        offset: [f32; 2],
        blur: f32,
        spread: f32,
        color: RuntimeSrgbColor,
    ) -> Result<Self, RuntimeRenderError> {
        let lengths = [offset[0], offset[1], blur, spread];
        if !lengths.iter().all(|length| length.is_finite()) || blur < 0.0 {
            return Err(RuntimeRenderError::InvalidBoxShadow);
        }
        Ok(Self {
            offset,
            blur,
            spread,
            color,
            is_inset: false,
        })
    }

    /// 상자 안쪽에 생기는 그림자인지 정합니다.
    pub const fn with_inset(mut self, is_inset: bool) -> Self {
        self.is_inset = is_inset;
        self
    }

    /// 상자와 똑같이 겹친 그림자는 Chrome처럼 그리지 않습니다.
    fn is_visible(self) -> bool {
        let lengths = [self.offset[0], self.offset[1], self.blur, self.spread];
        self.color.alpha() > 0.0 && lengths.iter().any(|length| *length != 0.0)
    }
}

/// 화면에 칠할 그림자입니다. 단위는 기기의 픽셀입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct RuntimeShadowPaint {
    pub color: RuntimeSrgbColor,
    /// 그림자가 보일 수 있는 자리입니다. 흐린 그림자는 덮인 넓이에 `blur`의 진하기를 곱합니다.
    pub rects: Vec<RuntimeMaskedRect>,
    pub blur: Option<RuntimeShadowBlur>,
}

/// 가우시안으로 흐린 둥근 사각형입니다. 돌리거나 기울였으면 변환하기 전의 자리에서 잽니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RuntimeShadowBlur {
    /// 왼쪽, 위, 오른쪽, 아래 끝
    pub edges: [f64; 4],
    /// 왼쪽 위부터 시계 방향으로 놓은 가로와 세로 반지름
    pub radii: [[f64; 2]; 4],
    /// 가로와 세로로 잰 표준 편차
    pub deviation: [f64; 2],
    /// 사각형의 바깥이 진한 그림자
    pub is_inset: bool,
    /// 돌리거나 기울였으면, 화면의 자리를 변환하기 전의 자리로 되돌리는 변환
    pub back: Option<RuntimePixelMap>,
}

impl RuntimeShadowBlur {
    /// 한 점에서 그림자가 보이는 비율입니다. `shadow.wgsl`과 같은 식으로 구합니다.
    ///
    /// 흐린 직사각형에서 네 모서리의 곡선 바깥에 있는 만큼을 뺍니다. 곡선을 따라 적분하면 표준
    /// 편차보다 훨씬 큰 모서리도 몇 개의 점으로 충분합니다.
    pub fn coverage_at(&self, at: [f64; 2]) -> f64 {
        let at = self.back.map_or(at, |back| back.point(at));
        let unit = |[x, y]: [f64; 2]| [x / self.deviation[0], y / self.deviation[1]];
        let [left, top, right, bottom] = self.edges;
        let ([left, top], [right, bottom]) = (unit([left, top]), unit([right, bottom]));
        let [x, y] = unit(at);
        let radii = self.radii.map(unit);
        let [top_left, top_right, bottom_right, bottom_left] = radii;
        let straight = |from: [f64; 2], to: [f64; 2]| {
            share_below(bottom - to[1] - y) - share_below(top + from[1] - y)
        };
        let outside_left = outside_corner([x - left, y - top], top_left)
            + outside_corner([x - left, bottom - y], bottom_left)
            + share_below(left - x) * straight(top_left, bottom_left);
        let outside_right = outside_corner([right - x, y - top], top_right)
            + outside_corner([right - x, bottom - y], bottom_right)
            + share_below(x - right) * straight(top_right, bottom_right);
        let rows = share_below(bottom - y) - share_below(top - y);
        let inside = (rows - outside_left - outside_right).clamp(0.0, 1.0);
        if self.is_inset { 1.0 - inside } else { inside }
    }
}

/// 표준 정규 분포에서 `value`보다 작은 쪽의 비율입니다.
fn share_below(value: f64) -> f64 {
    let x = value.abs() * std::f64::consts::FRAC_1_SQRT_2;
    let t = 1.0 / (1.0 + 0.327_591_1 * x);
    let series = [
        1.061_405_429,
        -1.453_152_027,
        1.421_413_741,
        -0.284_496_736,
        0.254_829_592,
    ];
    let tail = series.iter().fold(0.0, |sum, term| sum * t + term) * t * (-x * x).exp() / 2.0;
    if value < 0.0 { tail } else { 1.0 - tail }
}

/// 모서리가 있는 줄에서 곡선보다 바깥에 있는 만큼입니다. `point`는 모서리에서 안쪽으로 잰 자리이고 단위는
/// 표준 편차입니다.
fn outside_corner([x, y]: [f64; 2], [across, down]: [f64; 2]) -> f64 {
    const NODES: [(f64, f64); 4] = [
        (0.183_434_642_495_649_8, 0.362_683_783_378_362),
        (0.525_532_409_916_329, 0.313_706_645_877_887_3),
        (0.796_666_477_413_626_7, 0.222_381_034_453_374_5),
        (0.960_289_856_497_536_3, 0.101_228_536_290_376_3),
    ];
    if across <= 0.0 || down <= 0.0 {
        return 0.0;
    }
    let ratio = |depth: f64, radius: f64| (1.0 - depth / radius).clamp(0.0, 1.0);
    // 곡선이 점보다 충분히 안쪽에 있는 줄은 적분하지 않는다.
    let covered = ratio(x + REACH, across).asin();
    let start = covered.max(ratio(y - REACH, down).acos());
    let end = ratio(x - REACH, across)
        .asin()
        .min(ratio(y + REACH, down).acos());
    let mut sum = share_below(down * (1.0 - covered.cos()) - y) - share_below(-y);
    if start < end {
        let (middle, half) = ((start + end) / 2.0, (end - start) / 2.0);
        let nodes = NODES
            .iter()
            .flat_map(|(at, weight)| [(-at, weight), (*at, weight)]);
        for (at, weight) in nodes {
            let (sin, cos) = (middle + half * at).sin_cos();
            let offset = down * (1.0 - cos) - y;
            let density = (-offset * offset / 2.0).exp() / std::f64::consts::TAU.sqrt();
            sum += weight * half * down * sin * density * share_below(across * (1.0 - sin) - x);
        }
    }
    sum
}

impl RuntimeRenderSnapshot {
    /// 상자의 바깥이나 안쪽 그림자를 아래에 있는 것부터 구합니다.
    ///
    /// `outer`는 픽셀에 맞춘 테두리 상자이고 `bounds`는 조상과 화면이 자른 범위입니다. `scale`은 CSS
    /// 1px이 차지하는 가로와 세로 픽셀 수입니다.
    pub fn shadow_paints(
        &self,
        item: &RuntimeRenderBox,
        outer: [i32; 4],
        bounds: [i32; 4],
        scale: [f64; 2],
        is_inset: bool,
    ) -> Vec<RuntimeShadowPaint> {
        let shadows = self.box_shadows(item).iter().rev();
        let mut shadows = shadows
            .filter(|shadow| shadow.is_inset == is_inset && shadow.is_visible())
            .peekable();
        if shadows.peek().is_none() {
            return Vec::new();
        }
        let [left, top, right, bottom] = outer;
        let widths = item
            .border()
            .pixel_widths([right - left, bottom - top], scale);
        let place = self.box_place(item.node_id());
        let map = place.map();
        let screen = map.map(|_| place.screen_mask(item.clip_css_px(), item.rounded_clip(), scale));
        let mask = match &screen {
            Some(screen) => screen.clone().moved([0; 2]),
            None => place.rounded_mask(item.rounded_clip(), scale),
        };
        let is_opaque = item
            .paint()
            .color()
            .is_some_and(|color| color.alpha() == 1.0);
        if let (Some(map), Some(screen)) = (map.filter(|map| !map.is_upright()), &screen) {
            let source = TurnedSource {
                border_box: Rounded::of(outer, item.corner_radii().scaled(scale)),
                widths: widths.map(f64::from),
                is_opaque,
                map,
                screen: screen.clone().inside(bounds),
                scale,
            };
            let paints = shadows.map(|shadow| source.paint(*shadow));
            return paints.filter(|paint| !paint.rects.is_empty()).collect();
        }
        let map = map.unwrap_or(RuntimePixelMap::moved([0.0; 2]));
        let border_box = map.rounded(outer, item.corner_radii().scaled(scale));
        let widths = widths.map(|width| f64::from(width) * map.scale());
        let scale = scale.map(|scale| scale * map.scale());
        let source = Source {
            border_box,
            padding_box: border_box.inset(widths),
            // 불투명한 배경의 곡선은 그림자 위에 섞는다. 그림자를 한 픽셀 안쪽까지 그려 둔다.
            hole: match is_opaque {
                true => border_box.inset([1.0; 4]),
                false => border_box,
            }
            .snapped(),
            mask,
            screen,
            bounds,
            scale,
        };
        shadows
            .map(|shadow| match is_inset {
                true => source.inside(*shadow),
                false => source.outside(*shadow),
            })
            .filter(|paint| !paint.rects.is_empty())
            .collect()
    }
}

/// 그림자를 만드는 상자입니다.
struct Source {
    border_box: Rounded,
    padding_box: Rounded,
    /// 바깥 그림자가 보이지 않는 자리
    hole: Rounded,
    mask: RuntimeRoundedMask,
    /// 변환한 상자에서 그림자가 보이는 영역
    screen: Option<RuntimeScreenMask>,
    bounds: [i32; 4],
    scale: [f64; 2],
}

impl Source {
    fn outside(&self, shadow: RuntimeBoxShadow) -> RuntimeShadowPaint {
        let shape = self.border_box.spread(self.pixels([shadow.spread; 2]));
        let shape = shape.moved(self.pixels(shadow.offset));
        let deviation = self.deviation(shadow);
        // 넓이가 없는 상자에는 뺄 자리가 없다.
        let hole = match self.hole.is_empty() {
            true => Some([0.0; 4]),
            false => self.hole.flat_edges(),
        };
        if let Some(screen) = &self.screen
            && deviation == 0.0
            && let (Some(outer), Some(hole)) = (shape.flat_edges(), hole)
        {
            return paint(shadow, screen.ring(outer, hole), shape, deviation);
        }
        let mut mask = self.mask.clone();
        mask.cut_out(self.hole);
        let mut bounds = self.bounds;
        if shape.is_empty() {
            bounds = [0; 4];
        } else if deviation == 0.0 {
            mask.keep(shape);
        } else {
            let reach = REACH * deviation;
            let [from, to] = [
                shape.from.map(|edge| (edge - reach).floor() as i32),
                shape.to.map(|edge| (edge + reach).ceil() as i32),
            ];
            bounds = [
                bounds[0].max(from[0]),
                bounds[1].max(from[1]),
                bounds[2].min(to[0]),
                bounds[3].min(to[1]),
            ];
        }
        paint(shadow, mask.split(bounds), shape, deviation)
    }

    fn inside(&self, shadow: RuntimeBoxShadow) -> RuntimeShadowPaint {
        let shape = self.padding_box.spread(self.pixels([-shadow.spread; 2]));
        let mut deviation = self.deviation(shadow);
        let mut mask = self.mask.clone();
        mask.keep(self.padding_box.snapped());
        let is_filled = shape.is_empty();
        let shape = shape.moved(self.pixels(shadow.offset));
        if is_filled {
            deviation = 0.0;
        } else if deviation == 0.0 {
            mask.cut_out(shape);
        }
        paint(shadow, mask.split(self.bounds), shape, deviation)
    }

    fn pixels(&self, lengths: [f32; 2]) -> [f64; 2] {
        [0, 1].map(|axis| f64::from(lengths[axis]) * self.scale[axis])
    }

    fn deviation(&self, shadow: RuntimeBoxShadow) -> f64 {
        f64::from(shadow.blur) * self.scale[0] / 2.0
    }
}

/// 돌리거나 기울인 상자입니다. 모양은 변환하기 전의 픽셀로 잽니다.
struct TurnedSource {
    border_box: Rounded,
    /// 위, 오른쪽, 아래, 왼쪽 테두리의 두께
    widths: [f64; 4],
    /// 불투명한 배경색이 있는지 여부
    is_opaque: bool,
    map: RuntimePixelMap,
    screen: RuntimeScreenMask,
    scale: [f64; 2],
}

impl TurnedSource {
    fn paint(&self, shadow: RuntimeBoxShadow) -> RuntimeShadowPaint {
        let pixels =
            |lengths: [f32; 2]| [0, 1].map(|axis| f64::from(lengths[axis]) * self.scale[axis]);
        let is_inset = shadow.is_inset;
        let padding_box = self.border_box.inset(self.widths);
        let source = if is_inset {
            padding_box
        } else {
            self.border_box
        };
        let spread = if is_inset {
            -shadow.spread
        } else {
            shadow.spread
        };
        let shape = source.spread(pixels([spread; 2]));
        let is_empty = shape.is_empty();
        let shape = shape.moved(pixels(shadow.offset));
        // Chrome은 화면의 모든 방향으로 똑같이 흐린다.
        let sigma = f64::from(shadow.blur) * self.scale[0] * self.map.scale() / 2.0;
        let deviation = self
            .map
            .back()
            .map(|back| [0, 1].map(|axis| sigma * grain(back, axis)));
        let mut painted = RuntimeShadowPaint {
            color: shadow.color,
            rects: Vec::new(),
            blur: None,
        };
        let Some(deviation) = deviation.filter(|_| is_inset || !is_empty) else {
            return painted;
        };
        let is_blurred = sigma > 0.0 && !is_empty;
        painted.blur = is_blurred.then_some(RuntimeShadowBlur {
            edges: [shape.from[0], shape.from[1], shape.to[0], shape.to[1]],
            radii: shape.radii,
            deviation,
            is_inset,
            back: self.map.back(),
        });
        let (area, hole) = if is_inset {
            (padding_box, (!is_blurred && !is_empty).then_some(shape))
        } else {
            let area = match is_blurred {
                true => {
                    let [across, down] = deviation.map(|deviation| -REACH * deviation);
                    let ([left, top], [right, bottom]) = (shape.from, shape.to);
                    let whole = Rounded::new([left, top], [right, bottom], Default::default());
                    whole.inset([down, across, down, across])
                }
                false => shape,
            };
            // 불투명한 배경의 곡선은 그림자 위에 섞는다. 그림자를 한 픽셀 안쪽까지 그려 둔다.
            let under = if self.is_opaque {
                1.0 / self.map.scale()
            } else {
                0.0
            };
            (area, Some(self.border_box.inset([under; 4])))
        };
        painted.rects = self.screen.turned_pieces_outside(self.map, area, hole);
        painted
    }
}

fn paint(
    shadow: RuntimeBoxShadow,
    rects: Vec<RuntimeMaskedRect>,
    shape: Rounded,
    deviation: f64,
) -> RuntimeShadowPaint {
    let ([left, top], [right, bottom]) = (shape.from, shape.to);
    RuntimeShadowPaint {
        color: shadow.color,
        rects,
        blur: (deviation > 0.0).then_some(RuntimeShadowBlur {
            edges: [left, top, right, bottom],
            radii: shape.radii,
            deviation: [deviation; 2],
            is_inset: shadow.is_inset,
            back: None,
        }),
    }
}

#[cfg(test)]
#[path = "shadow_tests.rs"]
mod tests;
