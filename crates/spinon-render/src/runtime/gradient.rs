use super::{RuntimeRenderError, RuntimeSrgbColor};

/// 기준 길이의 비율과 CSS 길이를 더한 값입니다. `calc(50% - 4px)`은 0.5와 -4입니다.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuntimeLength {
    pub part: f32,
    pub css_px: f32,
}

impl RuntimeLength {
    /// `scale`은 CSS 1px이 차지하는 픽셀 수이고 결과의 단위는 기기의 픽셀입니다.
    pub(super) fn resolve(self, basis_px: f64, scale: f64) -> f64 {
        f64::from(self.part) * basis_px + f64::from(self.css_px) * scale
    }

    fn is_finite(self) -> bool {
        self.part.is_finite() && self.css_px.is_finite()
    }
}

/// 직선 그러데이션이 나아가는 방향입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RuntimeGradientDirection {
    /// 위에서 시계 방향으로 잰 각도(도)
    Degrees(f32),
    /// 모서리. 오른쪽인지와 아래쪽인지를 차례로 놓는다.
    Corner([bool; 2]),
}

/// 원형 그러데이션의 크기입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RuntimeRadialSize {
    Side {
        is_farthest: bool,
    },
    Corner {
        is_farthest: bool,
    },
    /// 가로와 세로 반지름
    Lengths([RuntimeLength; 2]),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RuntimeGradientShape {
    Linear(RuntimeGradientDirection),
    Radial {
        is_circle: bool,
        size: RuntimeRadialSize,
        center: [RuntimeLength; 2],
    },
    Conic {
        from_degrees: f32,
        center: [RuntimeLength; 2],
    },
}

/// 색이 놓인 자리입니다. 색이 없으면 두 색의 가운데 색이 놓일 자리만 정합니다.
#[derive(Clone, Debug, PartialEq)]
pub struct RuntimeGradientStop {
    pub color: Option<RuntimeSrgbColor>,
    pub position: Option<RuntimeLength>,
    /// 다음 색까지 고르게 나눈 자리의 색. 다른 색 공간에서 섞을 때만 있다.
    pub between: Vec<(f32, RuntimeSrgbColor)>,
}

/// CSS 그러데이션입니다. 색은 불투명도를 곱한 sRGB에서 섞습니다.
#[derive(Clone, Debug, PartialEq)]
pub struct RuntimeGradient {
    shape: RuntimeGradientShape,
    stops: Vec<RuntimeGradientStop>,
    repeats: bool,
}

impl RuntimeGradient {
    pub fn new(
        shape: RuntimeGradientShape,
        stops: Vec<RuntimeGradientStop>,
        repeats: bool,
    ) -> Result<Self, RuntimeRenderError> {
        let are_finite =
            |lengths: [RuntimeLength; 2]| lengths.into_iter().all(RuntimeLength::is_finite);
        let has_shape = match shape {
            RuntimeGradientShape::Linear(RuntimeGradientDirection::Corner(_)) => true,
            RuntimeGradientShape::Linear(RuntimeGradientDirection::Degrees(degrees)) => {
                degrees.is_finite()
            }
            RuntimeGradientShape::Radial {
                size: RuntimeRadialSize::Lengths(radii),
                center,
                ..
            } => are_finite(radii) && are_finite(center),
            RuntimeGradientShape::Radial { center, .. } => are_finite(center),
            RuntimeGradientShape::Conic {
                from_degrees,
                center,
            } => from_degrees.is_finite() && are_finite(center),
        };
        let mut positions = stops.iter().filter_map(|stop| stop.position);
        let is_finite = has_shape && positions.all(RuntimeLength::is_finite);
        let has_ends = [stops.first(), stops.last()]
            .iter()
            .all(|stop| stop.is_some_and(|stop| stop.color.is_some()));
        let hints = stops.windows(2);
        let mut hints = hints.map(|pair| pair[0].color.is_none() && pair[1].color.is_none());
        if !is_finite || !has_ends || hints.any(|is_repeated| is_repeated) {
            return Err(RuntimeRenderError::InvalidGradient);
        }
        Ok(Self {
            shape,
            stops,
            repeats,
        })
    }

