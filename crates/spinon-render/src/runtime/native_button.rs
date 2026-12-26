//! 꾸미지 않은 `button`의 모양입니다. Chrome이 Android와 Linux에서 그리는 방법을 그대로 따릅니다.

use super::rounded::Rounded;
use super::{RuntimePixelMap, RuntimePixelRect, RuntimeSrgbColor, snap_to_pixel};

/// 한 픽셀을 나누는 가로선의 수. 곡선이 덮는 넓이를 이 선들의 평균으로 구합니다.
const LINES: i32 = 16;
/// 가로나 세로가 이보다 짧은 기기 픽셀이면 테두리 없이 채우기만 합니다.
const SMALLEST: i32 = 5;

/// 운영체제의 단추처럼 그리는 버튼의 상태입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RuntimeNativeButton {
    pub is_dark: bool,
    pub is_disabled: bool,
}

/// 색과 불투명도입니다. 불투명도는 255가 완전히 불투명합니다.
type Paint = [u8; 4];

/// 아래에 까는 면, 단추의 면, 테두리의 색입니다.
struct Look {
    under: Option<Paint>,
    fill: Paint,
    line: Paint,
}

/// 원점에 놓은 단추에서 각 층이 덮는 자리입니다. 면은 테두리의 한가운데까지 채웁니다.
struct Shape {
    fill: Rounded,
    outer: Rounded,
    inner: Rounded,
}

impl RuntimeNativeButton {
    /// 단추를 겹치지 않는 단색 사각형으로 나눕니다. `outer`는 픽셀에 맞춘 테두리 상자이고 `scale`은 CSS 1px이
    /// 차지하는 가로와 세로 픽셀 수입니다. 여러 층을 미리 합쳐서 한 겹으로 그립니다.
    pub fn pixel_rects(self, outer: [i32; 4], scale: [f64; 2]) -> Vec<RuntimePixelRect> {
        let [left, top, right, bottom] = outer;
        let size = [right.saturating_sub(left), bottom.saturating_sub(top)];
        if size.iter().any(|length| *length <= 0) {
            return Vec::new();
        }
        let look = self.look();
        if size.iter().any(|length| *length < SMALLEST) {
            let color = blend([(look.fill, 1.0)]);
            let rect = color.map(|color| RuntimePixelRect {
                edges: outer,
                color,
            });
            return rect.into_iter().collect();
        }
        let (shape, corner) = Shape::new(size, scale[0].min(scale[1]));
        shape.rects(&look, [left, top], size, corner)
    }

    /// 픽셀에 맞춘 단추를 옮기거나 키워서 단색 사각형으로 나눕니다. 테두리의 너비는 키우기 전에 정합니다.
    pub(super) fn mapped_rects(
        self,
        outer: [i32; 4],
        scale: [f64; 2],
        map: RuntimePixelMap,
    ) -> Vec<RuntimePixelRect> {
        let [left, top, right, bottom] = outer;
        let size = [right.saturating_sub(left), bottom.saturating_sub(top)];
        if size.iter().any(|length| *length < SMALLEST) {
            let rects = self.pixel_rects(outer, scale).into_iter();
            return rects
                .flat_map(|rect| map.pieces(rect.edges.map(f64::from), rect.color))
                .collect();
        }
        let (shape, corner) = Shape::new(size, scale[0].min(scale[1]));
        let start = [left, top].map(f64::from);
        let [from, to] = [[0.0; 2], size.map(f64::from)]
            .map(|at| map.point([at[0] + start[0], at[1] + start[1]]));
        // Chrome은 옮긴 테두리 상자를 가장 가까운 픽셀에 맞춘 범위 밖에는 칠하지 않는다.
        let origin = from.map(snap_to_pixel);
        let size = [0, 1].map(|axis| snap_to_pixel(to[axis]) - origin[axis]);
        if size.iter().any(|length| *length <= 0) {
            return Vec::new();
        }
        let back = origin.map(|edge| -f64::from(edge));
        let shape = shape.each(|part| map.shape(part.moved(start)).moved(back));
        // 곡선이 지나는 픽셀에, 양 끝에서 조금만 덮은 픽셀까지 하나씩 나눈다.
        let corner = (f64::from(corner) * map.scale()).ceil() as i32 + 1;
        shape.rects(&self.look(), origin, size, corner)
    }

    fn look(self) -> Look {
        let gray = |level: u8, alpha: u8| [level, level, level, alpha];
        match (self.is_dark, self.is_disabled) {
            (false, false) => Look {
                under: None,
                fill: gray(0xef, 0xff),
                line: gray(0x76, 0xff),
            },
            (false, true) => Look {
                under: Some(gray(0xa9, 0x33)),
                fill: gray(0xef, 0x4d),
                line: gray(0x76, 0x4d),
            },
            (true, false) => Look {
                under: None,
                fill: gray(0x6b, 0xff),
                line: gray(0x6b, 0xff),
            },
            (true, true) => Look {
                under: Some(gray(0x36, 0xff)),
                fill: gray(0x36, 0xff),
                line: gray(0x36, 0xff),
            },
        }
    }
}

