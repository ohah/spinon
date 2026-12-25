use super::corner_coverage;

/// 단색 그림을 소수 크기로 되풀이한 Chrome 159의 화면에서, 가로와 세로로 덮인 비율과 모서리 칸을 덮은 비율을
/// 구했다.
#[test]
fn tile_corners_are_cut_like_in_chrome() {
    for (across, down, expected) in [
        (0.869, 0.587, 0.584),
        (0.701, 0.382, 0.385),
        (0.556, 0.356, 0.358),
        (0.460, 0.438, 0.419),
        (0.466, 0.134, 0.119),
        (0.356, 0.382, 0.306),
        (0.374, 0.134, 0.084),
        (0.119, 0.282, 0.028),
        (0.331, 0.085, 0.016),
        (0.108, 0.134, 0.001),
    ] {
        for coverage in [corner_coverage(across, down), corner_coverage(down, across)] {
            assert!(
                (coverage - expected).abs() < 0.005,
                "{across} {down} {coverage}"
            );
        }
    }
    // 한 축을 모두 덮은 칸은 다른 축을 따른다.
    assert_eq!(corner_coverage(1.0, 0.3), 0.3);
}
