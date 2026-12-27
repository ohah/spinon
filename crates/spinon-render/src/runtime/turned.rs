//! 돌리거나 기울인 모양이 픽셀을 덮은 비율입니다.
//!
//! Chrome처럼 픽셀의 가운데에서 변이나 곡선까지 화면에서 잰 거리로 비율을 구합니다.

use super::background::corner_coverage;
use super::rounded::Rounded;
use super::{RuntimeMaskedRect, RuntimePixelMap};

mod parts;
pub(super) use parts::{Part, gathered};
use parts::{area_of, cut};

/// 이보다 작은 비율의 차이는 보이지 않습니다.
const SLACK: f64 = 1.0 / 4096.0;

/// 같은 변환으로 돌리거나 기울인 둥근 상자가 모두 겹친 자리입니다.
#[derive(Clone, Debug)]
pub(super) struct Turned {
    /// 변환하기 전의 픽셀로 잰 모양
    shapes: Vec<Rounded>,
    map: RuntimePixelMap,
    /// 화면의 자리를 변환하기 전의 자리로 되돌리는 변환. 넓이가 0이면 없다.
    back: Option<RuntimePixelMap>,
    /// 가로와 세로로 덮인 비율에서 귀퉁이의 비율을 구하는 방법
    corner: Corner,
}

/// 가로와 세로로 덮인 비율에서 픽셀이 덮인 비율을 구하는 방법입니다.
type Corner = fn(f64, f64) -> f64;

/// 한 줄에서 덮인 비율이 같은 구간입니다.
#[derive(Clone, Copy, Debug)]
struct Strip {
    from: i32,
    to: i32,
    share: f64,
}

impl Turned {
    pub(super) fn new(map: RuntimePixelMap) -> Self {
        Self {
            shapes: Vec::new(),
            map,
            back: map.back(),
            corner: corner_coverage,
        }
    }

    /// 다른 모양에서 뺄 자리입니다. Chrome은 두 방법으로 뺍니다. 선의 안쪽은 작은 쪽을 쓰고, 그림자를 자르는 자리는 넓이를
    /// 셉니다.
    pub(super) fn hole(map: RuntimePixelMap, shape: Rounded, corner: Corner) -> Self {
        Self {
            shapes: vec![shape],
            corner,
            ..Self::new(map)
        }
    }

    pub(super) fn has_map(&self, map: RuntimePixelMap) -> bool {
        self.map == map
    }

    /// 상자 안쪽만 남깁니다.
    pub(super) fn keep(mut self, shape: Rounded) -> Self {
        self.shapes.push(shape);
        self
    }

    pub(super) fn moved(self, by: [f64; 2]) -> Self {
        Self {
            shapes: self.shapes,
            ..Self::new(self.map.then_moved(by))
        }
    }

    /// 화면의 영역이 모든 상자와 겹치는지 확인합니다. Blink처럼 되돌린 영역을 담는 가장 작은 사각형으로 봅니다.
    pub(super) fn touches(&self, [[left, top], [right, bottom]]: [[f64; 2]; 2]) -> bool {
        self.back.is_some_and(|back| {
            let [left, top, right, bottom] = back.edges([left, top, right, bottom]);
            let area = [[left, top], [right, bottom]];
            self.shapes.iter().all(|shape| shape.touches(area))
        })
    }

    /// 덮을 수 있는 픽셀의 왼쪽, 위, 오른쪽, 아래 끝입니다.
    fn reach(&self) -> [i32; 4] {
        let ends = self.shapes.iter().map(|shape| {
            let ([left, top], [right, bottom]) = (shape.from, shape.to);
            self.map.edges([left, top, right, bottom])
        });
        let far = f64::from(i32::MAX / 4);
        let [left, top, right, bottom] = ends.fold([-far, -far, far, far], |a, b| {
            [
                a[0].max(b[0]),
                a[1].max(b[1]),
                a[2].min(b[2]),
                a[3].min(b[3]),
            ]
        });
        [
            (left - 0.5).floor() as i32,
            (top - 0.5).floor() as i32,
            (right + 0.5).ceil() as i32,
            (bottom + 0.5).ceil() as i32,
        ]
    }

