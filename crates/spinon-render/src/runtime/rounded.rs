use std::sync::Arc;

use super::border::{SAMPLES, Side, Stripe};
use super::dashes::{Dashes, Track};
use super::{
    CssRect, RuntimeBorder, RuntimeBorderStyle, RuntimePixelMap, RuntimePixelRect,
    RuntimeRenderError, RuntimeSrgbColor, snap_edges, turned::Turned,
};

/// 한 줄을 나누는 가로선의 수. 곡선이 덮는 넓이를 이 선들의 평균으로 구합니다.
const LINES: usize = 16;

/// 모서리마다 정한 가로와 세로 반지름(CSS px)입니다. 왼쪽 위부터 시계 방향으로 놓습니다.
///
/// 이웃한 두 반지름의 합이 변보다 길 수 있습니다. 그릴 때 네 모서리를 같은 비율로 줄입니다.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuntimeCornerRadii([[f32; 2]; 4]);

impl RuntimeCornerRadii {
    pub const NONE: Self = Self([[0.0; 2]; 4]);

    pub fn new(radii: [[f32; 2]; 4]) -> Result<Self, RuntimeRenderError> {
        let is_valid = |radius: &f32| radius.is_finite() && *radius >= 0.0;
        if !radii.iter().flatten().all(is_valid) {
            return Err(RuntimeRenderError::InvalidCornerRadius);
        }
        Ok(Self(radii))
    }

    /// 한 축의 반지름이 0인 모서리는 둥글지 않습니다.
    pub fn is_zero(self) -> bool {
        self.0.iter().all(|[x, y]| *x == 0.0 || *y == 0.0)
    }

    /// 줄이 바뀌어 끊긴 쪽의 모서리를 둥글지 않게 합니다.
    pub fn with_edges(mut self, has_left_edge: bool, has_right_edge: bool) -> Self {
        for (corner, exists) in [
            (0, has_left_edge),
            (1, has_right_edge),
            (2, has_right_edge),
            (3, has_left_edge),
        ] {
            if !exists {
                self.0[corner] = [0.0; 2];
            }
        }
        self
    }

    /// 기기의 픽셀로 잰 영역이 둥근 상자와 겹치는지 확인합니다. `area`는 왼쪽 위와 오른쪽 아래의 자리입니다.
    /// Chrome처럼 상자를 픽셀에 맞춘 뒤 판정합니다.
    pub(super) fn intersects(self, rect: CssRect, area: [[f64; 2]; 2], scale: f64) -> bool {
        let edges = snap_edges(rect.edges_px([scale; 2]));
        let [left, top, right, bottom] = edges.map(f64::from);
        Rounded::new([left, top], [right, bottom], self.scaled([scale; 2])).touches(area)
    }

    pub(super) fn scaled(self, scale: [f64; 2]) -> [[f64; 2]; 4] {
        self.0
            .map(|[x, y]| [f64::from(x) * scale[0], f64::from(y) * scale[1]])
    }
}

/// 원점에서 잰 둥근 사각형입니다. `radii`는 왼쪽 위부터 시계 방향입니다.
#[derive(Clone, Copy, Debug)]
pub(super) struct Rounded {
    pub(super) from: [f64; 2],
    pub(super) to: [f64; 2],
    pub(super) radii: [[f64; 2]; 4],
}

impl Rounded {
    /// 이웃한 두 반지름의 합이 변보다 길면 네 모서리를 같은 비율로 줄입니다.
    pub(super) fn new(from: [f64; 2], to: [f64; 2], mut radii: [[f64; 2]; 4]) -> Self {
        let [top_left, top_right, bottom_right, bottom_left] = radii;
        let size = [0, 1].map(|axis| (to[axis] - from[axis]).max(0.0));
        let ratio = [
            (size[0], top_left[0] + top_right[0]),
            (size[1], top_right[1] + bottom_right[1]),
            (size[0], bottom_right[0] + bottom_left[0]),
            (size[1], bottom_left[1] + top_left[1]),
        ]
        .into_iter()
        .filter(|(length, sum)| sum > length)
        .map(|(length, sum)| length / sum)
        .fold(1.0, f64::min);
        // 한 축이 0인 모서리도 비율에는 들어가고, 곡선은 그리지 않는다.
        for radius in &mut radii {
            *radius = match radius.contains(&0.0) {
                true => [0.0; 2],
                false => radius.map(|length| length * ratio),
            };
        }
        Self { from, to, radii }
    }

    /// 픽셀에 맞춘 상자입니다.
    pub(super) fn of(edges: [i32; 4], radii: [[f64; 2]; 4]) -> Self {
        let [left, top, right, bottom] = edges.map(f64::from);
        Self::new([left, top], [right, bottom], radii)
    }

    /// 위, 오른쪽, 아래, 왼쪽에서 `insets`만큼 줄인 안쪽 상자입니다. 반지름도 그만큼 줄어듭니다. 줄어든
    /// 상자보다 반지름이 길면 곡선의 일부만 상자 안에 놓입니다.
    pub(super) fn inset(self, [top, right, bottom, left]: [f64; 4]) -> Self {
        let corners = [[left, top], [right, top], [right, bottom], [left, bottom]];
        let mut radii = self.radii;
        for (radius, inset) in radii.iter_mut().zip(corners) {
            *radius = [0, 1].map(|axis| (radius[axis] - inset[axis]).max(0.0));
            if radius.contains(&0.0) {
                *radius = [0.0; 2];
            }
        }
        Self {
            from: [self.from[0] + left, self.from[1] + top],
            to: [self.to[0] - right, self.to[1] - bottom],
            radii,
        }
    }

    /// 모서리가 각지고 넓이가 있으면 왼쪽, 위, 오른쪽, 아래 끝입니다.
    pub(super) fn flat_edges(self) -> Option<[f64; 4]> {
        let is_flat = self.radii.iter().all(|radius| radius.contains(&0.0));
        (is_flat && !self.is_empty()).then_some([
            self.from[0],
            self.from[1],
            self.to[0],
            self.to[1],
        ])
    }

