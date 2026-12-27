use style::values::{
    computed::{Angle, Length, LengthPercentage, transform::TransformOperation},
    generics::transform::{
        GenericRotate as Rotate, GenericScale as Scale, GenericTransformOperation as Operation,
        GenericTranslate as Translate,
    },
};

/// 화면에 비친 변환입니다. 테두리 상자의 왼쪽 위에서 잰 자리 `[x, y]`를
/// `[a * x + c * y + e, b * x + d * y + f]`로 옮깁니다. 단위는 CSS px입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CssPlaneTransform {
    /// `[a, b, c, d]`
    pub matrix: [f64; 4],
    /// `[e, f]`
    pub shift: [f64; 2],
}

/// 줄마다 가로, 세로, 앞뒤의 차례로 놓은 3차원 행렬입니다.
type Matrix = [[f64; 3]; 3];

const IDENTITY: Matrix = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

#[derive(Clone, Debug, PartialEq)]
enum Step {
    /// 가로와 세로, 앞뒤로 옮기는 거리
    Translate([LengthPercentage; 2], f64),
    Linear(Matrix),
}

/// 기본 HTML 상자의 `transform`과 `translate`, `rotate`, `scale`입니다. 원근은 없습니다.
/// 레이아웃 전에는 백분율의 기준을 알 수 없으므로 계산식을 그대로 둡니다.
#[derive(Clone, Debug, PartialEq)]
pub struct ComputedTransform {
    /// 바깥에서 안으로 적용하는 순서로 놓습니다. `will-change`로 자리만 잡아 두면 비어 있습니다.
    steps: Vec<Step>,
    origin: [LengthPercentage; 2],
    /// 화면 앞뒤로 잰 원점
    depth: f64,
    /// `will-change:transform`처럼 곧 바뀐다고 알린 상자인지 여부
    pub is_promoted: bool,
}

impl ComputedTransform {
    /// 원근처럼 그릴 수 없는 것이 있으면 그 속성의 이름을 돌려줍니다.
    pub(crate) fn new(
        translate: &Translate<LengthPercentage, Length>,
        rotate: &Rotate<f32, Angle>,
        scale: &Scale<f32>,
        operations: &[TransformOperation],
        (origin, depth): ([LengthPercentage; 2], Length),
        is_promoted: bool,
    ) -> Result<Self, &'static str> {
        let mut steps = Vec::new();
        if let Translate::Translate(x, y, z) = translate {
            steps.push(Step::Translate([x.clone(), y.clone()], px(*z)));
        }
        match rotate {
            Rotate::None => {}
            Rotate::Rotate(angle) => steps.push(turn([0.0, 0.0, 1.0], angle)),
            Rotate::Rotate3D(x, y, z, angle) => steps.push(turn([*x, *y, *z], angle)),
        }
        if let Scale::Scale(x, y, z) = scale {
            steps.push(grow([*x, *y, *z]));
        }
        for operation in operations {
            steps.extend(steps_of(operation).ok_or("transform")?);
        }
        Ok(Self {
            steps,
            origin,
            depth: px(depth),
            is_promoted,
        })
    }

    /// 테두리 상자의 너비와 높이에서 변환을 구합니다.
    pub fn resolve_css_px(&self, size: [f32; 2]) -> Option<CssPlaneTransform> {
        let resolved = |lengths: &[LengthPercentage; 2], z: f64| {
            let [x, y] = [0, 1].map(|axis| px(lengths[axis].resolve(Length::new(size[axis]))));
            [x, y, z]
        };
        let (mut matrix, mut shift) = (IDENTITY, [0.0; 3]);
        for step in &self.steps {
            match step {
                Step::Translate(lengths, z) => {
                    let by = applied(&matrix, resolved(lengths, *z));
                    shift = [0, 1, 2].map(|axis| shift[axis] + by[axis]);
                }
                Step::Linear(by) => matrix = product(&matrix, by),
            }
        }
        let origin = resolved(&self.origin, self.depth);
        let moved = applied(&matrix, origin);
        let shift = [0, 1].map(|axis| shift[axis] + origin[axis] - moved[axis]);
        let matrix = [matrix[0][0], matrix[1][0], matrix[0][1], matrix[1][1]];
        let is_finite = matrix.into_iter().chain(shift).all(f64::is_finite);
        is_finite.then_some(CssPlaneTransform { matrix, shift })
    }
}

fn px(length: Length) -> f64 {
    f64::from(length.px())
}

fn applied(matrix: &Matrix, point: [f64; 3]) -> [f64; 3] {
    matrix.map(|row| row.iter().zip(point).map(|(by, at)| by * at).sum())
}

/// `inner`를 적용한 다음 `outer`를 적용하는 행렬입니다.
fn product(outer: &Matrix, inner: &Matrix) -> Matrix {
    outer.map(|row| {
        [0, 1, 2].map(|column| (0..3).map(|index| row[index] * inner[index][column]).sum())
    })
}

