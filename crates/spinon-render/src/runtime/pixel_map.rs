use super::{rounded::Rounded, snap_to_pixel};

/// 픽셀에 맞춘 자리 `[x, y]`를 `[a * x + c * y + e, b * x + d * y + f]`로 옮기는 변환입니다. 단위는 기기의 픽셀입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RuntimePixelMap {
    /// `[a, b, c, d]`
    matrix: [f64; 4],
    /// `[e, f]`
    shift: [f64; 2],
}

const IDENTITY: [f64; 4] = [1.0, 0.0, 0.0, 1.0];

impl Default for RuntimePixelMap {
    /// 아무것도 옮기지 않는 변환입니다.
    fn default() -> Self {
        Self::moved([0.0; 2])
    }
}

impl RuntimePixelMap {
    pub(super) const fn moved(shift: [f64; 2]) -> Self {
        Self {
            matrix: IDENTITY,
            shift,
        }
    }

    pub(super) fn new(matrix: [f64; 4], shift: [f64; 2]) -> Self {
        // 돌렸다가 되돌린 변환에 남은 계산 오차를 없앤다.
        const SLACK: f64 = 1.0 / (1u64 << 40) as f64;
        let whole = |by: f64| (by - by.round()).abs() < SLACK;
        let [a, b, c, d] = matrix.map(|by| if whole(by) { by.round() } else { by });
        let is_even = (a - d).abs() < SLACK;
        Self {
            matrix: [a, b, c, if is_even { a } else { d }],
            shift,
        }
    }

    /// `origin`을 그대로 두고 키운 다음 `by`만큼 옮깁니다.
    #[cfg(test)]
    pub(super) fn scaled_at(origin: [f64; 2], scale: f64, by: [f64; 2]) -> Self {
        let shift = [0, 1].map(|axis| origin[axis] * (1.0 - scale) + by[axis]);
        Self::new([scale, 0.0, 0.0, scale], shift)
    }

    /// `inner`로 옮긴 다음 이 변환으로 옮깁니다.
    pub(super) fn after(self, inner: Self) -> Self {
        let [a, b, c, d] = self.matrix;
        let [x, y, z, w] = inner.matrix;
        let matrix = [a * x + c * y, b * x + d * y, a * z + c * w, b * z + d * w];
        Self::new(matrix, self.point(inner.shift))
    }

    /// `point`가 가장 가까운 픽셀에 놓이도록 조금 더 옮긴 변환입니다. 돌리거나 기울였으면 그대로 둡니다.
    pub(super) fn snapped_at(self, point: [f64; 2]) -> Self {
        if !self.is_upright() {
            return self;
        }
        let at = self.point(point);
        let shift =
            [0, 1].map(|axis| self.shift[axis] + f64::from(snap_to_pixel(at[axis])) - at[axis]);
        Self { shift, ..self }
    }

    /// 크기를 바꾸지 않고 정수 픽셀만큼 옮기기만 하면 그 거리입니다.
    pub(super) fn whole_shift(self) -> Option<[i32; 2]> {
        const SLACK: f64 = 1.0 / 1024.0;
        let is_whole = |px: f64| (px - px.round()).abs() < SLACK;
        (self.only_moves() && self.shift.into_iter().all(is_whole))
            .then(|| self.shift.map(|px| px.round() as i32))
    }

    pub(super) fn only_moves(self) -> bool {
        self.matrix == IDENTITY
    }

    /// 옮기거나 고르게 키우기만 하는지 여부입니다. 아니면 돌리거나 기울이거나 뒤집은 것입니다.
    pub fn is_upright(self) -> bool {
        let [a, b, c, d] = self.matrix;
        b == 0.0 && c == 0.0 && a == d && a >= 0.0
    }

    /// 가로와 세로 방향이 화면의 가로나 세로에 그대로 놓이는지 여부입니다. 뒤집거나 90도의 배수로 돌려도 그렇습니다.
    pub fn keeps_axes(self) -> bool {
        let [a, b, c, d] = self.matrix;
        b == 0.0 && c == 0.0 || a == 0.0 && d == 0.0
    }

    /// 자리 `[x, y]`가 화면에서 가장 가까운 픽셀에 놓이도록 `x`를 옮깁니다. `keeps_axes`인 변환에만 씁니다.
    pub fn snapped_column(self, [x, y]: [f64; 2]) -> f64 {
        let near = self.point([x, y]).map(|px| f64::from(snap_to_pixel(px)));
        self.inverse_point(near).map_or(x, |[x, _]| x)
    }