    pub(super) fn solid(color: RuntimeSrgbColor) -> Self {
        let stop = RuntimeGradientStop {
            color: Some(color),
            position: None,
            between: Vec::new(),
        };
        Self {
            shape: RuntimeGradientShape::Linear(RuntimeGradientDirection::Degrees(180.0)),
            stops: vec![stop.clone(), stop],
            repeats: false,
        }
    }

    /// 크기가 `size`인 그림에 놓은 그러데이션입니다. 단위는 기기의 픽셀입니다.
    pub(super) fn place(&self, size: [f64; 2], scale: f64) -> RuntimePlacedGradient {
        let (field, length) = match self.shape {
            RuntimeGradientShape::Linear(direction) => linear_field(direction, size),
            RuntimeGradientShape::Radial {
                is_circle,
                size: extent,
                center,
            } => {
                let center = [0, 1].map(|axis| center[axis].resolve(size[axis], scale));
                let mut radii = radii(extent, is_circle, center, size, scale);
                if radii.contains(&0.0) {
                    // Chrome은 한 축의 반지름만 없어도 px로 적은 색을 모두 시작에 모은다.
                    radii = [0.0; 2];
                }
                let [across, down] = radii.map(|radius| 1.0 / radius);
                (
                    RuntimeGradientField::Radial([center[0], center[1], across, down]),
                    radii[0],
                )
            }
            RuntimeGradientShape::Conic {
                from_degrees,
                center,
            } => {
                let [x, y] = [0, 1].map(|axis| center[axis].resolve(size[axis], scale));
                let from = f64::from(from_degrees) / 360.0;
                (
                    RuntimeGradientField::Conic([x, y, from.rem_euclid(1.0)]),
                    0.0,
                )
            }
        };
        let mut placed = RuntimePlacedGradient {
            field,
            stops: placed_stops(&self.stops, length, scale, premultiplied),
            repeats: self.repeats,
        };
        let (Some(first), Some(last)) = (placed.stops.first(), placed.stops.last()) else {
            return placed;
        };
        // 반지름이 없는 원에서는 모든 점이 끝보다 멀리 있다. 되풀이하면 색을 모두 섞은 것처럼 보인다.
        let is_narrow = last.0 - first.0 <= f64::from(f32::EPSILON);
        let has_no_radius = matches!(field, RuntimeGradientField::Radial([_, _, across, down])
            if !across.is_finite() || !down.is_finite());
        let solid = match self.repeats {
            true if is_narrow => last.1,
            true if has_no_radius => average(&placed_stops(&self.stops, length, scale, straight)),
            false if has_no_radius => last.1,
            false if is_narrow && matches!(field, RuntimeGradientField::Linear(_)) => {
                // Chrome은 색이 모두 그림 밖의 한 자리에 모이면 그림의 끝으로 당긴다.
                for stop in &mut placed.stops {
                    stop.0 = stop.0.clamp(0.0, 1.0 - 1e-5);
                }
                return placed;
            }
            _ => return placed,
        };
        RuntimePlacedGradient {
            field: RuntimeGradientField::Linear([0.0; 3]),
            stops: vec![(0.0, solid)],
            repeats: false,
        }
    }
}

/// 계산하면서 생긴 오차로 경계의 다른 쪽에 놓이지 않게 하는 차이입니다.
const TIE: f64 = 1e-6;

/// 한 점이 그러데이션의 어디에 놓이는지 구하는 식입니다. 점은 그림의 왼쪽 위에서 잽니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RuntimeGradientField {
    /// 가로와 세로의 기울기, 원점의 값
    Linear([f64; 3]),
    /// 중심, 가로와 세로 반지름의 역수
    Radial([f64; 4]),
    /// 중심, 위에서 시계 방향으로 잰 시작 자리의 비율
    Conic([f64; 3]),
}