/// 사인과 코사인입니다. 90도의 배수에서는 오차가 없습니다.
fn sin_cos(degrees: f64) -> (f64, f64) {
    match degrees.rem_euclid(360.0) {
        0.0 => (0.0, 1.0),
        90.0 => (1.0, 0.0),
        180.0 => (0.0, -1.0),
        270.0 => (-1.0, 0.0),
        degrees => degrees.to_radians().sin_cos(),
    }
}

/// `axis`를 축으로 돌리는 변환입니다. 축의 방향이 없으면 돌리지 않습니다.
fn turn(axis: [f32; 3], angle: &Angle) -> Step {
    let axis = axis.map(f64::from);
    let length = axis.iter().map(|at| at * at).sum::<f64>().sqrt();
    if length == 0.0 || !length.is_finite() {
        return Step::Linear(IDENTITY);
    }
    let [x, y, z] = axis.map(|at| at / length);
    let (sin, cos) = sin_cos(f64::from(angle.degrees()));
    let rest = 1.0 - cos;
    Step::Linear([
        [
            cos + x * x * rest,
            x * y * rest - z * sin,
            x * z * rest + y * sin,
        ],
        [
            y * x * rest + z * sin,
            cos + y * y * rest,
            y * z * rest - x * sin,
        ],
        [
            z * x * rest - y * sin,
            z * y * rest + x * sin,
            cos + z * z * rest,
        ],
    ])
}

fn grow([x, y, z]: [f32; 3]) -> Step {
    let [x, y, z] = [x, y, z].map(f64::from);
    Step::Linear([[x, 0.0, 0.0], [0.0, y, 0.0], [0.0, 0.0, z]])
}

fn skew(x: &Angle, y: &Angle) -> Step {
    let tan = |angle: &Angle| {
        let (sin, cos) = sin_cos(f64::from(angle.degrees()));
        sin / cos
    };
    Step::Linear([[1.0, tan(x), 0.0], [tan(y), 1.0, 0.0], [0.0, 0.0, 1.0]])
}

/// 원근이 있으면 `None`입니다.
fn steps_of(operation: &TransformOperation) -> Option<Vec<Step>> {
    let zero = LengthPercentage::zero_percent;
    let still = Angle::from_degrees(0.0);
    let translate = |x: &LengthPercentage, y: &LengthPercentage, z: f64| {
        Step::Translate([x.clone(), y.clone()], z)
    };
    let by_px = |by: [f32; 3]| {
        let [x, y] = [by[0], by[1]].map(|px| LengthPercentage::new_length(Length::new(px)));
        Step::Translate([x, y], f64::from(by[2]))
    };
    let step = match operation {
        Operation::Translate(x, y) => translate(x, y, 0.0),
        Operation::Translate3D(x, y, z) => translate(x, y, px(*z)),
        Operation::TranslateX(x) => translate(x, &zero(), 0.0),
        Operation::TranslateY(y) => translate(&zero(), y, 0.0),
        Operation::TranslateZ(z) => translate(&zero(), &zero(), px(*z)),
        Operation::Scale(x, y) => grow([*x, *y, 1.0]),
        Operation::Scale3D(x, y, z) => grow([*x, *y, *z]),
        Operation::ScaleX(x) => grow([*x, 1.0, 1.0]),
        Operation::ScaleY(y) => grow([1.0, *y, 1.0]),
        Operation::ScaleZ(z) => grow([1.0, 1.0, *z]),
        Operation::Rotate(angle) | Operation::RotateZ(angle) => turn([0.0, 0.0, 1.0], angle),
        Operation::RotateX(angle) => turn([1.0, 0.0, 0.0], angle),
        Operation::RotateY(angle) => turn([0.0, 1.0, 0.0], angle),
        Operation::Rotate3D(x, y, z, angle) => turn([*x, *y, *z], angle),
        Operation::Skew(x, y) => skew(x, y),
        Operation::SkewX(x) => skew(x, &still),
        Operation::SkewY(y) => skew(&still, y),
        Operation::Matrix(it) => {
            let linear = [[it.a, it.c, 0.0], [it.b, it.d, 0.0], [0.0, 0.0, 1.0]];
            let linear = Step::Linear(linear.map(|row| row.map(f64::from)));
            return Some(vec![by_px([it.e, it.f, 0.0]), linear]);
        }
        Operation::Matrix3D(it) => {
            if [it.m14, it.m24, it.m34] != [0.0; 3] || it.m44 != 1.0 {
                return None;
            }
            let linear = [
                [it.m11, it.m21, it.m31],
                [it.m12, it.m22, it.m32],
                [it.m13, it.m23, it.m33],
            ];
            let linear = Step::Linear(linear.map(|row| row.map(f64::from)));
            return Some(vec![by_px([it.m41, it.m42, it.m43]), linear]);
        }
        _ => return None,
    };
    Some(vec![step])
}