    /// 각진 상자이면 가장 가까운 픽셀에 맞춘 상자입니다. Chrome은 각진 영역으로 그림자를 자를 때 픽셀의 일부만 남기지
    /// 않습니다.
    pub(super) fn snapped(self) -> Self {
        if self.flat_edges().is_none() {
            return self;
        }
        let near = |point: [f64; 2]| point.map(|edge| (edge + 0.5).floor());
        Self {
            from: near(self.from),
            to: near(self.to),
            ..self
        }
    }

    pub(super) fn is_empty(self) -> bool {
        self.from[0] >= self.to[0] || self.from[1] >= self.to[1]
    }

    pub(super) fn moved(self, offset: [f64; 2]) -> Self {
        let shift = |point: [f64; 2]| [point[0] + offset[0], point[1] + offset[1]];
        Self {
            from: shift(self.from),
            to: shift(self.to),
            ..self
        }
    }

    /// 가로와 세로로 `spread`만큼 넓힌 상자입니다. 음수이면 좁힙니다.
    ///
    /// 반지름보다 많이 넓히면 각진 모서리에 가까울수록 덜 둥글어집니다. 반지름이 0에서 조금 커질 때
    /// 그림자의 모양이 갑자기 바뀌지 않도록 CSS가 정한 식입니다.
    pub(super) fn spread(self, spread: [f64; 2]) -> Self {
        let [across, down] = spread;
        if across <= 0.0 {
            return self.inset([-down, -across, -down, -across]);
        }
        let size = [0, 1].map(|axis| self.to[axis] - self.from[axis]);
        let radii = self.radii.map(|radius| {
            if radius.contains(&0.0) {
                return radius;
            }
            let covered = 2.0 * (radius[0] / size[0]).min(radius[1] / size[1]);
            [0, 1].map(|axis| {
                let ratio = radius[axis] / spread[axis];
                let lost = if ratio > 1.0 || covered > 1.0 {
                    0.0
                } else {
                    (1.0 - ratio).powi(3) * (1.0 - covered.powi(3))
                };
                radius[axis] + spread[axis] * (1.0 - lost)
            })
        });
        Self {
            from: [self.from[0] - across, self.from[1] - down],
            to: [self.to[0] + across, self.to[1] + down],
            radii,
        }
    }

    /// 높이가 `y`인 가로선이 상자와 만나는 구간입니다.
    pub(super) fn span(self, y: f64) -> Option<[f64; 2]> {
        if y <= self.from[1] || y >= self.to[1] {
            return None;
        }
        // 변에서 곡선까지의 거리. `depth`는 모서리의 위나 아래 끝에서 잰 거리다.
        let indent = |[x, y]: [f64; 2], depth: f64| {
            if depth >= y {
                return 0.0;
            }
            let height = (y - depth) / y;
            x * (1.0 - (1.0 - height * height).max(0.0).sqrt())
        };
        let [top_left, top_right, bottom_right, bottom_left] = self.radii;
        let (above, below) = (y - self.from[1], self.to[1] - y);
        let left = self.from[0] + indent(top_left, above).max(indent(bottom_left, below));
        let right = self.to[0] - indent(top_right, above).max(indent(bottom_right, below));
        (left < right).then_some([left, right])
    }

    /// 점이 상자의 모서리와 곡선 사이에 있는지 확인합니다.
    fn is_outside_corner(self, corner: usize, point: [f64; 2]) -> bool {
        let radius = self.radii[corner];
        let is_far = [matches!(corner, 1 | 2), corner >= 2];
        // 곡선의 중심에서 모서리 쪽으로 잰 거리의 비율
        let outward = [0, 1].map(|axis| {
            let depth = match is_far[axis] {
                true => self.to[axis] - point[axis],
                false => point[axis] - self.from[axis],
            };
            1.0 - depth / radius[axis]
        });
        radius[0] > 0.0
            && outward.iter().all(|ratio| *ratio > 0.0)
            && outward[0] * outward[0] + outward[1] * outward[1] > 1.0
    }

    /// 왼쪽 위가 `near`이고 오른쪽 아래가 `far`인 영역이 겹치는지 확인합니다. Blink처럼 맞닿기만 해도 겹친 것으로 봅니다.
    pub(super) fn touches(self, [near, far]: [[f64; 2]; 2]) -> bool {
        let overlaps = |axis: usize| near[axis] <= self.to[axis] && far[axis] >= self.from[axis];
        if self.is_empty() || !overlaps(0) || !overlaps(1) {
            return false;
        }
        let signs = [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]];
        self.radii.iter().zip(signs).all(|(radius, sign)| {
            if radius[0] == 0.0 {
                return true;
            }
            // 모서리에서 상자 안쪽으로 잰 거리로 바꾸면 네 모서리의 계산이 같다.
            let deepest = [0, 1].map(|axis| {
                if sign[axis] > 0.0 {
                    far[axis] - self.from[axis]
                } else {
                    self.to[axis] - near[axis]
                }
            });
            let outside = [0, 1].map(|axis| (1.0 - deepest[axis] / radius[axis]).max(0.0));
            outside[0] * outside[0] + outside[1] * outside[1] <= 1.0 + 1e-6
        })
    }
}

/// 바깥쪽 끝에서 잰 깊이. 변마다 너비가 달라도 같은 비율의 자리를 가리킵니다.
#[derive(Clone, Copy, PartialEq)]
enum Depth {
    Outer,
    /// 두 줄 테두리에서 바깥 줄의 안쪽 끝
    Third,
    /// 두 줄 테두리에서 안쪽 줄의 바깥 끝
    TwoThirds,
    Half,
    Inner,
}

const DEPTHS: [Depth; 5] = [
    Depth::Outer,
    Depth::Third,
    Depth::TwoThirds,
    Depth::Half,
    Depth::Inner,
];

impl Depth {
    fn of(self, width: i32) -> i32 {
        match self {
            Self::Outer => 0,
            Self::Third => (width + 1) / 3,
            Self::TwoThirds => width - (width + 1) / 3,
            Self::Half => width / 2,
            Self::Inner => width,
        }
    }
}

/// 한 변에서 같은 색으로 이어지는 띠입니다.
#[derive(Clone, Copy, PartialEq)]
struct Band {
    from: Depth,
    to: Depth,
    color: RuntimeSrgbColor,
}