impl RuntimeGradientField {
    fn at(self, [x, y]: [f64; 2]) -> f64 {
        match self {
            Self::Linear([across, down, start]) => across * x + down * y + start,
            Self::Radial([left, top, across, down]) => {
                ((x - left) * across).hypot((y - top) * down)
            }
            Self::Conic([left, top, from]) => {
                let turn = (x - left).atan2(top - y) / std::f64::consts::TAU;
                // 시작하는 각도에 정확히 놓인 점은 Chrome처럼 한 바퀴를 돈 끝으로 본다.
                let part = (turn - from).rem_euclid(1.0);
                if part < TIE { part + 1.0 } else { part }
            }
        }
    }
}

/// 크기를 정한 그림에 놓은 그러데이션입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct RuntimePlacedGradient {
    pub field: RuntimeGradientField,
    /// 시작에서 끝까지의 비율과, 불투명도를 곱한 색. 비율은 줄어들지 않는다.
    pub stops: Vec<(f64, [f64; 4])>,
    pub repeats: bool,
}

impl RuntimePlacedGradient {
    /// 그림을 `by`배로 키웁니다.
    pub(super) fn scaled(self, by: f64) -> Self {
        let field = match self.field {
            RuntimeGradientField::Linear([across, down, start]) => {
                RuntimeGradientField::Linear([across / by, down / by, start])
            }
            RuntimeGradientField::Radial([x, y, across, down]) => {
                RuntimeGradientField::Radial([x * by, y * by, across / by, down / by])
            }
            RuntimeGradientField::Conic([x, y, from]) => {
                RuntimeGradientField::Conic([x * by, y * by, from])
            }
        };
        Self { field, ..self }
    }

    /// 한 점의 색입니다. 불투명도를 곱한 빨강, 초록, 파랑과 불투명도를 차례로 놓습니다.
    pub fn color_at(&self, point: [f64; 2]) -> [f64; 4] {
        let (Some(first), Some(last)) = (self.stops.first(), self.stops.last()) else {
            return [0.0; 4];
        };
        let mut at = self.field.at(point);
        if self.repeats {
            let span = last.0 - first.0;
            let part = (at - first.0).rem_euclid(span);
            at = first.0 + if span - part < TIE { 0.0 } else { part };
        }
        if at >= last.0 {
            return last.1;
        }
        let next = self.stops.partition_point(|(offset, _)| *offset <= at);
        if next == 0 {
            return first.1;
        }
        let ((from, before), (to, after)) = (self.stops[next - 1], self.stops[next]);
        let part = (at - from) / (to - from);
        [0, 1, 2, 3].map(|channel| before[channel] + (after[channel] - before[channel]) * part)
    }
}

fn linear_field(
    direction: RuntimeGradientDirection,
    [width, height]: [f64; 2],
) -> (RuntimeGradientField, f64) {
    // 오른쪽과 아래로 향하는 방향
    let [across, down] = match direction {
        RuntimeGradientDirection::Degrees(degrees) => {
            // 직각은 오차 없이 축과 나란해야 한다.
            let turn = f64::from(degrees).rem_euclid(360.0);
            match turn {
                0.0 => [0.0, -1.0],
                90.0 => [1.0, 0.0],
                180.0 => [0.0, 1.0],
                270.0 => [-1.0, 0.0],
                _ => {
                    let (sine, cosine) = turn.to_radians().sin_cos();
                    [sine, -cosine]
                }
            }
        }
        // 가운데 색이 다른 두 모서리를 지나도록 기울인다.
        RuntimeGradientDirection::Corner(ends) => {
            let sign = ends.map(|is_far| if is_far { 1.0 } else { -1.0 });
            let length = height.hypot(width);
            [sign[0] * height / length, sign[1] * width / length]
        }
    };
    let length = across.abs() * width + down.abs() * height;
    let start = 0.5 - (across * width + down * height) / (2.0 * length);
    let field = [across / length, down / length, start];
    (RuntimeGradientField::Linear(field), length)
}

