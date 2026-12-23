use std::sync::Arc;

use super::rounded::Rounded;

/// 너비가 이보다 큰 `dotted`는 둥근 점으로 그립니다.
const LARGEST_SQUARE_DOT: i32 = 3;

/// 점선의 모양입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum DashStyle {
    Dashed,
    Dotted,
}

/// 점선 한 변이 칠하는 자리입니다. 단위는 기기의 픽셀이고 상자의 왼쪽 위에서 잽니다.
#[derive(Clone, Debug)]
pub(super) enum Dashes {
    /// 위나 아래 변의 선분. 가로로 잰 시작과 끝이고 `rows`는 변의 위와 아래 끝이다.
    Across {
        marks: Vec<[f64; 2]>,
        rows: [f64; 2],
    },
    /// 왼쪽이나 오른쪽 변의 선분. 세로로 잰 시작과 끝이다.
    Down(Vec<[f64; 2]>),
    /// 위에서부터 놓은 둥근 점의 중심
    Dots { centers: Vec<[f64; 2]>, radius: f64 },
    /// 둥근 테두리의 가운데 선을 따라 이어지는 선분
    Along {
        track: Arc<Track>,
        dash: f64,
        period: f64,
        /// 가운데 선에서 선분이 덮는 거리. 테두리보다 두꺼워서 각진 모서리의 안쪽까지 덮는다.
        reach: f64,
        /// 위에서부터 놓은, 칠하는지가 바뀌는 자리
        ends: Vec<Cut>,
    },
}

/// 가운데 선에 수직으로 선분을 자르는 자리입니다.
#[derive(Clone, Copy, Debug)]
pub(super) struct Cut {
    at: [f64; 2],
    /// 가운데 선이 나아가는 방향
    direction: [f64; 2],
}

/// 변의 길이에 맞춰 고른 선분의 길이와 간격입니다.
struct Rhythm {
    dash: f64,
    period: f64,
}

impl Rhythm {
    /// Chrome처럼 정해진 간격에 가장 가까우면서 끝이 맞는 간격을 고릅니다. 두 개도 놓을 수 없으면
    /// 이어진 선이 됩니다.
    fn dashed(width: i32, length: f64, is_closed: bool) -> Self {
        // 얇은 선은 선분과 간격이 모두 조금 길다.
        let (dash, gap) = if width >= 3 { (2, 1) } else { (3, 2) };
        let [dash, gap] = [dash, gap].map(|ratio| f64::from(ratio * width));
        if length <= 2.0 * dash {
            return Self {
                dash: f64::INFINITY,
                period: f64::INFINITY,
            };
        }
        let pair = 2.0 * dash + if is_closed { 2.0 * gap } else { gap };
        if length <= pair {
            let ratio = length / pair;
            return Self {
                dash: dash * ratio,
                period: (dash + gap) * ratio,
            };
        }
        Self {
            dash,
            period: dash + best_gap(length, dash, gap, is_closed),
        }
    }

    /// 시작이 `length` 안에 있는 선분입니다.
    fn starts(&self, length: f64) -> impl Iterator<Item = f64> {
        let period = self.period;
        (0..)
            .map(move |index| match index {
                0 => 0.0,
                _ => f64::from(index) * period,
            })
            .take_while(move |start| *start < length - 1e-6)
    }
}

fn best_gap(length: f64, dash: f64, gap: f64, is_closed: bool) -> f64 {
    let available = if is_closed { length } else { length + gap };
    let fewer = (available / (dash + gap)).floor();
    let fit = |count: f64| {
        let gaps = if is_closed { count } else { count - 1.0 };
        (length - count * dash) / gaps
    };
    let (wide, narrow) = (fit(fewer), fit(fewer + 1.0));
    if narrow <= 0.0 || (wide - gap).abs() < (narrow - gap).abs() {
        wide
    } else {
        narrow
    }
}

