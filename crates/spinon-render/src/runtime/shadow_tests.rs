use super::*;

/// 가로선마다 구한 값을 촘촘하게 더한 진하기
fn dense_coverage(blur: &RuntimeShadowBlur, [x, y]: [f64; 2]) -> f64 {
    let [left, top, right, bottom] = blur.edges;
    let shape = Rounded {
        from: [left, top],
        to: [right, bottom],
        radii: blur.radii,
    };
    let deviation = blur.deviation[0];
    let count = 6_000;
    let step = (bottom - top) / f64::from(count);
    let sum: f64 = (0..count)
        .map(|line| {
            let at = top + (f64::from(line) + 0.5) * step;
            let Some([from, to]) = shape.span(at) else {
                return 0.;
            };
            let offset = (at - y) / deviation;
            let density =
                (-offset * offset / 2.).exp() / (deviation * std::f64::consts::TAU.sqrt());
            let share = |edge: f64| share_below((edge - x) / deviation);
            density * step * (share(to) - share(from))
        })
        .sum();
    if blur.is_inset { 1. - sum } else { sum }
}

#[test]
fn blurred_corners_match_dense_integration() {
    let shapes = [
        ([60., 40.], [[0.; 2]; 4]),
        ([60., 40.], [[20.; 2]; 4]),
        ([60., 60.], [[30.; 2]; 4]),
        ([200., 40.], [[60., 6.], [10., 30.], [0.; 2], [100., 20.]]),
        ([16., 90.], [[8., 45.]; 4]),
    ];
    let (mut worst, mut count) = (0_f64, 0);
    for (size, radii) in shapes {
        for deviation in [0.5, 1.5, 4., 10., 30.] {
            let blur = RuntimeShadowBlur {
                edges: [10., 20., 10. + size[0], 20. + size[1]],
                radii,
                deviation: [deviation; 2],
                is_inset: count % 2 == 1,
                back: None,
            };
            let reach = 3. * deviation;
            for index in 0..121 {
                let at = [0, 1].map(|axis| {
                    let part = f64::from([index % 11, index / 11][axis]) / 10.;
                    blur.edges[axis] - reach + part * (size[axis] + 2. * reach)
                });
                let off = (blur.coverage_at(at) - dense_coverage(&blur, at)).abs();
                worst = worst.max(off);
                count += 1;
            }
        }
    }
    assert_eq!(count, 3025);
    // 8비트 색에서 한 단계는 0.0039이다.
    assert!(worst < 0.004, "{worst}");
}