fn radii(
    size: RuntimeRadialSize,
    is_circle: bool,
    center: [f64; 2],
    area: [f64; 2],
    scale: f64,
) -> [f64; 2] {
    let pick = |a: f64, b: f64, is_farthest| match is_farthest {
        true => a.max(b),
        false => a.min(b),
    };
    let sides = |is_farthest| {
        [0, 1].map(|axis| {
            let far = (center[axis] - area[axis]).abs();
            pick(center[axis].abs(), far, is_farthest)
        })
    };
    match size {
        RuntimeRadialSize::Lengths(radii) => {
            [0, 1].map(|axis| radii[axis].resolve(area[axis], scale).max(0.0))
        }
        RuntimeRadialSize::Side { is_farthest } => {
            let [across, down] = sides(is_farthest);
            match is_circle {
                true => [pick(across, down, is_farthest); 2],
                false => [across, down],
            }
        }
        RuntimeRadialSize::Corner { is_farthest } => {
            // 가까운 모서리는 두 축에서 모두 가까운 변에 있고 먼 모서리는 먼 변에 있다.
            let corner = sides(is_farthest);
            if is_circle {
                return [corner[0].hypot(corner[1]); 2];
            }
            // 타원은 변에 맞춘 타원과 모양이 같고 모서리를 지난다.
            corner.map(|side| side * std::f64::consts::SQRT_2)
        }
    }
}

/// 자리를 정하지 않은 색을 고르게 나누고 순서가 뒤바뀐 자리를 바로잡습니다.
///
/// `channels`는 색을 섞을 값으로 바꿉니다.
fn placed_stops(
    stops: &[RuntimeGradientStop],
    length: f64,
    scale: f64,
    channels: fn(RuntimeSrgbColor) -> [f64; 4],
) -> Vec<(f64, [f64; 4])> {
    let last = stops.len().saturating_sub(1);
    let mut largest = f64::NEG_INFINITY;
    let mut offsets: Vec<Option<f64>> = Vec::with_capacity(stops.len());
    for (index, stop) in stops.iter().enumerate() {
        let offset = match stop.position {
            Some(position) => {
                let css_px = f64::from(position.css_px) * scale;
                Some(match length > 0.0 {
                    true => f64::from(position.part) + css_px / length,
                    // 길이가 없으면 px가 들어 있는 자리는 모두 시작이다.
                    false if css_px != 0.0 => 0.0,
                    false => f64::from(position.part),
                })
            }
            None if index == 0 => Some(0.0),
            None if index == last => Some(1.0),
            None => None,
        };
        largest = largest.max(offset.unwrap_or(largest));
        offsets.push(offset.map(|_| largest));
    }
    let mut known = 0;
    for index in 1..offsets.len() {
        let (Some(from), Some(to)) = (offsets[known], offsets[index]) else {
            continue;
        };
        let count = (index - known) as f64;
        for (step, offset) in offsets[known + 1..index].iter_mut().enumerate() {
            *offset = Some(from + (to - from) * (step + 1) as f64 / count);
        }
        known = index;
    }
    let offsets: Vec<f64> = offsets.into_iter().map(Option::unwrap_or_default).collect();
    let mut placed = Vec::with_capacity(stops.len());
    for (index, stop) in stops.iter().enumerate() {
        let Some(color) = stop.color else {
            continue;
        };
        placed.push((offsets[index], channels(color)));
        // 가운데 자리를 정한 곳 다음에는 언제나 색이 있다.
        let hint = stops.get(index + 1).filter(|next| next.color.is_none());
        let next = index + 1 + usize::from(hint.is_some());
        let Some(end) = stops.get(next).and_then(|stop| stop.color) else {
            continue;
        };
        let mut colors = vec![(0.0, channels(color))];
        let inner = stop.between.iter();
        colors.extend(inner.map(|(share, color)| (f64::from(*share), channels(*color))));
        colors.push((1.0, channels(end)));
        let between = Between { colors };
        let (from, to) = (offsets[index], offsets[next]);
        match hint {
            Some(_) => between.add_hint(&mut placed, [from, offsets[index + 1], to]),
            None => between.add(&mut placed, [from, to], [0.0, 1.0]),
        }
    }
    placed
}