/// 둥근 상자의 배경과 테두리를 겹치지 않는 사각형으로 나눕니다.
///
/// `outer`는 픽셀에 맞춘 테두리 상자의 왼쪽, 위, 오른쪽, 아래 끝이고 `scale`은 CSS 1px이 차지하는
/// 가로와 세로 픽셀 수입니다. 곡선이 지나는 픽셀은 덮인 넓이만큼 배경과 테두리의 색을 섞습니다.
pub fn rounded_pixel_rects(
    background: Option<RuntimeSrgbColor>,
    border: RuntimeBorder,
    radii: RuntimeCornerRadii,
    outer: [i32; 4],
    scale: [f64; 2],
) -> Vec<RuntimePixelRect> {
    pixel_rects(background, border, radii, outer, scale, false)
}

fn pixel_rects(
    background: Option<RuntimeSrgbColor>,
    border: RuntimeBorder,
    radii: RuntimeCornerRadii,
    outer: [i32; 4],
    scale: [f64; 2],
    shows_gaps: bool,
) -> Vec<RuntimePixelRect> {
    let [left, top, right, bottom] = outer;
    let (width, height) = (right.saturating_sub(left), bottom.saturating_sub(top));
    if width <= 0 || height <= 0 {
        return Vec::new();
    }
    let mut shape = Shape::new(background, border, radii, [width, height], scale);
    shape.shows_gaps = shows_gaps;
    let mut rects = Vec::new();
    let mut add = |[from, to]: [i32; 2], runs: &[Run]| {
        for run in runs {
            let edges = [left + run.from, top + from, left + run.to, top + to];
            rects.push(RuntimePixelRect {
                edges,
                color: run.color,
            });
        }
    };
    let row = |row: i32| [row, row + 1];
    if shape.has_dashes() {
        // 점선은 줄마다 모양이 다르다. 똑같이 이어지는 줄만 합친다.
        let mut start = 0;
        let mut runs = shape.runs(row(0), LINES);
        for next in 1..height {
            let next_runs = shape.runs(row(next), LINES);
            if next_runs != runs {
                add([start, next], &runs);
                (start, runs) = (next, next_runs);
            }
        }
        add([start, height], &runs);
        return rects;
    }
    let (above, below) = shape.corner_rows();
    let rows = |rows: std::ops::Range<i32>| rows.map(row);
    for row in rows(0..above) {
        add(row, &shape.runs(row, LINES));
    }
    if above < below {
        add([above, below], &shape.runs([above, below], 1));
    }
    for row in rows(below.max(above)..height) {
        add(row, &shape.runs(row, LINES));
    }
    rects
}

/// 둥근 상자의 테두리 아래에 배경을 먼저 그릴 때 픽셀마다 배경이 덮는 비율입니다.
///
/// Chrome은 배경과 테두리를 합친 다음 바깥 곡선에서 한 번만 섞습니다. 배경 위에 테두리만 따로 그려도 결과가
/// 같도록, 테두리에 가려 보이지 않는 만큼 배경을 덜 칠합니다.
pub(super) fn rounded_background_rects(
    border: RuntimeBorder,
    radii: RuntimeCornerRadii,
    outer: [i32; 4],
    scale: [f64; 2],
) -> Vec<RuntimeMaskedRect> {
    let shares = pixel_rects(None, border, radii, outer, scale, true);
    let rects = shares.into_iter().map(|rect| {
        // 색의 빨강에는 상자 안에서 테두리가 덮지 않은 비율이 들어 있다.
        let covered = f64::from(rect.color.alpha());
        let shown = f64::from(rect.color.red()) * covered;
        let rest = 1.0 - covered + shown;
        RuntimeMaskedRect {
            edges: rect.edges,
            coverage: if rest > 0.0 {
                (shown / rest) as f32
            } else {
                0.0
            },
        }
    });
    rects.filter(|rect| rect.coverage > 0.0).collect()
}

/// 테두리의 색에서 아래가 비치는 비율을 빨강에 담습니다.
fn gap(border: Option<RuntimeSrgbColor>) -> Option<RuntimeSrgbColor> {
    let shown = 1.0 - border.map_or(0.0, RuntimeSrgbColor::alpha);
    RuntimeSrgbColor::new(shown, 0.0, 0.0, 1.0).ok()
}

/// 한 줄에서 색이 같은 구간입니다.
#[derive(Clone, Copy, PartialEq)]
struct Run {
    from: i32,
    to: i32,
    color: RuntimeSrgbColor,
}

/// 한 줄의 왼쪽 끝과 오른쪽 끝에 있는 픽셀에서 네 점이 속한 변의 수입니다.
struct SampledCorners {
    /// 왼쪽 모서리가 끝나는 열
    left: i32,
    /// 오른쪽 모서리가 시작하는 열
    right: i32,
    counts: Vec<[u8; 4]>,
}

impl SampledCorners {
    fn at(&self, column: i32) -> Option<[u8; 4]> {
        let index = if column < self.left {
            column
        } else if column >= self.right {
            column - self.right + self.left
        } else {
            return None;
        };
        self.counts.get(usize::try_from(index).ok()?).copied()
    }
}

/// 원점에 놓은 둥근 상자의 모양과 색입니다. 단위는 기기의 픽셀입니다.
struct Shape {
    size: [i32; 2],
    /// 위, 오른쪽, 아래, 왼쪽 변의 너비
    widths: [i32; 4],
    bands: [[Option<Band>; 2]; 4],
    /// `DEPTHS`의 순서로 놓은 안쪽 상자
    levels: [Rounded; 5],
    background: Option<RuntimeSrgbColor>,
    /// 네 변의 색이 같으면 모서리에서 변을 나누지 않는다.
    is_uniform: bool,
    /// 점선인 변이 칠하는 자리. 곡선을 따라 똑같이 이어지는 변은 하나만 둔다.
    dashes: [Option<Dashes>; 4],
    /// 변마다 `dashes`에서 쓰는 번호
    dash_index: [usize; 4],
    /// 안쪽 모서리까지 둥근 변
    is_bent: [bool; 4],
    /// 모서리에서 나누지 않고 겹쳐 그리는 두 변. 앞의 변은 곧은 점선이다.
    overlaps: [[bool; 4]; 4],
    /// 색 대신 테두리가 덮지 않은 비율을 빨강에 담는다.
    shows_gaps: bool,
}