impl Dashes {
    /// 곧은 변입니다. `side`는 위부터 시계 방향으로 센 번호이고 `size`는 테두리 상자의 크기입니다.
    pub(super) fn straight(style: DashStyle, side: usize, width: i32, size: [i32; 2]) -> Self {
        let is_down = side % 2 == 1;
        let length = size[usize::from(is_down)];
        let is_round = style == DashStyle::Dotted && width > LARGEST_SQUARE_DOT;
        if is_round {
            let (radius, end) = (f64::from(width) / 2.0, f64::from(length));
            let far = f64::from(size[usize::from(!is_down)]) - radius;
            let across = if matches!(side, 1 | 2) { far } else { radius };
            let period = dot_period(width, end, false);
            let centers = (0..)
                .map(|index| radius + f64::from(index) * period)
                .take_while(|at| *at <= end - radius + 1e-3 || *at == radius)
                .map(|at| if is_down { [across, at] } else { [at, across] })
                .collect();
            return Self::Dots { centers, radius };
        }
        let marks = if style == DashStyle::Dotted {
            square_dots(length, width)
        } else {
            let end = f64::from(length);
            let rhythm = Rhythm::dashed(width, end, false);
            let marks = rhythm.starts(end);
            marks
                .map(|start| [start, (start + rhythm.dash).min(end)])
                .collect()
        };
        if is_down {
            return Self::Down(marks);
        }
        let top = if side == 0 { 0 } else { size[1] - width };
        let rows = [top, top + width].map(f64::from);
        Self::Across { marks, rows }
    }

    /// 안쪽 모서리까지 둥근 변입니다. 네 변의 가운데를 잇는 선을 따라 한 바퀴 이어집니다.
    ///
    /// `stroke`는 이 변과 맞닿은 두 변의 너비에서 가장 큰 값입니다.
    pub(super) fn along(style: DashStyle, width: i32, stroke: i32, track: &Arc<Track>) -> Self {
        let length = track.length().floor();
        if style == DashStyle::Dotted && width > LARGEST_SQUARE_DOT {
            let period = dot_period(width, length, true);
            let places = (0..).map(|index| f64::from(index) * period);
            let places = places.take_while(|at| *at < track.length() - 1e-6);
            let mut centers: Vec<_> = places.map(|at| track.at(at).at).collect();
            centers.sort_by(|a, b| a[1].total_cmp(&b[1]));
            return Self::Dots {
                centers,
                radius: f64::from(width) / 2.0,
            };
        }
        let rhythm = match style {
            // 얇은 점은 간격을 늘리지 않는다.
            DashStyle::Dotted => Rhythm {
                dash: f64::from(width),
                period: f64::from(2 * width),
            },
            DashStyle::Dashed => Rhythm::dashed(width, length, true),
        };
        let Rhythm { dash, period } = rhythm;
        let starts = rhythm.starts(track.length());
        let cuts = starts.flat_map(|start| [start, start + dash]);
        let cuts = cuts.filter(|at| *at < track.length());
        let ends = cuts.map(|at| track.at(at)).chain(track.edge_ends());
        let mut ends: Vec<_> = ends.collect();
        ends.sort_by(|a, b| a.at[1].total_cmp(&b.at[1]));
        Self::Along {
            track: Arc::clone(track),
            dash,
            period,
            // Chrome은 가운데 선에서 양쪽으로 너비의 1.1배까지 칠한 뒤 테두리만 남긴다.
            reach: f64::from(stroke) * 1.1,
            ends,
        }
    }

    /// `row`부터 한 픽셀 높이의 줄에 닿을 수 있는 것만 남깁니다.
    pub(super) fn near_row(&self, row: f64) -> Self {
        match self {
            Self::Across { marks, rows } => Self::Across {
                marks: match rows[0] <= row && row < rows[1] {
                    true => marks.clone(),
                    false => Vec::new(),
                },
                rows: *rows,
            },
            Self::Down(marks) => {
                let marks = marks.iter().copied();
                Self::Down(
                    marks
                        .filter(|[from, to]| *from < row + 1.0 && *to > row)
                        .collect(),
                )
            }
            Self::Dots { centers, radius } => Self::Dots {
                centers: near(centers, |center| center[1], row, *radius).to_vec(),
                radius: *radius,
            },
            Self::Along {
                track,
                dash,
                period,
                reach,
                ends,
            } => Self::Along {
                track: Arc::clone(track),
                dash: *dash,
                period: *period,
                reach: *reach,
                ends: near(ends, |end| end.at[1], row, *reach)
                    .iter()
                    .copied()
                    .filter(|end| {
                        // 세로로 나아가는 선은 가로로 잘리므로 그 줄에만 영향을 준다.
                        let is_level = end.direction[0] == 0.0;
                        !is_level || end.at[1] > row && end.at[1] < row + 1.0
                    })
                    .collect(),
            },
        }
    }

