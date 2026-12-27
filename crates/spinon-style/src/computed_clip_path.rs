//! 테두리 상자를 기준으로 한 CSS 도형입니다. 배치가 끝난 뒤 길이와 백분율을 계산합니다.

use crate::ComputedCornerRadii;
use style::properties::{ComputedValues, PropertyDeclaration};
use style::values::computed::{
    Length, LengthPercentage, Position,
    basic_shape::{BasicShape, ShapeRadius},
};
use style::values::generics::{
    basic_shape::{
        GenericBasicShape, GenericClipPath, GenericShapeRadius, ShapeBox, ShapeGeometryBox,
    },
    position::GenericPositionOrAuto,
};

/// `clip-path`에 적은 사각형, 원 또는 타원입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct ComputedClipPath(Box<BasicShape>);

/// 자르는 모양의 경계와 모서리입니다. 단위는 CSS px입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResolvedClipPath {
    /// 테두리 상자의 왼쪽 위에서 잰 x와 y, 너비와 높이입니다.
    pub bounds: [f32; 4],
    /// 왼쪽 위부터 시계 방향으로 각 모서리의 가로와 세로 반지름입니다.
    pub radii: [[f32; 2]; 4],
}

fn supports<A, P, L, R, U>(value: &GenericClipPath<GenericBasicShape<A, P, L, R>, U>) -> bool {
    let radius = |v: &GenericShapeRadius<L>| {
        matches!(
            v,
            GenericShapeRadius::Length(_)
                | GenericShapeRadius::ClosestSide
                | GenericShapeRadius::FarthestSide
        )
    };
    match value {
        GenericClipPath::None => true,
        GenericClipPath::Shape(
            shape,
            ShapeGeometryBox::ElementDependent | ShapeGeometryBox::ShapeBox(ShapeBox::BorderBox),
        ) => match shape.as_ref() {
            GenericBasicShape::Rect(_) => true,
            GenericBasicShape::Circle(circle) => radius(&circle.radius),
            GenericBasicShape::Ellipse(ellipse) => {
                radius(&ellipse.semiaxis_x) && radius(&ellipse.semiaxis_y)
            }
            _ => false,
        },
        _ => false,
    }
}

pub(crate) fn supports_declaration(declaration: &PropertyDeclaration) -> bool {
    matches!(declaration, PropertyDeclaration::ClipPath(value) if supports(value))
}

impl ComputedClipPath {
    pub(crate) fn from_style(style: &ComputedValues, inline: bool) -> Result<Option<Self>, ()> {
        let value = style.clone_clip_path();
        if !supports(&value) {
            return Err(());
        }
        match value {
            GenericClipPath::None => Ok(None),
            GenericClipPath::Shape(shape, _) if !inline => Ok(Some(Self(shape))),
            _ => Err(()),
        }
    }

    /// 원의 백분율 반지름은 대각선 길이를 √2로 나눈 값을 기준으로 한다.
    pub fn resolve_css_px(&self, [width, height]: [f32; 2]) -> Option<ResolvedClipPath> {
        let size = [width, height];
        let result = match self.0.as_ref() {
            BasicShape::Rect(inset) => {
                let edges = &inset.rect;
                let x = length(&edges.3, width);
                let y = length(&edges.0, height);
                let w = (width - x - length(&edges.1, width)).max(0.);
                let h = (height - y - length(&edges.2, height)).max(0.);
                let corners = &inset.round;
                let radii = ComputedCornerRadii([
                    corners.top_left.clone(),
                    corners.top_right.clone(),
                    corners.bottom_right.clone(),
                    corners.bottom_left.clone(),
                ])
                .resolve_css_px([w, h])?;
                ResolvedClipPath {
                    bounds: [x, y, w, h],
                    radii,
                }
            }
            BasicShape::Circle(circle) => {
                let center = center(&circle.position, size);
                let distances = distances(center, size);
                let radius = match &circle.radius {
                    ShapeRadius::Length(v) => {
                        length(&v.0, width.hypot(height) * std::f32::consts::FRAC_1_SQRT_2).max(0.)
                    }
                    ShapeRadius::ClosestSide => distances[0][0].min(distances[1][0]),
                    ShapeRadius::FarthestSide => distances[0][1].max(distances[1][1]),
                    _ => return None,
                };
                oval(center, [radius; 2])
            }
            BasicShape::Ellipse(ellipse) => {
                let center = center(&ellipse.position, size);
                let distances = distances(center, size);
                let radius = |value: &ShapeRadius, axis: usize| match value {
                    ShapeRadius::Length(v) => Some(length(&v.0, size[axis]).max(0.)),
                    ShapeRadius::ClosestSide => Some(distances[axis][0]),
                    ShapeRadius::FarthestSide => Some(distances[axis][1]),
                    _ => None,
                };
                oval(
                    center,
                    [
                        radius(&ellipse.semiaxis_x, 0)?,
                        radius(&ellipse.semiaxis_y, 1)?,
                    ],
                )
            }
            _ => return None,
        };
        result
            .bounds
            .iter()
            .all(|v| v.is_finite())
            .then_some(result)
    }
}

fn length(v: &LengthPercentage, basis: f32) -> f32 {
    v.resolve(Length::new(basis)).px()
}

fn center(position: &GenericPositionOrAuto<Position>, [w, h]: [f32; 2]) -> [f32; 2] {
    match position {
        GenericPositionOrAuto::Auto => [w * 0.5, h * 0.5],
        GenericPositionOrAuto::Position(p) => [length(&p.horizontal, w), length(&p.vertical, h)],
    }
}

/// 중심에서 같은 축의 두 변까지 잰 가까운 거리와 먼 거리입니다.
fn distances(center: [f32; 2], size: [f32; 2]) -> [[f32; 2]; 2] {
    [0, 1].map(|axis| {
        let a = center[axis].abs();
        let b = (size[axis] - center[axis]).abs();
        [a.min(b), a.max(b)]
    })
}

fn oval([x, y]: [f32; 2], [rx, ry]: [f32; 2]) -> ResolvedClipPath {
    ResolvedClipPath {
        bounds: [x - rx, y - ry, rx * 2., ry * 2.],
        radii: [[rx, ry]; 4],
    }
}