    /// 덮은 픽셀과 그 비율입니다. `hole`이 있으면 그것이 덮은 비율을 `cut`으로 뺍니다.
    pub(super) fn pieces(
        &self,
        hole: Option<(&Self, Corner)>,
        bounds: [i32; 4],
    ) -> Vec<RuntimeMaskedRect> {
        let reach = self.reach();
        let columns = [reach[0].max(bounds[0]), reach[2].min(bounds[2])];
        let rows = [reach[1].max(bounds[1]), reach[3].min(bounds[3])];
        stacked(rows, |row| {
            let strips = self.strips(row, columns);
            match hole {
                Some((hole, cut)) => joined(&strips, &hole.strips(row, columns), cut),
                None => strips,
            }
        })
    }

    /// 덮인 비율이 있는 사각형에서 이 자리와 겹친 조각만 남깁니다.
    pub(super) fn split(&self, rect: RuntimeMaskedRect) -> Vec<RuntimeMaskedRect> {
        let pieces = self.pieces(None, rect.edges).into_iter();
        let pieces = pieces.map(|piece| RuntimeMaskedRect {
            coverage: piece.coverage * rect.coverage,
            ..piece
        });
        pieces.collect()
    }

    /// 화면의 점 `at`이 가운데인 픽셀을 덮은 비율입니다.
    fn share_at(&self, back: RuntimePixelMap, at: [f64; 2]) -> f64 {
        let point = back.point(at);
        let shares = self.shapes.iter().map(|shape| {
            let [across, down] = [0, 1].map(|axis| {
                let [from, to] = [shape.from[axis], shape.to[axis]];
                share_between(point[axis], [from, to], grain(back, axis))
            });
            let is_beyond = across.max(down) < 0.5 && across.min(down) > 0.0;
            let flat = match is_beyond && self.is_sharp(shape, point) {
                // 뾰족한 귀퉁이의 바깥까지 두 변까지의 거리로 셈하면 멀리 번진다. 덮은 넓이를 쓴다.
                true => area_around(
                    at,
                    shape_corners(shape).map(|corner| self.map.point(corner)),
                ),
                false => (self.corner)(across, down),
            };
            flat.min(curve_share(shape, back, point))
        });
        shares.fold(1.0, f64::min)
    }

    /// `point`에서 가까운 귀퉁이가 화면에서 직각보다 뾰족한지 여부입니다.
    fn is_sharp(&self, shape: &Rounded, point: [f64; 2]) -> bool {
        let [a, b, c, d, ..] = self.map.values();
        let lean = (a * c + b * d) / (a.hypot(b) * c.hypot(d));
        let is_far = |axis: usize| 2.0 * point[axis] > shape.from[axis] + shape.to[axis];
        // 왼쪽 위와 오른쪽 아래의 귀퉁이는 각이 같고, 나머지 둘은 그 각을 180도에서 뺀 것이다.
        (if is_far(0) == is_far(1) { lean } else { -lean }) > 1e-6
    }

