use super::*;

/// Chrome 159에서 40×30px인 버튼을 (20, 20)에 놓고 옮기거나 키운 다음, 가운데를 지나는 줄에서 픽셀의 진하기를 읽었다.
/// 옮긴 상자를 픽셀에 맞춘 범위 밖에는 칠하지 않는다.
#[test]
fn mapped_buttons_stop_at_the_nearest_pixel() {
    let button = RuntimeNativeButton {
        is_dark: false,
        is_disabled: false,
    };
    let cases = [
        (
            1.0,
            [0.45, 0.0],
            [(20, 0.30), (21, 0.27), (22, 0.06), (59, 0.32), (60, 0.0)],
        ),
        (
            1.0,
            [0.5, 0.0],
            [(20, 0.0), (21, 0.30), (59, 0.30), (60, 0.27), (61, 0.0)],
        ),
        (
            0.83,
            [0.35, 0.0],
            [(20, 0.33), (21, 0.17), (52, 0.21), (53, 0.29), (54, 0.0)],
        ),
        (
            1.43,
            [0.35, 0.0],
            [(20, 0.35), (21, 0.43), (76, 0.48), (77, 0.29), (78, 0.0)],
        ),
    ];
    for (growth, by, expected) in cases {
        let map = RuntimePixelMap::scaled_at([20.0; 2], growth, by);
        let rects = button.mapped_rects([20, 20, 60, 50], [1.0; 2], map);
        for (x, darkness) in expected {
            let found = rects.iter().find(|rect| {
                let [left, top, right, bottom] = rect.edges;
                (left..right).contains(&x) && (top..bottom).contains(&35)
            });
            let found = found.map_or(0.0, |rect| {
                f64::from((1.0 - rect.color.red()) * rect.color.alpha())
            });
            assert!(
                (found - darkness).abs() < 0.03,
                "{growth} {by:?} {x} {found} {darkness}"
            );
        }
    }
    let flat = RuntimePixelMap::scaled_at([20.0; 2], 0.0, [0.0; 2]);
    assert!(
        button
            .mapped_rects([20, 20, 60, 50], [1.0; 2], flat)
            .is_empty()
    );
}