/// 처음부터 끝까지의 색을 자리의 너비만큼 섞고 불투명도를 곱한 색입니다. Chrome은 이때만 불투명도를 곱하기
/// 전의 색을 섞습니다.
fn average(stops: &[(f64, [f64; 4])]) -> [f64; 4] {
    let mut sum = [0.0; 4];
    let mut total = 0.0;
    for pair in stops.windows(2) {
        let ((from, before), (to, after)) = (pair[0], pair[1]);
        total += to - from;
        for (channel, sum) in sum.iter_mut().enumerate() {
            *sum += (to - from) * (before[channel] + after[channel]) / 2.0;
        }
    }
    let [red, green, blue, alpha] = sum.map(|channel| channel / total);
    [red * alpha, green * alpha, blue * alpha, alpha]
}

fn straight(color: RuntimeSrgbColor) -> [f64; 4] {
    [color.red(), color.green(), color.blue(), color.alpha()].map(f64::from)
}

fn premultiplied(color: RuntimeSrgbColor) -> [f64; 4] {
    let [red, green, blue, alpha] = straight(color);
    [red * alpha, green * alpha, blue * alpha, alpha]
}

/// 이웃한 두 색 사이를 나눈 비율과 색입니다. 양 끝의 색도 들어 있습니다.
struct Between {
    colors: Vec<(f64, [f64; 4])>,
}

impl Between {
    /// 앞의 색에서 뒤의 색으로 `weight`만큼 나아간 색입니다.
    fn at(&self, weight: f64) -> [f64; 4] {
        let next = self.colors.partition_point(|(share, _)| *share <= weight);
        let next = next.clamp(1, self.colors.len() - 1);
        let ((from, before), (to, after)) = (self.colors[next - 1], self.colors[next]);
        let part = ((weight - from) / (to - from)).clamp(0.0, 1.0);
        [0, 1, 2, 3].map(|channel| before[channel] + (after[channel] - before[channel]) * part)
    }

    /// `weights` 사이에 있는 색을 `offsets` 사이에 놓습니다. 양 끝의 색은 넣지 않습니다.
    fn add(&self, placed: &mut Vec<(f64, [f64; 4])>, [from, to]: [f64; 2], [start, end]: [f64; 2]) {
        let is_inside = |(share, _): &&(f64, _)| start < *share && *share < end;
        let inner = self.colors.iter().filter(is_inside);
        let offset = |share: f64| from + (to - from) * (share - start) / (end - start);
        placed.extend(inner.map(|(share, color)| (offset(*share), *color)));
    }

    /// 가운데 색의 자리를 정한 곳을 Chrome처럼 색 아홉 개로 바꿉니다.
    fn add_hint(&self, placed: &mut Vec<(f64, [f64; 4])>, [from, middle, to]: [f64; 3]) {
        let (left, right) = (middle - from, to - middle);
        let is_same = |a: f64, b: f64| (a - b).abs() < f64::from(f32::EPSILON);
        if is_same(left, right) {
            self.add(placed, [from, to], [0.0, 1.0]);
            return;
        }
        if is_same(left, 0.0) || is_same(right, 0.0) {
            placed.push((middle, self.at(if is_same(left, 0.0) { 1.0 } else { 0.0 })));
            return;
        }
        let thirteenths = |start: f64, length: f64, first: u32| {
            (first..first + 7).map(move |step| start + length * f64::from(step) / 13.0)
        };
        let thirds = |start: f64, length: f64| [1.0, 2.0].map(|step| start + length * step / 3.0);
        let offsets: Vec<f64> = if left > right {
            thirteenths(from, left, 7)
                .chain(thirds(middle, right))
                .collect()
        } else {
            thirds(from, left)
                .into_iter()
                .chain(thirteenths(middle, right, 0))
                .collect()
        };
        let total = left + right;
        let power = 0.5_f64.ln() / (left / total).ln();
        let mut before = (from, 0.0);
        for offset in offsets {
            let weight = ((offset - from) / total).powf(power);
            self.add(placed, [before.0, offset], [before.1, weight]);
            placed.push((offset, self.at(weight)));
            before = (offset, weight);
        }
        self.add(placed, [before.0, to], [before.1, 1.0]);
    }
}
