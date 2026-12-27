//! CSS 색상 함수가 sRGB의 각 채널에 적용하는 행렬입니다.

use spinon_core::ColorFilter;

/// 알파를 미리 곱한 RGBA에 이 행렬을 곱한 뒤 각 채널을 0 이상 알파 이하로 제한합니다.
/// `opacity`는 모든 채널에 똑같이 곱하므로 묶음의 불투명도에 따로 반영합니다.
pub fn color_matrix(filter: ColorFilter) -> [[f32; 4]; 3] {
    let scale = |gain: f32, offset: f32| {
        [
            [gain, 0., 0., offset],
            [0., gain, 0., offset],
            [0., 0., gain, offset],
        ]
    };
    let identity = scale(1., 0.);
    let mix = |target: [[f32; 3]; 3], amount: f32| {
        let mut matrix = identity;
        for row in 0..3 {
            for column in 0..3 {
                let cell = &mut matrix[row][column];
                *cell += amount * (target[row][column] - *cell);
            }
        }
        matrix
    };
    // Filter Effects 1의 saturate와 hueRotate에는 grayscale과 다른 계수를 쓴다.
    let luma = [0.213, 0.715, 0.072];
    match filter {
        ColorFilter::Brightness(v) => scale(v, 0.),
        ColorFilter::Contrast(v) => scale(v, (1. - v) * 0.5),
        ColorFilter::Invert(v) => scale(1. - 2. * v, v),
        ColorFilter::Opacity(_) => identity,
        ColorFilter::Grayscale(v) => mix([[0.2126, 0.7152, 0.0722]; 3], v),
        ColorFilter::Sepia(v) => mix(
            [
                [0.393, 0.769, 0.189],
                [0.349, 0.686, 0.168],
                [0.272, 0.534, 0.131],
            ],
            v,
        ),
        ColorFilter::Saturate(v) => mix([luma; 3], 1. - v),
        ColorFilter::HueRotate(degrees) => {
            let (sin, cos) = (degrees % 360.).to_radians().sin_cos();
            let mut matrix = mix([luma; 3], 1. - cos);
            let rotation = [
                [-0.213, -0.715, 0.928],
                [0.143, 0.140, -0.283],
                [-0.787, 0.715, 0.072],
            ];
            for row in 0..3 {
                for column in 0..3 {
                    matrix[row][column] += sin * rotation[row][column];
                }
            }
            matrix
        }
    }
}