    /// 길이가 커지는 비율입니다. 가로와 세로가 다르면 넓이가 커지는 비율의 제곱근입니다.
    pub fn scale(self) -> f64 {
        let [a, b, c, d] = self.matrix;
        match self.is_upright() {
            true => a,
            false => (a * d - b * c).abs().sqrt(),
        }
    }

    /// 먼저 `scale`만큼 고르게 키운 다음에 적용할 변환입니다. 넓이가 0이면 없습니다.
    pub fn turn(self) -> Option<Self> {
        let scale = self.scale();
        let matrix = self.matrix.map(|by| by / scale);
        (scale > 1e-6).then(|| Self::new(matrix, self.shift))
    }

    /// 돌리거나 기울였으면, 글자의 윤곽선을 `scale`만큼 키운 다음에 적용할 `[a, b, c, d]`입니다.
    pub fn glyph_turn(self) -> Option<[f32; 4]> {
        let turn = self.turn().filter(|_| !self.is_upright())?;
        Some(turn.matrix.map(|by| by as f32))
    }

    /// 크기가 같은 변환보다 왼쪽과 위로 더 옮긴 정수 거리입니다.
    pub(super) fn shift_from(self, other: Self) -> [i32; 2] {
        [0, 1].map(|axis| (other.shift[axis] - self.shift[axis]).round() as i32)
    }

    /// 변환한 다음에 `by`만큼 더 옮깁니다.
    pub(super) fn then_moved(self, by: [f64; 2]) -> Self {
        let shift = [0, 1].map(|axis| self.shift[axis] + by[axis]);
        Self { shift, ..self }
    }

    pub fn point(self, [x, y]: [f64; 2]) -> [f64; 2] {
        let [a, b, c, d] = self.matrix;
        [a * x + c * y + self.shift[0], b * x + d * y + self.shift[1]]
    }

    /// 화면의 자리를 변환하기 전의 자리로 되돌리는 변환입니다. 넓이가 0이면 없습니다.
    pub fn back(self) -> Option<Self> {
        if self.scale() <= 1e-6 {
            return None;
        }
        let [a, b, c, d] = self.matrix;
        let area = a * d - b * c;
        let back = Self {
            matrix: [d / area, -b / area, -c / area, a / area],
            shift: [0.0; 2],
        };
        let shift = back.point(self.shift).map(|px| -px);
        Some(Self { shift, ..back })
    }

    /// 화면의 자리를 변환하기 전의 자리로 되돌립니다. 넓이가 0이면 없습니다.
    pub fn inverse_point(self, point: [f64; 2]) -> Option<[f64; 2]> {
        self.back().map(|back| back.point(point))
    }

    /// `axis`로 잰 자리가 화면에서 오른쪽과 아래로 1픽셀 갈 때마다 바뀌는 거리입니다.
    pub(super) fn slope(self, axis: usize) -> [f64; 2] {
        [self.matrix[axis], self.matrix[axis + 2]]
    }

    /// `[a, b, c, d, e, f]`
    pub fn values(self) -> [f64; 6] {
        let ([a, b, c, d], [e, f]) = (self.matrix, self.shift);
        [a, b, c, d, e, f]
    }

    /// 옮긴 사각형의 왼쪽, 위, 오른쪽, 아래 끝입니다. 돌리거나 기울였으면 네 귀퉁이를 담는 가장 작은 사각형입니다.
    pub fn edges(self, [left, top, right, bottom]: [f64; 4]) -> [f64; 4] {
        let ends = [[left, top], [right, top], [right, bottom], [left, bottom]];
        let ends = ends.map(|end| self.point(end));
        let ends = |axis: usize| ends.map(|end| end[axis]);
        let least = |axis| ends(axis).into_iter().fold(f64::INFINITY, f64::min);
        let most = |axis| ends(axis).into_iter().fold(f64::NEG_INFINITY, f64::max);
        [least(0), least(1), most(0), most(1)]
    }

    /// 픽셀에 맞춘 둥근 상자를 옮긴 모양입니다. `radii`의 단위도 기기의 픽셀입니다. 돌리거나 기울이지 않은 변환에만 씁니다.
    pub(super) fn rounded(self, edges: [i32; 4], radii: [[f64; 2]; 4]) -> Rounded {
        self.shape(Rounded::of(edges, radii))
    }

    pub(super) fn shape(self, shape: Rounded) -> Rounded {
        Rounded {
            from: self.point(shape.from),
            to: self.point(shape.to),
            radii: shape.radii.map(|radius| radius.map(|px| px * self.scale())),
        }
    }
}

#[cfg(test)]
#[path = "pixel_map_tests.rs"]
mod tests;
