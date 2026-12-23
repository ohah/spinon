use super::constraints::{Constraints, clamp_replaced_ratio_size, normalize_max};
use super::{ReplacedSizingInput, resolve_used_size};
use crate::{LayoutDimension, LayoutIntrinsicSize, LayoutStyle};
use spinon_core::NodeId;
use taffy::{AvailableSpace, geometry::Size};

#[test]
fn css_22_replaced_ratio_min_max_table_covers_all_ten_violations() {
    let cases = [
        (
            "width exceeds max",
            Constraints {
                max_width: Some(20.0),
                ..Constraints::default()
            },
            (20.0, 13.333333),
        ),
        (
            "width below min",
            Constraints {
                min_width: Some(30.0),
                ..Constraints::default()
            },
            (30.0, 20.0),
        ),
        (
            "height exceeds max",
            Constraints {
                max_height: Some(10.0),
                ..Constraints::default()
            },
            (15.0, 10.0),
        ),
        (
            "height below min",
            Constraints {
                min_height: Some(24.0),
                ..Constraints::default()
            },
            (36.0, 24.0),
        ),
        (
            "both above max, width ratio wins",
            Constraints {
                max_width: Some(20.0),
                max_height: Some(14.0),
                ..Constraints::default()
            },
            (20.0, 13.333333),
        ),
        (
            "both above max, height ratio wins",
            Constraints {
                max_width: Some(22.0),
                max_height: Some(12.0),
                ..Constraints::default()
            },
            (18.0, 12.0),
        ),
        (
            "both below min, height ratio wins",
            Constraints {
                min_width: Some(30.0),
                min_height: Some(22.0),
                ..Constraints::default()
            },
            (33.0, 22.0),
        ),
        (
            "both below min, width ratio wins",
            Constraints {
                min_width: Some(36.0),
                min_height: Some(20.0),
                ..Constraints::default()
            },
            (36.0, 24.0),
        ),
        (
            "width below min and height above max",
            Constraints {
                min_width: Some(30.0),
                max_height: Some(10.0),
                ..Constraints::default()
            },
            (30.0, 10.0),
        ),
        (
            "width above max and height below min",
            Constraints {
                max_width: Some(20.0),
                min_height: Some(20.0),
                ..Constraints::default()
            },
            (20.0, 20.0),
        ),
    ];

    for (name, constraints, expected) in cases {
        let actual = clamp_replaced_ratio_size(24., 16., 1.5, constraints);
        assert!(
            (actual.0 - expected.0).abs() < 0.0001 && (actual.1 - expected.1).abs() < 0.0001,
            "{name}: {actual:?} != {expected:?}"
        );
    }
}

#[test]
fn minimum_wins_when_maximum_is_smaller() {
    assert_eq!(normalize_max(Some(48.0), Some(30.0)), Some(48.0));
    assert_eq!(normalize_max(None, Some(30.0)), Some(30.0));
}

#[test]
fn image_size_keywords_follow_the_ratio() {
    // 원본이 24 × 16인 이미지. 다른 축의 크기나 제한은 키워드를 쓴 축에도 비율로 옮겨진다.
    let used = |style| {
        let node = NodeId::new(1).unwrap();
        let natural = LayoutIntrinsicSize {
            width: Some(24.0),
            height: Some(16.0),
            aspect_ratio: Some(1.5),
        };
        let input = ReplacedSizingInput::new(node, style, natural, true);
        let available = Size {
            width: AvailableSpace::Definite(200.0),
            height: AvailableSpace::MaxContent,
        };
        let size = resolve_used_size(node, input, Size::NONE, true, Size::NONE, available).unwrap();
        [size.width, size.height]
    };
    for keyword in [
        LayoutDimension::MinContent,
        LayoutDimension::MaxContent,
        LayoutDimension::FitContent,
    ] {
        let style = LayoutStyle {
            width: keyword,
            ..LayoutStyle::default()
        };
        assert_eq!(used(style), [24.0, 16.0], "{keyword:?}");
        let fixed = LayoutStyle {
            height: LayoutDimension::Fixed(32.0),
            ..style
        };
        assert_eq!(used(fixed), [48.0, 32.0], "{keyword:?}");
        let limited = LayoutStyle {
            max_height: LayoutDimension::Fixed(8.0),
            ..style
        };
        assert_eq!(used(limited), [12.0, 8.0], "{keyword:?}");
    }
}