    /// `near_row`로 고른 뒤, 그 줄의 위에서 아래까지 칠하는 자리가 같은지 확인합니다.
    pub(super) fn is_level(&self, row: f64) -> bool {
        match self {
            Self::Across { marks, .. } => marks.is_empty(),
            Self::Down(marks) => marks
                .iter()
                .all(|[from, to]| *from <= row && row + 1.0 <= *to),
            Self::Dots { centers, .. } => centers.is_empty(),
            Self::Along { ends, .. } => ends.is_empty(),
        }
    }

    pub(super) fn covers(&self, point: [f64; 2]) -> bool {
        let has = |marks: &[[f64; 2]], at: f64| {
            let next = marks.partition_point(|[from, _]| *from <= at);
            next > 0 && at < marks[next - 1][1]
        };
        match self {
            Self::Across { marks, .. } => has(marks, point[0]),
            Self::Down(marks) => has(marks, point[1]),
            Self::Dots { centers, radius } => centers.iter().any(|center| {
                (center[0] - point[0]).powi(2) + (center[1] - point[1]).powi(2) <= radius * radius
            }),
            Self::Along {
                track,
                dash,
                period,
                reach,
                ..
            } => {
                let is_on = |at: f64| period.is_infinite() || at % period < *dash;
                let mut is_close = false;
                for (at, distance) in track.on_edges(point, *reach) {
                    if is_on(at) {
                        return true;
                    }
                    is_close |= distance < reach * 0.4;
                }
                // 곧은 변의 가운데 선에 붙어 있으면 다른 곳이 더 가까울 수 없다.
                !is_close && is_on(track.nearest(point))
            }
        }
    }

    /// 높이가 `y`인 가로선에서 칠하는지가 바뀔 수 있는 자리를 더합니다.
    pub(super) fn add_boundaries(&self, y: f64, at: &mut Vec<f64>) {
        match self {
            Self::Across { marks, .. } => at.extend(marks.iter().flatten()),
            Self::Down(_) => {}
            Self::Dots { centers, radius } => {
                for [x, center] in centers {
                    let half = (radius * radius - (y - center) * (y - center)).sqrt();
                    if half > 0.0 {
                        at.extend([x - half, x + half]);
                    }
                }
            }
            Self::Along {
                ends, track, reach, ..
            } => {
                at.extend(track.edge_sides(*reach));
                for Cut { at: end, direction } in ends {
                    // 가운데 선에 수직인 직선이 가로선과 만나는 자리
                    if direction[0].abs() > 1e-6 {
                        at.push(end[0] - (y - end[1]) * direction[1] / direction[0]);
                    }
                }
            }
        }
    }
}

/// 위에서부터 놓은 `items`에서 `row`부터 한 픽셀 높이의 줄과 `reach`보다 가까운 것입니다.
fn near<T>(items: &[T], y: impl Fn(&T) -> f64, row: f64, reach: f64) -> &[T] {
    let start = items.partition_point(|item| y(item) <= row - reach);
    let end = items.partition_point(|item| y(item) < row + 1.0 + reach);
    &items[start..end.max(start)]
}

/// 둥근 점의 중심 사이의 거리입니다.
fn dot_period(width: i32, length: f64, is_closed: bool) -> f64 {
    let width = f64::from(width);
    if length < 2.0 * width {
        return 2.0 * width;
    }
    if length == 2.0 * width && !is_closed {
        // 점 두 개가 꼭 맞으면 Chrome은 둘을 이은 알약 모양으로 그린다. 촘촘한 점으로 채운다.
        return width / 32.0;
    }
    // 반올림 오차로 마지막 점이 빠지지 않도록 Chrome은 간격을 조금 줄인다.
    best_gap(length, width, width, is_closed) + width - 0.01
}