impl Shape {
    fn new(
        background: Option<RuntimeSrgbColor>,
        border: RuntimeBorder,
        radii: RuntimeCornerRadii,
        size: [i32; 2],
        scale: [f64; 2],
    ) -> Self {
        let sides = [border.top(), border.right(), border.bottom(), border.left()];
        let widths = border.pixel_widths(size, scale);
        let leads = [true, false, false, true];
        let bands = [0, 1, 2, 3].map(|index| {
            let side = sides[index];
            let stripes = Side::new(side, widths[index], leads[index]).stripes;
            let band = |from, to, color| Some(Band { from, to, color });
            match stripes.map(|stripe| stripe.map(|Stripe { color, .. }| color)) {
                [None, _] => [None; 2],
                [Some(color), None] => [band(Depth::Outer, Depth::Inner, color), None],
                [Some(first), Some(second)] if side.style() == RuntimeBorderStyle::Double => [
                    band(Depth::Outer, Depth::Third, first),
                    band(Depth::TwoThirds, Depth::Inner, second),
                ],
                [Some(first), Some(second)] => [
                    band(Depth::Outer, Depth::Half, first),
                    band(Depth::Half, Depth::Inner, second),
                ],
            }
        });
        let outer = Rounded::new([0.0; 2], size.map(f64::from), radii.scaled(scale));
        let levels =
            DEPTHS.map(|depth| outer.inset(widths.map(|width| f64::from(depth.of(width)))));
        let mut visible = bands.iter().zip(widths).filter(|(_, width)| *width > 0);
        let plain = |bands: &[Option<Band>; 2]| match bands {
            [Some(band), None] => Some(band.color),
            _ => None,
        };
        let first = visible.next().and_then(|(bands, _)| plain(bands));
        let is_uniform =
            widths == [0; 4] || first.is_some() && visible.all(|(bands, _)| plain(bands) == first);
        // Chrome처럼 안쪽 모서리까지 둥근 변만 곡선을 따라 점선을 긋는다.
        let is_bent = [[0, 1], [1, 2], [2, 3], [3, 0]].map(|corners| {
            corners.iter().any(|&corner| {
                let [across, down] = outer.radii[corner];
                let [left_or_right, top_or_bottom] =
                    [[3, 0], [1, 0], [1, 2], [3, 2]][corner].map(|side| f64::from(widths[side]));
                across > 0.0 && (across > left_or_right || down > top_or_bottom)
            })
        });
        let stroke = |index: usize| {
            let next = widths[(index + 1) % 4].max(widths[(index + 3) % 4]);
            widths[index].max(next)
        };
        let mut track = None;
        let mut dashes = [0, 1, 2, 3].map(|index| {
            let style = sides[index].dash_style()?;
            bands[index][0]?;
            if !is_bent[index] {
                return Some(Dashes::straight(style, index, widths[index], size));
            }
            let track = track.get_or_insert_with(|| {
                Arc::new(Track::new(
                    outer.inset(widths.map(|width| f64::from(width / 2))),
                ))
            });
            Some(Dashes::along(style, widths[index], stroke(index), track))
        });
        let has_dashes = dashes.each_ref().map(Option::is_some);
        let dash_index = [0, 1, 2, 3].map(|index| {
            let is_same = |other: &usize| {
                is_bent[index]
                    && is_bent[*other]
                    && has_dashes[*other]
                    && sides[index].style() == sides[*other].style()
                    && widths[index] == widths[*other]
                    && stroke(index) == stroke(*other)
            };
            (0..index).find(is_same).unwrap_or(index)
        });
        for (index, dashes) in dashes.iter_mut().enumerate() {
            if dash_index[index] != index {
                *dashes = None;
            }
        }
        let overlaps = [0, 1, 2, 3].map(|a| {
            [0, 1, 2, 3].map(|b| {
                let is_same = sides[a].style() == sides[b].style() && bands[a][0] == bands[b][0];
                a != b && has_dashes[a] && !is_bent[a] && is_same
            })
        });
        Self {
            size,
            widths,
            bands,
            levels,
            background,
            is_uniform: is_uniform && dashes.iter().all(Option::is_none),
            dashes,
            dash_index,
            is_bent,
            overlaps,
            shows_gaps: false,
        }
    }

    fn has_dashes(&self) -> bool {
        self.dashes.iter().any(Option::is_some)
    }

    /// 줄마다 따로 계산할 위쪽의 끝과 아래쪽의 시작입니다.
    fn corner_rows(&self) -> (i32, i32) {
        let [top_left, top_right, bottom_right, bottom_left] = self.levels[0].radii;
        let rows = |a: [f64; 2], b: [f64; 2], width: i32| {
            (a[1].max(b[1]).ceil() as i32).max(width).min(self.size[1])
        };
        let above = rows(top_left, top_right, self.widths[0]);
        let below = rows(bottom_left, bottom_right, self.widths[2]);
        (above, self.size[1] - below)
    }

    /// 점이 어느 변에 속하는지 정합니다. 맞닿은 두 변은 바깥 모서리와 안쪽 모서리를 잇는 직선에서
    /// 나눕니다.
    fn side_at(&self, [x, y]: [f64; 2]) -> usize {
        let [width, height] = self.size.map(f64::from);
        let distances = [y, width - x, height - y, x];
        let depths = [0, 1, 2, 3].map(|index| match self.widths[index] {
            0 => f64::INFINITY,
            side => distances[index] / f64::from(side),
        });
        let nearest = |sides: &[usize]| {
            // 대각선 위에 놓인 점은 대각선의 오른쪽에 있는 변의 것이다.
            let less = |a: usize, b: usize| {
                let is_nearer = depths[b] < depths[a] || depths[b] == depths[a] && [a, b] == [0, 1];
                if is_nearer { b } else { a }
            };
            sides.iter().copied().reduce(less).unwrap_or(0)
        };
        let side = nearest(&[0, 1, 2, 3]);
        if depths[side] <= 1.0 {
            return side;
        }
        // 안쪽 모서리가 둥글면 두 변의 띠 바깥에도 테두리가 있다. 곡선 바깥에 놓인 모서리의 두 변만
        // 비교한다.
        let inner = self.levels[Depth::Inner as usize];
        let corners = [[0, 3], [0, 1], [2, 1], [2, 3]];
        for (corner, sides) in corners.iter().enumerate() {
            if inner.is_outside_corner(corner, [x, y]) {
                return nearest(sides);
            }
        }
        side
    }