/// 양쪽 모서리는 한 픽셀씩, 그 사이의 곧은 부분은 한 번에 나눕니다.
fn cells(length: i32, corner: i32) -> impl Iterator<Item = [i32; 2]> {
    let start = corner.min(length);
    let end = (length - corner).max(start);
    let single = |at: i32| [at, at + 1];
    let middle = (start < end).then_some([start, end]);
    (0..start)
        .map(single)
        .chain(middle)
        .chain((end..length).map(single))
}

impl Shape {
    /// 단추의 모양과, 모서리의 곡선이 지나는 픽셀 수입니다.
    fn new(size: [i32; 2], zoom: f64) -> (Self, i32) {
        // CSS의 테두리와 달리 선의 너비와 반지름을 픽셀 단위로 내림한다.
        let line = zoom.floor().max(1.0);
        let radius = (2.0 * zoom).floor().max(1.0);
        let half = line / 2.0;
        let [width, height] = size.map(f64::from);
        let to = [width - half, height - half];
        let fill = Rounded::new([half; 2], to, [[radius; 2]; 4]);
        let outer = Rounded {
            from: [0.0; 2],
            to: [width, height],
            radii: fill.radii.map(|radius| radius.map(|length| length + half)),
        };
        let shape = Self {
            fill,
            outer,
            inner: fill.inset([half; 4]),
        };
        (shape, (radius + half).ceil() as i32)
    }

    fn each(self, change: impl Fn(Rounded) -> Rounded) -> Self {
        Self {
            fill: change(self.fill),
            outer: change(self.outer),
            inner: change(self.inner),
        }
    }

    /// 픽셀 `origin`에서 시작하는 `size` 크기의 자리를 겹치지 않는 사각형으로 나눕니다. `corner`는 양 끝에서 픽셀마다
    /// 나눌 너비입니다.
    fn rects(
        &self,
        look: &Look,
        [left, top]: [i32; 2],
        size: [i32; 2],
        corner: i32,
    ) -> Vec<RuntimePixelRect> {
        let mut rects: Vec<RuntimePixelRect> = Vec::new();
        for [from, to] in cells(size[1], corner) {
            let first = rects.len();
            for [start, end] in cells(size[0], corner) {
                let Some(color) = self.color(look, [start, from]) else {
                    continue;
                };
                match rects[first..].last_mut() {
                    Some(last) if last.edges[2] == left + start && last.color == color => {
                        last.edges[2] = left + end;
                    }
                    _ => rects.push(RuntimePixelRect {
                        edges: [left + start, top + from, left + end, top + to],
                        color,
                    }),
                }
            }
        }
        rects
    }

    fn color(&self, look: &Look, at: [i32; 2]) -> Option<RuntimeSrgbColor> {
        let [fill, outer, inner] = [self.fill, self.outer, self.inner].map(|s| coverage(s, at));
        let under = look.under.map(|paint| (paint, fill));
        let layers = [(look.fill, fill), (look.line, outer - inner)];
        blend(under.into_iter().chain(layers))
    }
}

/// `at`에서 시작하는 픽셀을 덮는 비율입니다.
fn coverage(shape: Rounded, [x, y]: [i32; 2]) -> f64 {
    let (left, top) = (f64::from(x), f64::from(y));
    let covered = (0..LINES).map(|line| {
        let y = top + (f64::from(line) + 0.5) / f64::from(LINES);
        shape.span(y).map_or(0.0, |[from, to]| {
            (to.min(left + 1.0) - from.max(left)).max(0.0)
        })
    });
    covered.sum::<f64>() / f64::from(LINES)
}

/// 아래에 있는 것부터 놓은 층을 한 색으로 합칩니다. 아무것도 덮지 않으면 `None`입니다.
fn blend(layers: impl IntoIterator<Item = (Paint, f64)>) -> Option<RuntimeSrgbColor> {
    let mut color = [0.0; 4];
    for ([red, green, blue, alpha], share) in layers {
        let alpha = f64::from(alpha) / 255.0 * share;
        let above = [red, green, blue, 255].map(|channel| f64::from(channel) / 255.0 * alpha);
        for (below, above) in color.iter_mut().zip(above) {
            *below = *below * (1.0 - alpha) + above;
        }
    }
    let [red, green, blue, alpha] = color;
    if alpha <= 0.0 {
        return None;
    }
    let channel = |value: f64| (value / alpha).clamp(0.0, 1.0) as f32;
    let [red, green, blue] = [red, green, blue].map(channel);
    RuntimeSrgbColor::new(red, green, blue, alpha.min(1.0) as f32).ok()
}

#[cfg(test)]
#[path = "native_button_tests.rs"]
mod tests;