    /// 한 줄에서 `left..right`에 있는 픽셀이 덮인 비율입니다.
    fn strips(&self, row: i32, [left, right]: [i32; 2]) -> Vec<Strip> {
        let Some(back) = self.back else {
            return Vec::new();
        };
        let down = f64::from(row) + 0.5;
        let everywhere = [f64::from(left), f64::from(right - 1)];
        // 조금이라도 덮을 수 있는 픽셀과, 곧은 변만 있으면 모두 덮는 픽셀
        let (mut touched, mut full) = (everywhere, everywhere);
        for shape in &self.shapes {
            for axis in 0..2 {
                let line = Line::new(back, axis, down);
                let (from, to) = (shape.from[axis], shape.to[axis]);
                let half = grain(back, axis) / 2.0;
                touched = met(touched, line.columns([from - half, to + half]));
                full = met(full, line.columns([from + half, to - half]));
            }
        }
        if touched[0] > touched[1] {
            return Vec::new();
        }
        let first = (touched[0].floor() as i32).max(left);
        let last = (touched[1].ceil() as i32 + 1).min(right);
        let share = |column: i32| self.share_at(back, [f64::from(column) + 0.5, down]);
        let mut full = [
            (full[0] - 1e-6).ceil().max(f64::from(first)) as i32,
            ((full[1] + 1e-6).floor() as i32)
                .saturating_add(1)
                .min(last),
        ];
        // 모양이 볼록하므로 모두 덮은 픽셀은 한 구간에 이어져 있다.
        while full[0] < full[1] && share(full[0]) < 1.0 - SLACK {
            full[0] += 1;
        }
        while full[0] < full[1] && share(full[1] - 1) < 1.0 - SLACK {
            full[1] -= 1;
        }
        if full[0] >= full[1] {
            full = [last; 2];
        }
        let mut strips = Vec::new();
        let mut add = |from: i32, to: i32, share: f64| {
            if from < to && share > SLACK {
                push_strip(&mut strips, Strip { from, to, share });
            }
        };
        (first..full[0]).for_each(|column| add(column, column + 1, share(column)));
        add(full[0], full[1], 1.0);
        (full[1]..last).for_each(|column| add(column, column + 1, share(column)));
        strips
    }
}

fn shape_corners(shape: &Rounded) -> [[f64; 2]; 4] {
    let ([left, top], [right, bottom]) = (shape.from, shape.to);
    [[left, top], [right, top], [right, bottom], [left, bottom]]
}

/// 가운데가 `at`인 픽셀을 다각형이 덮은 넓이입니다.
fn area_around(at: [f64; 2], corners: [[f64; 2]; 4]) -> f64 {
    let near = at.map(|center| center - 0.5);
    let mut shape = corners.to_vec();
    for axis in 0..2 {
        shape = cut(shape, |point| point[axis] - near[axis]);
        shape = cut(shape, |point| near[axis] + 1.0 - point[axis]);
    }
    area_of(&shape, near)
}

/// 화면의 한 줄에서 변환하기 전의 자리가 한 축으로 바뀌는 모습입니다.
struct Line {
    /// 0번 픽셀의 가운데에서 잰 자리
    start: f64,
    /// 오른쪽 픽셀로 갈 때마다 바뀌는 거리
    step: f64,
}

impl Line {
    fn new(back: RuntimePixelMap, axis: usize, down: f64) -> Self {
        Self {
            start: back.point([0.5, down])[axis],
            step: back.slope(axis)[0],
        }
    }

    /// 자리가 `from..=to`에 놓이는 픽셀의 번호입니다. 없으면 시작이 끝보다 큽니다.
    fn columns(&self, [from, to]: [f64; 2]) -> [f64; 2] {
        const NONE: [f64; 2] = [f64::INFINITY, f64::NEG_INFINITY];
        const ALL: [f64; 2] = [f64::NEG_INFINITY, f64::INFINITY];
        if from > to {
            return NONE;
        }
        if self.step.abs() < 1e-12 {
            let is_in = (from..=to).contains(&self.start);
            return if is_in { ALL } else { NONE };
        }
        let [a, b] = [from, to].map(|at| (at - self.start) / self.step);
        [a.min(b), a.max(b)]
    }
}

fn met(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0].max(b[0]), a[1].min(b[1])]
}

/// 화면에서 1픽셀 갈 때 변환하기 전의 자리가 `axis`로 가장 많이 바뀌는 거리입니다.
pub(super) fn grain(back: RuntimePixelMap, axis: usize) -> f64 {
    let [across, down] = back.slope(axis);
    across.hypot(down)
}

/// `from`과 `to` 사이가 픽셀을 덮은 비율입니다. 픽셀의 너비는 `grain`입니다.
fn share_between(at: f64, [from, to]: [f64; 2], grain: f64) -> f64 {
    let past = |distance: f64| (distance / grain + 0.5).clamp(0.0, 1.0);
    (past(at - from) + past(to - at) - 1.0).max(0.0)
}

