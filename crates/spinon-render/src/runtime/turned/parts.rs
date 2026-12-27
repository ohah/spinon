//! 서로 맞닿은 조각을 변환한 다음 픽셀마다 각 조각이 덮은 넓이에 따라 색을 합칩니다.

use super::super::{
    RuntimePixelMap, RuntimePixelRect, RuntimeSrgbColor, border::Quad, transformed_box::whole_edges,
};
use super::SLACK;

/// 변환하기 전에 나눈 조각입니다.
pub(in crate::runtime) enum Part {
    Rect(RuntimePixelRect),
    Quad(Quad),
}

/// 화면에 놓은 조각입니다. 꼭짓점의 단위는 화면의 픽셀입니다.
struct Placed {
    corners: [[f64; 2]; 4],
    /// 덮을 수 있는 픽셀의 왼쪽, 위, 오른쪽, 아래 끝
    reach: [i32; 4],
    /// 불투명도를 곱한 색과 불투명도
    color: [f64; 4],
}

impl Placed {
    fn new(part: &Part, map: RuntimePixelMap) -> Self {
        let (corners, color) = match part {
            Part::Rect(rect) => {
                let [left, top, right, bottom] = rect.edges.map(f64::from);
                let corners = [[left, top], [right, top], [right, bottom], [left, bottom]];
                (corners, rect.color)
            }
            Part::Quad((corners, color)) => (*corners, *color),
        };
        let corners = corners.map(|corner| map.point(corner));
        let ends = |axis: usize| {
            let ends = corners.iter().map(|corner| corner[axis]);
            let least = ends.clone().fold(f64::INFINITY, f64::min);
            [least, ends.fold(f64::NEG_INFINITY, f64::max)]
        };
        let ([left, right], [top, bottom]) = (ends(0), ends(1));
        let alpha = f64::from(color.alpha());
        let channels = [color.red(), color.green(), color.blue(), 1.0];
        Self {
            corners,
            reach: whole_edges([left, top, right, bottom]),
            color: channels.map(|channel| f64::from(channel) * alpha),
        }
    }

    /// 다각형에서 한 줄에 놓인 부분입니다. 닿지 않으면 없습니다.
    fn band(&self, row: i32) -> Option<Band<'_>> {
        if !(self.reach[1]..self.reach[3]).contains(&row) {
            return None;
        }
        let top = f64::from(row);
        let shape = cut(self.corners.to_vec(), |point| point[1] - top);
        let shape = cut(shape, |point| top + 1.0 - point[1]);
        let ends = shape.iter().map(|point| point[0]);
        let from = ends.clone().fold(f64::INFINITY, f64::min);
        let to = ends.fold(f64::NEG_INFINITY, f64::max);
        (from < to).then(|| Band {
            shape,
            columns: [from.floor() as i32, to.ceil() as i32],
            top,
            color: &self.color,
        })
    }
}

/// 다각형에서 한 줄에 놓인 부분입니다.
struct Band<'a> {
    shape: Vec<[f64; 2]>,
    /// 닿은 픽셀의 왼쪽과 오른쪽 끝
    columns: [i32; 2],
    top: f64,
    color: &'a [f64; 4],
}

impl Band<'_> {
    /// `left`부터 놓인 픽셀마다, 덮은 넓이만큼 색을 더합니다.
    fn add_to(&self, left: i32, sums: &mut [[f64; 4]]) {
        let (band, top) = (&self.shape, self.top);
        // 줄의 위쪽 끝이나 아래쪽 끝에서 덮은 구간
        let span = |at: f64| {
            let near = band.iter().filter(|point| (point[1] - at).abs() < 1e-9);
            near.fold([f64::INFINITY, f64::NEG_INFINITY], |span, point| {
                [span[0].min(point[0]), span[1].max(point[0])]
            })
        };
        let (above, below) = (span(top), span(top + 1.0));
        // 모양이 볼록하므로 위와 아래에서 모두 덮은 자리는 빈틈없이 덮는다.
        let full = [
            above[0].max(below[0]).ceil(),
            above[1].min(below[1]).floor(),
        ];
        let right = left + sums.len() as i32;
        for column in self.columns[0].max(left)..self.columns[1].min(right) {
            let start = f64::from(column);
            let area = if full[0] <= start && start + 1.0 <= full[1] {
                1.0
            } else {
                let part = cut(band.clone(), |point| point[0] - start);
                area_of(&cut(part, |point| start + 1.0 - point[0]), [start, top])
            };
            let sum = &mut sums[(column - left) as usize];
            for (sum, channel) in sum.iter_mut().zip(self.color) {
                *sum += channel * area;
            }
        }
    }
}

