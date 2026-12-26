use style::values::{
    computed::{Length, LengthPercentage, transform::TransformOperation},
    generics::transform::{
        GenericRotate as Rotate, GenericScale as Scale, GenericTransformOperation as Operation,
        GenericTranslate as Translate,
    },
};

/// 축에 나란하고 가로와 세로의 비율이 같은 변환입니다. 테두리 상자의 왼쪽 위에서 잰 자리 `p`를
/// `p * scale + shift`로 옮깁니다. 단위는 CSS px입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CssAxisTransform {
    pub scale: f64,
    pub shift: [f64; 2],
}

#[derive(Clone, Debug, PartialEq)]
enum Step {
    Translate([LengthPercentage; 2]),
    Scale(f64),
}

/// 기본 HTML 상자의 `transform`과 `translate`, `scale`입니다. 옮기기와 고르게 키우기만 있습니다.
/// 레이아웃 전에는 백분율의 기준을 알 수 없으므로 계산식을 그대로 둡니다.
#[derive(Clone, Debug, PartialEq)]
pub struct ComputedTransform {
    /// 바깥에서 안으로 적용하는 순서로 놓습니다. `will-change`로 자리만 잡아 두면 비어 있습니다.
    steps: Vec<Step>,
    origin: [LengthPercentage; 2],
    /// `will-change:transform`처럼 곧 바뀐다고 알린 상자인지 여부
    pub is_promoted: bool,
}

impl ComputedTransform {
    /// 돌리거나 기울이는 변환처럼 그릴 수 없는 것이 있으면 그 속성의 이름을 돌려줍니다.
    pub(crate) fn new(
        translate: &Translate<LengthPercentage, Length>,
        rotate: &Rotate<f32, style::values::computed::Angle>,
        scale: &Scale<f32>,
        operations: &[TransformOperation],
        origin: [LengthPercentage; 2],
        is_promoted: bool,
    ) -> Result<Self, &'static str> {
        let mut steps = Vec::new();
        if let Translate::Translate(x, y, _) = translate {
            steps.push(Step::Translate([x.clone(), y.clone()]));
        }
        match rotate {
            Rotate::None => {}
            Rotate::Rotate(angle) | Rotate::Rotate3D(_, _, _, angle) if angle.degrees() == 0.0 => {}
            _ => return Err("rotate"),
        }
        if let Scale::Scale(x, y, _) = scale {
            steps.push(even_scale(*x, *y).ok_or("scale")?);
        }
        for operation in operations {
            steps.extend(steps_of(operation).ok_or("transform")?);
        }
        Ok(Self {
            steps,
            origin,
            is_promoted,
        })
    }

    /// 테두리 상자의 너비와 높이에서 변환을 구합니다.
    pub fn resolve_css_px(&self, size: [f32; 2]) -> Option<CssAxisTransform> {
        let resolved = |lengths: &[LengthPercentage; 2]| {
            [0, 1].map(|axis| f64::from(lengths[axis].resolve(Length::new(size[axis])).px()))
        };
        let (mut scale, mut shift) = (1.0, [0.0; 2]);
        for step in &self.steps {
            match step {
                Step::Translate(lengths) => {
                    let by = resolved(lengths);
                    shift = [0, 1].map(|axis| shift[axis] + scale * by[axis]);
                }
                Step::Scale(by) => scale *= by,
            }
        }
        let origin = resolved(&self.origin);
        let shift = [0, 1].map(|axis| shift[axis] + origin[axis] * (1.0 - scale));
        let is_finite = scale.is_finite() && shift.into_iter().all(f64::is_finite);
        is_finite.then_some(CssAxisTransform { scale, shift })
    }
}

/// 가로와 세로를 같은 비율로 키우는 변환입니다. 뒤집거나 비율이 다르면 `None`입니다.
fn even_scale(x: f32, y: f32) -> Option<Step> {
    (x == y && x >= 0.0).then_some(Step::Scale(f64::from(x)))
}

/// 원근이 없으면 화면 앞뒤로 옮기거나 키우는 것은 보이지 않습니다.
fn steps_of(operation: &TransformOperation) -> Option<Vec<Step>> {
    let zero = LengthPercentage::zero_percent;
    let translate = |x: &LengthPercentage, y: &LengthPercentage| {
        Some(vec![Step::Translate([x.clone(), y.clone()])])
    };
    let is_still = |angles: &[&style::values::computed::Angle]| {
        angles
            .iter()
            .all(|angle| angle.degrees() == 0.0)
            .then(Vec::new)
    };
    match operation {
        Operation::Translate(x, y) | Operation::Translate3D(x, y, _) => translate(x, y),
        Operation::TranslateX(x) => translate(x, &zero()),
        Operation::TranslateY(y) => translate(&zero(), y),
        Operation::TranslateZ(_) | Operation::ScaleZ(_) => Some(Vec::new()),
        Operation::Scale(x, y) | Operation::Scale3D(x, y, _) => {
            even_scale(*x, *y).map(|step| vec![step])
        }
        Operation::ScaleX(x) | Operation::ScaleY(x) if *x == 1.0 => Some(Vec::new()),
        Operation::Matrix(matrix) if matrix.b == 0.0 && matrix.c == 0.0 => {
            let by = [matrix.e, matrix.f].map(|px| LengthPercentage::new_length(Length::new(px)));
            Some(vec![Step::Translate(by), even_scale(matrix.a, matrix.d)?])
        }
        Operation::Rotate(angle)
        | Operation::RotateX(angle)
        | Operation::RotateY(angle)
        | Operation::RotateZ(angle)
        | Operation::Rotate3D(_, _, _, angle)
        | Operation::SkewX(angle)
        | Operation::SkewY(angle) => is_still(&[angle]),
        Operation::Skew(x, y) => is_still(&[x, y]),
        _ => None,
    }
}