/// 둥근 모서리의 곡선 안쪽이 픽셀을 덮은 비율입니다. 곡선이 없는 자리에서는 1입니다.
fn curve_share(shape: &Rounded, back: RuntimePixelMap, [x, y]: [f64; 2]) -> f64 {
    let corners =
        shape
            .radii
            .iter()
            .zip([[false, false], [true, false], [true, true], [false, true]]);
    for ([across, down], [is_right, is_low]) in corners {
        if *across <= 0.0 || *down <= 0.0 {
            continue;
        }
        // 곡선의 가운데에서 모서리 쪽으로 간 거리
        let out = |at: f64, from: f64, to: f64, radius: f64, is_far: bool| match is_far {
            true => at - (to - radius),
            false => from + radius - at,
        };
        let u = out(x, shape.from[0], shape.to[0], *across, is_right) / across;
        let v = out(y, shape.from[1], shape.to[1], *down, is_low) / down;
        if u <= 0.0 || v <= 0.0 {
            continue;
        }
        let length = u.hypot(v);
        let toward = |part: f64, radius: f64, is_far: bool| {
            let part = part / (length * radius);
            if is_far { part } else { -part }
        };
        let gradient = [toward(u, *across, is_right), toward(v, *down, is_low)];
        let steps = [0, 1]
            .map(|axis| gradient[0] * back.slope(0)[axis] + gradient[1] * back.slope(1)[axis]);
        let distance = (1.0 - length) / steps[0].hypot(steps[1]);
        return (distance + 0.5).clamp(0.0, 1.0);
    }
    1.0
}

/// 비율이 같은 이웃한 구간을 합치며 더합니다.
fn push_strip(strips: &mut Vec<Strip>, strip: Strip) {
    if let Some(last) = strips.last_mut()
        && last.to == strip.from
        && (last.share - strip.share).abs() < SLACK
    {
        last.to = strip.to;
        return;
    }
    strips.push(strip);
}

/// 두 줄의 비율을 `share`로 합칩니다. 덮지 않은 자리의 비율은 0입니다.
fn joined(a: &[Strip], b: &[Strip], share: fn(f64, f64) -> f64) -> Vec<Strip> {
    let both = || a.iter().chain(b);
    let mut ends: Vec<i32> = both().flat_map(|strip| [strip.from, strip.to]).collect();
    ends.sort_unstable();
    ends.dedup();
    let (mut a, mut b) = (a.iter().peekable(), b.iter().peekable());
    let at = |strips: &mut std::iter::Peekable<std::slice::Iter<'_, Strip>>, from: i32| {
        while strips.next_if(|strip| strip.to <= from).is_some() {}
        let here = strips.peek().filter(|strip| strip.from <= from);
        here.map_or(0.0, |strip| strip.share)
    };
    let mut strips = Vec::new();
    for pair in ends.windows(2) {
        let share = share(at(&mut a, pair[0]), at(&mut b, pair[0]));
        if share > SLACK {
            let (from, to) = (pair[0], pair[1]);
            push_strip(&mut strips, Strip { from, to, share });
        }
    }
    strips
}

/// 줄마다 구한 구간을 사각형으로 바꿉니다. 모양이 같은 이웃한 줄은 합칩니다.
fn stacked(rows: [i32; 2], strips: impl Fn(i32) -> Vec<Strip>) -> Vec<RuntimeMaskedRect> {
    let is_same = |a: &[Strip], b: &[Strip]| {
        a.len() == b.len()
            && a.iter()
                .zip(b)
                .all(|(a, b)| (a.from, a.to) == (b.from, b.to) && (a.share - b.share).abs() < SLACK)
    };
    let mut pieces = Vec::new();
    let mut add = |strips: &[Strip], top: i32, bottom: i32| {
        pieces.extend(strips.iter().map(|strip| RuntimeMaskedRect {
            edges: [strip.from, top, strip.to, bottom],
            coverage: strip.share as f32,
        }));
    };
    let mut above: (Vec<Strip>, i32) = (Vec::new(), rows[0]);
    for row in rows[0]..rows[1] {
        let here = strips(row);
        if !is_same(&above.0, &here) {
            add(&above.0, above.1, row);
            above = (here, row);
        }
    }
    add(&above.0, above.1, rows[1]);
    pieces
}

#[cfg(test)]
#[path = "turned_tests.rs"]
mod tests;