/// 다각형의 넓이입니다. 오차가 커지지 않도록 가까운 자리 `near`에서 잽니다.
pub(super) fn area_of(shape: &[[f64; 2]], near: [f64; 2]) -> f64 {
    let next = shape.iter().cycle().skip(1);
    let pairs = shape.iter().zip(next);
    let doubled: f64 = pairs
        .map(|(a, b)| (a[0] - near[0]) * (b[1] - near[1]) - (b[0] - near[0]) * (a[1] - near[1]))
        .sum();
    doubled.abs() / 2.0
}

/// 다각형에서 `depth`가 음수가 아닌 쪽만 남깁니다.
pub(super) fn cut(shape: Vec<[f64; 2]>, depth: impl Fn([f64; 2]) -> f64) -> Vec<[f64; 2]> {
    let mut left = Vec::with_capacity(shape.len() + 1);
    let next = shape.iter().cycle().skip(1);
    for (a, b) in shape.iter().zip(next) {
        let (from, to) = (depth(*a), depth(*b));
        if from >= 0.0 {
            left.push(*a);
        }
        if (from >= 0.0) != (to >= 0.0) {
            let part = from / (from - to);
            left.push([0, 1].map(|axis| a[axis] + part * (b[axis] - a[axis])));
        }
    }
    left
}

/// 변환하기 전에 나눈 조각을 돌리거나 기울여서 픽셀마다 색을 모읍니다. 겹치지 않고 맞닿은 조각 사이에는 틈이 생기지
/// 않습니다.
pub(in crate::runtime) fn gathered(
    parts: impl Iterator<Item = Part>,
    map: RuntimePixelMap,
    bounds: [i32; 4],
) -> Vec<RuntimePixelRect> {
    if map.back().is_none() {
        return Vec::new();
    }
    let parts: Vec<_> = parts.map(|part| Placed::new(&part, map)).collect();
    let edge = |side: usize, pick: fn(i32, i32) -> i32| {
        let edges = parts.iter().map(|part| part.reach[side]);
        edges.reduce(pick).unwrap_or_default()
    };
    let [left, top] = [0, 1].map(|side| edge(side, i32::min).max(bounds[side]));
    let [right, bottom] = [2, 3].map(|side| edge(side, i32::max).min(bounds[side]));
    let mut found = Vec::new();
    for row in top..bottom {
        let bands: Vec<_> = parts.iter().filter_map(|part| part.band(row)).collect();
        let start = bands.iter().map(|band| band.columns[0]).min();
        let end = bands.iter().map(|band| band.columns[1]).max();
        let (Some(start), Some(end)) = (start, end) else {
            continue;
        };
        let (left, right) = (left.max(start), right.min(end));
        if left >= right {
            continue;
        }
        let mut sums = vec![[0.0; 4]; (right - left) as usize];
        for band in &bands {
            band.add_to(left, &mut sums);
        }
        let mut column = left;
        let is_same =
            |a: &[f64; 4], b: &[f64; 4]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-6);
        for run in sums.chunk_by(is_same) {
            let from = column;
            column += run.len() as i32;
            let [red, green, blue, alpha] = run[0];
            let part = |sum: f64| (sum / alpha).clamp(0.0, 1.0) as f32;
            let color = || {
                let alpha = alpha.min(1.0) as f32;
                RuntimeSrgbColor::new(part(red), part(green), part(blue), alpha).ok()
            };
            if let Some(color) = (alpha > SLACK).then(color).flatten() {
                let edges = [from, row, column, row + 1];
                found.push(RuntimePixelRect { edges, color });
            }
        }
    }
    found
}