    /// `row`번째 줄에서 두 변이 만날 수 있는 픽셀마다 Chrome처럼 네 점을 찍어 어느 변의 것인지 셉니다.
    fn sample_corners(&self, row: i32) -> SampledCorners {
        let [_, right, _, left] = self.widths;
        let [top_left, top_right, bottom_right, bottom_left] = self.levels[0].radii;
        let columns =
            |a: [f64; 2], b: [f64; 2], side: i32| (a[0].max(b[0]).ceil() as i32).max(side);
        let width = self.size[0];
        let left = columns(top_left, bottom_left, left).min(width);
        let right = (width - columns(top_right, bottom_right, right)).max(left);
        let pixels = (0..left).chain(right..width);
        SampledCorners {
            left,
            right,
            counts: pixels.map(|column| self.sample([column, row])).collect(),
        }
    }

    /// 픽셀에 찍은 네 점이 속한 변을 셉니다.
    fn sample(&self, pixel: [i32; 2]) -> [u8; 4] {
        let [column, row] = pixel.map(f64::from);
        let mut counts = [0; 4];
        for [x, y] in SAMPLES {
            counts[self.side_at([column + x, row + y])] += 1;
        }
        counts
    }

    /// 픽셀에서 테두리가 칠하는 색입니다. 두 변이 만나는 픽셀은 네 점의 비율로 섞습니다.
    fn sampled_border(
        &self,
        counts: [u8; 4],
        is_inside: impl Fn(Depth) -> bool,
    ) -> Option<RuntimeSrgbColor> {
        let mut sum = [0.0; 4];
        for (count, bands) in counts.into_iter().zip(&self.bands) {
            let mut bands = bands.iter().flatten();
            let Some(band) = bands.find(|band| is_inside(band.from) && !is_inside(band.to)) else {
                continue;
            };
            let color = band.color;
            let alpha = f64::from(color.alpha()) * f64::from(count) / SAMPLES.len() as f64;
            let channels = [color.red(), color.green(), color.blue(), 1.0];
            for (sum, channel) in sum.iter_mut().zip(channels) {
                *sum += f64::from(channel) * alpha;
            }
        }
        let [red, green, blue, alpha] = sum;
        if alpha <= 0.0 {
            return None;
        }
        let [red, green, blue] = [red, green, blue].map(|sum| (sum / alpha).min(1.0) as f32);
        RuntimeSrgbColor::new(red, green, blue, alpha.min(1.0) as f32).ok()
    }

    /// 높이가 `y`인 가로선에서 변이 바뀔 수 있는 자리를 더합니다.
    fn add_side_boundaries(&self, y: f64, at: &mut Vec<f64>) {
        let [width, height] = self.size.map(f64::from);
        let [top, right, bottom, left] = self.widths.map(f64::from);
        at.extend([left, width - right]);
        for (depth, side) in [(y, top), (height - y, bottom)] {
            if side > 0.0 {
                at.extend([depth * left / side, width - depth * right / side]);
            }
        }
        for (radius, is_right) in self.levels[0].radii.iter().zip([false, true, true, false]) {
            at.push(if is_right {
                width - radius[0]
            } else {
                radius[0]
            });
        }
    }

    /// 점선이 지나는 점의 색입니다. `side`는 점이 속한 변입니다.
    fn dash_color_at(
        &self,
        point: [f64; 2],
        side: usize,
        dashes: &[Option<Dashes>; 4],
    ) -> Option<RuntimeSrgbColor> {
        let [width, height] = self.size.map(f64::from);
        let depths = [point[1], width - point[0], height - point[1], point[0]];
        let is_covered = |index: usize| {
            let is_in_band = self.is_bent[index] || depths[index] < f64::from(self.widths[index]);
            let dashes = dashes[self.dash_index[index]].as_ref();
            is_in_band && dashes.is_some_and(|dashes| dashes.covers(point))
        };
        let mut covering = (0..4)
            .filter(|index| *index == side || self.overlaps[*index][side])
            .filter(|index| is_covered(*index));
        covering
            .next()
            .and_then(|index| self.bands[index][0])
            .map(|band| band.color)
    }

    /// `rows`에 있는 줄을 `lines`개의 가로선으로 나눠 픽셀마다 색을 섞습니다.
    fn runs(&self, rows: [i32; 2], lines: usize) -> Vec<Run> {
        let mut cover = Cover::default();
        let mut at = Vec::new();
        let height = f64::from(rows[1] - rows[0]);
        let near = |dashes: &Option<Dashes>| {
            let dashes = dashes.as_ref()?;
            Some(dashes.near_row(f64::from(rows[0])))
        };
        let dashes = self.dashes.each_ref().map(near);
        let (above, below) = self.corner_rows();
        let is_level = above <= rows[0]
            && rows[1] <= below
            && dashes
                .iter()
                .flatten()
                .all(|dashes| dashes.is_level(f64::from(rows[0])));
        let lines = if is_level { 1 } else { lines };
        let corners =
            (!self.is_uniform && !self.has_dashes()).then(|| self.sample_corners(rows[0]));
        for line in 0..lines {
            let y = f64::from(rows[0]) + (line as f64 + 0.5) / lines as f64 * height;
            let spans = self.levels.map(|level| level.span(y));
            let Some([start, end]) = spans[0] else {
                continue;
            };
            at.clear();
            at.extend(spans.iter().flatten().flatten());
            if self.has_dashes() {
                self.add_side_boundaries(y, &mut at);
            } else if let Some(corners) = &corners {
                let (left, right) = (0..=corners.left, corners.right..=self.size[0]);
                at.extend(left.chain(right).map(f64::from));
            }
            for dashes in dashes.iter().flatten() {
                dashes.add_boundaries(y, &mut at);
            }
            at.retain(|x| (start..=end).contains(x));
            at.sort_by(f64::total_cmp);
            for pair in at.windows(2) {
                let [from, to] = [pair[0], pair[1]];
                if from < to {
                    let color =
                        self.color_at([(from + to) / 2.0, y], &spans, &dashes, corners.as_ref());
                    cover.add([from, to], if self.shows_gaps { gap(color) } else { color });
                }
            }
        }
        cover.runs(lines as f64)
    }