/// 얇은 `dotted`의 네모난 점입니다. 간격을 늘리지 않고 정수 픽셀에 놓습니다.
///
/// 양 끝에 점을 놓고 가운데의 점은 너비의 두 배마다 놓습니다. 남거나 모자란 픽셀은 첫 간격과 마지막
/// 간격에서 맞춥니다.
fn square_dots(length: i32, width: i32) -> Vec<[f64; 2]> {
    let period = 2 * width;
    if length < period {
        return vec![[0.0, f64::from(width.min(length))]];
    }
    let left_over = |count: i32| length + width - period * count;
    let fewer = (length + width) / period;
    // 3픽셀짜리 점에서 세 픽셀이 남으면 양 끝의 점이 한 픽셀씩 길어진다.
    let is_split = width == 3 && left_over(fewer) == 3;
    let needs_more = left_over(fewer + 1).abs() <= left_over(fewer).abs();
    let count = fewer.max(1) + i32::from(needs_more && !is_split);
    let count = count.max(2);
    let extra = i32::from(is_split);
    let shift = if is_split {
        1
    } else {
        left_over(count).signum()
    };
    let mark = |from: i32, to: i32| [f64::from(from), f64::from(to)];
    let mut marks = vec![mark(0, width + extra)];
    marks.extend((1..count - 1).map(|index| {
        let start = period * index + shift;
        mark(start, start + width)
    }));
    marks.push(mark(length - width - extra, length));
    marks
}

/// 테두리의 가운데를 도는 닫힌 선입니다. 왼쪽 위 곡선이 끝나는 자리에서 시계 방향으로 돕니다.
#[derive(Clone, Debug)]
pub(super) struct Track {
    points: Vec<[f64; 2]>,
    /// 시작에서 각 점까지의 길이
    lengths: Vec<f64>,
    /// 곧은 네 변이 시작하는 점의 번호
    edges: Vec<usize>,
}

impl Track {
    pub(super) fn new(shape: Rounded) -> Self {
        let ([left, top], [right, bottom]) = (shape.from, shape.to);
        let [top_left, top_right, bottom_right, bottom_left] = shape.radii;
        let mut points = vec![[left + top_left[0], top]];
        let mut edges = Vec::with_capacity(4);
        let mut turn = |from: [f64; 2], corner: [f64; 2], to: [f64; 2]| {
            if points.last() != Some(&from) {
                edges.push(points.len() - 1);
                points.push(from);
            }
            if from != to {
                flatten([from, corner, to], [0.0, 1.0], [from, to], &mut points);
            }
        };
        turn(
            [right - top_right[0], top],
            [right, top],
            [right, top + top_right[1]],
        );
        turn(
            [right, bottom - bottom_right[1]],
            [right, bottom],
            [right - bottom_right[0], bottom],
        );
        turn(
            [left + bottom_left[0], bottom],
            [left, bottom],
            [left, bottom - bottom_left[1]],
        );
        turn(
            [left, top + top_left[1]],
            [left, top],
            [left + top_left[0], top],
        );
        let mut length = 0.0;
        let mut lengths = vec![0.0];
        for pair in points.windows(2) {
            length += (pair[1][0] - pair[0][0]).hypot(pair[1][1] - pair[0][1]);
            lengths.push(length);
        }
        Self {
            points,
            lengths,
            edges,
        }
    }

    /// 곧은 변이 시작하고 끝나는 자리입니다.
    fn edge_ends(&self) -> impl Iterator<Item = Cut> {
        self.edges.iter().flat_map(|&edge| {
            let (from, to) = (self.points[edge], self.points[edge + 1]);
            let direction = [to[0] - from[0], to[1] - from[1]];
            [from, to].map(|at| Cut { at, direction })
        })
    }

    /// 세로로 곧은 변에서 양쪽으로 `reach`만큼 떨어진 자리입니다.
    fn edge_sides(&self, reach: f64) -> impl Iterator<Item = f64> {
        let vertical = self.edges.iter().filter(|edge| {
            let (from, to) = (self.points[**edge], self.points[**edge + 1]);
            from[0] == to[0]
        });
        vertical.flat_map(move |edge| {
            let x = self.points[*edge][0];
            [x - reach, x + reach]
        })
    }