    /// 상자 안에 있는 점의 색입니다. 테두리는 배경 위에 섞습니다.
    fn color_at(
        &self,
        point: [f64; 2],
        spans: &[Option<[f64; 2]>; 5],
        dashes: &[Option<Dashes>; 4],
        corners: Option<&SampledCorners>,
    ) -> Option<RuntimeSrgbColor> {
        let is_inside = |depth: Depth| {
            let span = spans[depth as usize];
            span.is_some_and(|[from, to]| from <= point[0] && point[0] <= to)
        };
        if is_inside(Depth::Inner) {
            return self.background;
        }
        if let Some(corners) = corners {
            let column = point[0].floor() as i32;
            let counts = corners.at(column);
            // 모서리에서 떨어진 곳에는 한 변만 있다.
            let counts = counts.unwrap_or_else(|| self.sample([column, point[1].floor() as i32]));
            let border = self.sampled_border(counts, is_inside);
            return blend_over(border, self.background);
        }
        let side = match self.is_uniform {
            true => self.widths.iter().position(|width| *width > 0).unwrap_or(0),
            false => self.side_at(point),
        };
        let border = match dashes.iter().any(Option::is_some) {
            true => self.dash_color_at(point, side, dashes),
            false => None,
        };
        let border = border.or_else(|| {
            let bands = self.bands[side].iter().flatten();
            let mut bands = bands.filter(|band| is_inside(band.from) && !is_inside(band.to));
            let band = bands
                .next()
                .filter(|_| dashes[self.dash_index[side]].is_none());
            band.map(|band| band.color)
        });
        blend_over(border, self.background)
    }
}

fn blend_over(
    color: Option<RuntimeSrgbColor>,
    background: Option<RuntimeSrgbColor>,
) -> Option<RuntimeSrgbColor> {
    match (color, background) {
        (Some(color), Some(background)) => Some(over(color, background)),
        (color, background) => color.or(background),
    }
}

/// 내용을 둥글게 자르는 영역입니다. 상자의 안쪽 곡선까지 내용이 보입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RuntimeRoundedClip {
    frame: CssRect,
    radii: RuntimeCornerRadii,
    insets: [f32; 4],
    parent: Option<u32>,
    scroll_box: Option<u32>,
}

impl RuntimeRoundedClip {
    /// `frame`과 `radii`는 테두리 상자의 자리와 모서리이고, `insets`는 위, 오른쪽, 아래, 왼쪽으로
    /// 들어간 거리(CSS px)입니다. `parent`는 이 영역도 함께 자르는 바깥 영역의 번호입니다.
    pub fn new(
        frame: CssRect,
        radii: RuntimeCornerRadii,
        insets: [f32; 4],
        parent: Option<u32>,
    ) -> Result<Self, RuntimeRenderError> {
        if !insets
            .iter()
            .all(|inset| inset.is_finite() && *inset >= 0.0)
        {
            return Err(RuntimeRenderError::InvalidClip);
        }
        Ok(Self {
            frame,
            radii,
            insets,
            parent,
            scroll_box: None,
        })
    }

    /// 이 영역을 움직이는 가장 안쪽 스크롤 상자의 번호를 정합니다.
    pub const fn with_scroll_box(mut self, scroll_box: Option<u32>) -> Self {
        self.scroll_box = scroll_box;
        self
    }

    /// 영역을 오른쪽과 아래로 옮깁니다.
    pub(super) fn moved_by(self, by: [f32; 2]) -> Self {
        Self {
            frame: super::moved_rect(self.frame, by),
            ..self
        }
    }

    pub const fn scroll_box(self) -> Option<u32> {
        self.scroll_box
    }

    /// 픽셀에 맞춘 테두리 상자에서 안쪽으로 들어간 모양입니다.
    pub(super) fn shape(self, scale: [f64; 2]) -> Rounded {
        let outer = Rounded::of(
            snap_edges(self.frame.edges_px(scale)),
            self.radii.scaled(scale),
        );
        let pixels = |index: usize| {
            const SLACK: f64 = 1.0 / 1024.0;
            let value = f64::from(self.insets[index]) * scale[(index + 1) % 2];
            // CSS 좌표를 오가며 생긴 오차로 픽셀 경계에서 벗어나지 않게 한다.
            let whole = value.round();
            if (value - whole).abs() < SLACK {
                whole
            } else {
                value
            }
        };
        outer.inset([0, 1, 2, 3].map(pixels))
    }

    pub const fn parent(self) -> Option<u32> {
        self.parent
    }
}

/// 여러 둥근 영역이 겹친 부분입니다. 단위는 기기의 픽셀입니다.
#[derive(Clone, Debug, Default)]
pub struct RuntimeRoundedMask {
    shapes: Vec<Rounded>,
    /// 돌리거나 기울인 영역. 변환이 같은 것끼리 모은다.
    turned: Vec<Turned>,
    /// 영역에서 빼는 상자
    hole: Option<Rounded>,
}

/// 둥근 영역에 걸친 사각형의 조각입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RuntimeMaskedRect {
    /// 왼쪽, 위, 오른쪽, 아래 끝
    pub edges: [i32; 4],
    /// 영역이 덮은 넓이의 비율
    pub coverage: f32,
}

impl RuntimeRoundedMask {
    pub fn is_empty(&self) -> bool {
        self.shapes.is_empty() && self.turned.is_empty() && self.hole.is_none()
    }

    /// 상자 안쪽만 남깁니다.
    pub(super) fn keep(&mut self, shape: Rounded) {
        self.shapes.push(shape);
    }

    /// 상자를 `map`으로 돌리거나 기울인 안쪽만 남깁니다.
    pub(super) fn keep_turned(&mut self, shape: Rounded, map: RuntimePixelMap) {
        let own = self.turned.iter().position(|turned| turned.has_map(map));
        let own = own.map(|index| self.turned.swap_remove(index));
        let own = own.unwrap_or_else(|| Turned::new(map));
        self.turned.push(own.keep(shape));
    }

    /// 변환이 `map`인 영역과 나머지 영역으로 나눕니다.
    pub(super) fn without_turned(mut self, map: RuntimePixelMap) -> (Option<Turned>, Self) {
        let own = self.turned.iter().position(|turned| turned.has_map(map));
        (own.map(|index| self.turned.swap_remove(index)), self)
    }

    pub(super) fn moved(mut self, by: [f64; 2]) -> Self {
        for shape in self.shapes.iter_mut().chain(&mut self.hole) {
            *shape = shape.moved(by);
        }
        let turned = self.turned.into_iter().map(|turned| turned.moved(by));
        Self {
            turned: turned.collect(),
            ..self
        }
    }

    /// 상자 안쪽을 뺍니다. 상자 하나만 뺄 수 있습니다.
    pub(super) fn cut_out(&mut self, hole: Rounded) {
        self.hole = Some(hole);
    }

    /// 자르는 영역을 `shift`만큼 옮겨 더합니다. `scale`은 CSS 1px이 차지하는 가로와 세로 픽셀 수입니다.
    ///
    /// Chrome처럼 테두리 상자를 픽셀에 맞춘 뒤 안쪽으로 들어갑니다. 안쪽 여백이 정수 개의 픽셀이
    /// 아니면 영역의 끝이 픽셀 사이에 놓입니다.
    pub fn push(&mut self, clip: RuntimeRoundedClip, scale: [f64; 2], shift: [i32; 2]) {
        self.keep(clip.shape(scale).moved(shift.map(f64::from)));
    }

    /// 테두리 상자에서 `insets`만큼 들어간 둥근 상자로 한 번 더 자릅니다. `insets`의 단위는 기기의
    /// 픽셀이고 위, 오른쪽, 아래, 왼쪽의 차례로 놓습니다.
    pub(super) fn with_inset(
        &self,
        frame: CssRect,
        radii: RuntimeCornerRadii,
        insets: [f64; 4],
        scale: [f64; 2],
    ) -> Self {
        let [left, top, right, bottom] = snap_edges(frame.edges_px(scale)).map(f64::from);
        let outer = Rounded::new([left, top], [right, bottom], radii.scaled(scale));
        let mut mask = self.clone();
        mask.keep(outer.inset(insets));
        mask
    }

    /// 덮인 비율이 있는 사각형에서 `area`와 이 영역 안에 있는 조각만 남깁니다.
    pub(super) fn split_covered(
        &self,
        rect: RuntimeMaskedRect,
        area: [i32; 4],
    ) -> Vec<RuntimeMaskedRect> {
        let [left, top, right, bottom] = rect.edges;
        let edges = [
            left.max(area[0]),
            top.max(area[1]),
            right.min(area[2]),
            bottom.min(area[3]),
        ];
        if edges[0] >= edges[2] || edges[1] >= edges[3] {
            return Vec::new();
        }
        if self.is_empty() {
            return vec![RuntimeMaskedRect { edges, ..rect }];
        }
        let pieces = self.split(edges).into_iter();
        let pieces = pieces.map(|piece| RuntimeMaskedRect {
            coverage: piece.coverage * rect.coverage,
            ..piece
        });
        pieces.collect()
    }

    /// 자리 `at`에서 시작하는 1픽셀 영역이 모든 영역과 겹치는지 확인합니다.
    pub(super) fn touches(&self, at: [f64; 2]) -> bool {
        let area = [at, at.map(|edge| edge + 1.0)];
        self.shapes.iter().all(|shape| shape.touches(area))
            && self.turned.iter().all(|turned| turned.touches(area))
    }

    /// 픽셀에 맞춘 사각형을 영역 안에 있는 조각으로 나눕니다. 곡선에서 떨어진 부분은 나누지 않습니다.
    pub fn split(&self, edges: [i32; 4]) -> Vec<RuntimeMaskedRect> {
        let mut pieces = match self.shapes.is_empty() && self.hole.is_none() {
            true => vec![RuntimeMaskedRect {
                edges,
                coverage: 1.0,
            }],
            false => self.split_upright(edges),
        };
        for turned in &self.turned {
            let parts = pieces.into_iter().flat_map(|piece| turned.split(piece));
            pieces = parts.collect();
        }
        pieces
    }

    fn split_upright(&self, [left, top, right, bottom]: [i32; 4]) -> Vec<RuntimeMaskedRect> {
        let mut rects = Vec::new();
        let within = |low: f64, value: i32, high: f64| {
            let (low, high) = (low.floor(), high.ceil().max(low.floor()));
            f64::from(value).clamp(low, high) as i32
        };
        let [mut left, mut top, mut right, mut bottom] = [left, top, right, bottom];
        for Rounded { from, to, .. } in &self.shapes {
            (left, right) = (within(from[0], left, to[0]), within(from[0], right, to[0]));
            (top, bottom) = (within(from[1], top, to[1]), within(from[1], bottom, to[1]));
        }
        let zones = self.uneven_rows([left, right]);
        let mut row = top;
        while row < bottom && left < right {
            let end = if zones.iter().any(|zone| zone.contains(&row)) {
                row + 1
            } else {
                let starts = zones.iter().map(|zone| zone.start);
                let next = starts.filter(|start| *start > row).min();
                next.unwrap_or(bottom).min(bottom)
            };
            let runs = self.runs(row, [left, right]);
            rects.extend(runs.iter().map(|run| RuntimeMaskedRect {
                edges: [run.from, row, run.to, end],
                coverage: run.color.alpha(),
            }));
            row = end;
        }
        rects
    }