    /// 점에서 `reach`보다 가까운 곧은 변마다, 수직으로 내린 자리까지 선을 따라 잰 길이와 점까지의
    /// 거리입니다.
    fn on_edges(&self, point: [f64; 2], reach: f64) -> impl Iterator<Item = (f64, f64)> {
        self.edges.iter().filter_map(move |&edge| {
            let (from, to) = (self.points[edge], self.points[edge + 1]);
            let length = self.lengths[edge + 1] - self.lengths[edge];
            let direction = [0, 1].map(|axis| (to[axis] - from[axis]) / length);
            let offset = [point[0] - from[0], point[1] - from[1]];
            let along = offset[0] * direction[0] + offset[1] * direction[1];
            let across = offset[0] * direction[1] - offset[1] * direction[0];
            let is_beside = (0.0..=length).contains(&along) && across.abs() <= reach;
            is_beside.then_some((self.lengths[edge] + along, across.abs()))
        })
    }

    fn length(&self) -> f64 {
        self.lengths.last().copied().unwrap_or(0.0)
    }

    fn at(&self, distance: f64) -> Cut {
        let last = self.points.len() - 1;
        let next = self.lengths.partition_point(|length| *length <= distance);
        let next = next.clamp(1, last.max(1)).min(last);
        let before = next.saturating_sub(1);
        let (from, to) = (self.points[before], self.points[next]);
        let length = self.lengths[next] - self.lengths[before];
        let part = if length > 0.0 {
            (distance - self.lengths[before]) / length
        } else {
            0.0
        };
        let direction = [to[0] - from[0], to[1] - from[1]];
        Cut {
            at: [0, 1].map(|axis| from[axis] + direction[axis] * part),
            direction,
        }
    }

    /// 점에서 가장 가까운 자리까지 선을 따라 잰 길이입니다.
    fn nearest(&self, point: [f64; 2]) -> f64 {
        let mut best = (f64::INFINITY, 0.0);
        for (pair, lengths) in self.points.windows(2).zip(self.lengths.windows(2)) {
            let direction = [pair[1][0] - pair[0][0], pair[1][1] - pair[0][1]];
            let offset = [point[0] - pair[0][0], point[1] - pair[0][1]];
            let length = lengths[1] - lengths[0];
            let along = (offset[0] * direction[0] + offset[1] * direction[1]) / length;
            let along = along.clamp(0.0, length);
            let apart = [0, 1].map(|axis| offset[axis] - direction[axis] * along / length);
            let distance = apart[0] * apart[0] + apart[1] * apart[1];
            if distance < best.0 {
                best = (distance, lengths[0] + along);
            }
        }
        best.1
    }
}

/// 모서리의 곡선을 직선으로 나눕니다. Chrome이 길이를 재는 방법대로 가운데 점이 0.5픽셀 넘게 벗어나면
/// 반으로 나눕니다. 길이가 달라지면 점선의 간격도 달라집니다.
fn flatten(
    curve: [[f64; 2]; 3],
    [from, to]: [f64; 2],
    ends: [[f64; 2]; 2],
    points: &mut Vec<[f64; 2]>,
) {
    let middle = (from + to) / 2.0;
    let (left, right) = (1.0 - middle, middle);
    let weights = [
        left * left,
        std::f64::consts::SQRT_2 * left * right,
        right * right,
    ];
    let sum: f64 = weights.iter().sum();
    let point = [0, 1].map(|axis| {
        let terms = weights.iter().zip(curve);
        terms
            .map(|(weight, point)| weight * point[axis])
            .sum::<f64>()
            / sum
    });
    let is_curved = (0..2).any(|axis| {
        let straight = (ends[0][axis] + ends[1][axis]) / 2.0;
        (point[axis] - straight).abs() > 0.5
    });
    if is_curved {
        flatten(curve, [from, middle], [ends[0], point], points);
        flatten(curve, [middle, to], [point, ends[1]], points);
    } else {
        points.push(ends[1]);
    }
}

#[cfg(test)]
#[path = "dashes_tests.rs"]
mod tests;