    /// 가로로 `left..right`인 사각형에서 덮인 넓이가 줄마다 달라지는 범위입니다. 곡선이 걸치거나
    /// 영역의 위아래 끝이 픽셀 사이에 놓인 줄입니다.
    fn uneven_rows(&self, [left, right]: [i32; 2]) -> Vec<std::ops::Range<i32>> {
        let mut zones = Vec::new();
        for Rounded { from, to, radii } in self.shapes.iter().chain(&self.hole) {
            for edge in [from[1], to[1]] {
                // 빼는 상자의 위아래 끝에서는 픽셀 경계에 놓여도 줄의 모양이 바뀐다.
                zones.push(edge.floor() as i32..edge.ceil() as i32);
            }
            for (corner, [across, down]) in radii.iter().enumerate() {
                let is_right = matches!(corner, 1 | 2);
                let is_reached = if is_right {
                    f64::from(right) > to[0] - across
                } else {
                    f64::from(left) < from[0] + across
                };
                if *down == 0.0 || !is_reached {
                    continue;
                }
                zones.push(if corner < 2 {
                    from[1].floor() as i32..(from[1] + down).ceil() as i32
                } else {
                    (to[1] - down).floor() as i32..to[1].ceil() as i32
                });
            }
        }
        zones
    }

    /// 한 줄에서 덮인 넓이가 같은 구간입니다. 넓이는 색의 alpha에 담습니다.
    fn runs(&self, row: i32, [left, right]: [i32; 2]) -> Vec<Run> {
        let mut cover = Cover::default();
        let full = RuntimeSrgbColor::new(0.0, 0.0, 0.0, 1.0).ok();
        for line in 0..LINES {
            let y = f64::from(row) + (line as f64 + 0.5) / LINES as f64;
            let whole = Some([f64::from(left), f64::from(right)]);
            let span = self.shapes.iter().fold(whole, |span, shape| {
                let ([left, right], [from, to]) = (span?, shape.span(y)?);
                let span = [left.max(from), right.min(to)];
                (span[0] < span[1]).then_some(span)
            });
            let Some([from, to]) = span else {
                continue;
            };
            let hole = self.hole.and_then(|hole| hole.span(y)).unwrap_or([to; 2]);
            for span in [[from, to.min(hole[0])], [from.max(hole[1]), to]] {
                if span[0] < span[1] {
                    cover.add(span, full);
                }
            }
        }
        cover.runs(LINES as f64)
    }
}

/// 두 색을 겹친 결과입니다.
fn over(top: RuntimeSrgbColor, below: RuntimeSrgbColor) -> RuntimeSrgbColor {
    let mut mix = Mix::default();
    let alpha = f64::from(top.alpha());
    mix.add(top, 1.0);
    mix.add(below, 1.0 - alpha);
    mix.color().unwrap_or(top)
}

/// alpha를 곱한 색의 합입니다.
#[derive(Clone, Copy, Default, PartialEq)]
struct Mix {
    channels: [f64; 3],
    alpha: f64,
}

impl Mix {
    fn add(&mut self, color: RuntimeSrgbColor, weight: f64) {
        let alpha = f64::from(color.alpha()) * weight;
        let channels = [color.red(), color.green(), color.blue()];
        for (sum, channel) in self.channels.iter_mut().zip(channels) {
            *sum += f64::from(channel) * alpha;
        }
        self.alpha += alpha;
    }

    /// 거의 덮지 않은 픽셀에는 색이 없습니다.
    fn color(self) -> Option<RuntimeSrgbColor> {
        const NOTHING: f64 = 1.0 / 1024.0;
        if self.alpha < NOTHING {
            return None;
        }
        let [red, green, blue] = self
            .channels
            .map(|channel| (channel / self.alpha).clamp(0.0, 1.0) as f32);
        // 덮은 넓이를 더하면서 생긴 오차 때문에 불투명한 픽셀이 비치지 않게 한다.
        let alpha = if self.alpha > 1.0 - 1e-9 {
            1.0
        } else {
            self.alpha as f32
        };
        RuntimeSrgbColor::new(red, green, blue, alpha).ok()
    }
}

/// 한 줄에서 색마다 덮은 넓이의 변화입니다.
///
/// `at`에서 바뀐 양을 차례로 더하면 그 픽셀이 덮인 넓이가 됩니다.
#[derive(Default)]
struct Cover {
    changes: Vec<(i32, usize, f64)>,
    colors: Vec<RuntimeSrgbColor>,
}

impl Cover {
    fn add(&mut self, [from, to]: [f64; 2], color: Option<RuntimeSrgbColor>) {
        let Some(color) = color else {
            return;
        };
        let known = self.colors.iter().position(|item| *item == color);
        let index = known.unwrap_or_else(|| {
            self.colors.push(color);
            self.colors.len() - 1
        });
        for (x, sign) in [(from, 1.0), (to, -1.0)] {
            // 글의 배경은 문단의 왼쪽이나 위로 나가면 자리가 음수이다.
            let pixel = x.floor();
            let part = x - pixel;
            self.changes
                .push((pixel as i32, index, sign * (1.0 - part)));
            if part > 0.0 {
                self.changes.push((pixel as i32 + 1, index, sign * part));
            }
        }
    }

    fn runs(mut self, lines: f64) -> Vec<Run> {
        self.changes.sort_by_key(|change| change.0);
        let mut areas = vec![0.0; self.colors.len()];
        let mut runs: Vec<Run> = Vec::new();
        let mut changes = self.changes.iter().peekable();
        while let Some(&&(at, ..)) = changes.peek() {
            while let Some((_, index, area)) = changes.next_if(|change| change.0 == at) {
                areas[*index] += area;
            }
            let Some(&&(next, ..)) = changes.peek() else {
                break;
            };
            let mut mix = Mix::default();
            for (color, area) in self.colors.iter().zip(&areas) {
                mix.add(*color, (area / lines).max(0.0));
            }
            let Some(color) = mix.color() else {
                continue;
            };
            match runs.last_mut() {
                Some(run) if run.to == at && run.color == color => run.to = next,
                _ => runs.push(Run {
                    from: at,
                    to: next,
                    color,
                }),
            }
        }
        runs
    }
}

#[cfg(test)]
#[path = "rounded_tests.rs"]
pub(super) mod tests;
