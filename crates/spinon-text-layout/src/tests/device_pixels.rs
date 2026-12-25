use super::*;
use crate::{InlineRunStyle, TextAlignMode, TextLayoutError, TextLayoutSnapshot};

fn at_scale(scale: f32) -> TextLayoutEngine {
    let mut engine = engine();
    engine.set_device_scale_factor(scale).unwrap();
    // 배치는 엔진을 복사해서 쓴다.
    engine.clone()
}

fn assert_same_layout(actual: &TextLayoutSnapshot, expected: &TextLayoutSnapshot, label: &str) {
    assert_eq!(actual.available_width, expected.available_width, "{label}");
    assert_eq!(
        [actual.width, actual.height],
        [expected.width, expected.height],
        "{label}"
    );
    assert_eq!(actual.lines, expected.lines, "{label}");
    assert_eq!(
        actual.inline_fragments, expected.inline_fragments,
        "{label}"
    );
    assert_eq!(actual.inline_boxes, expected.inline_boxes, "{label}");
    assert_eq!(actual.text_fragments, expected.text_fragments, "{label}");
    assert_eq!(actual.runs.len(), expected.runs.len(), "{label}");
    for (actual, expected) in actual.runs.iter().zip(&expected.runs) {
        assert_eq!(actual.font_metrics, expected.font_metrics, "{label}");
        assert_eq!(
            [actual.font_size, actual.baseline, actual.line_height],
            [expected.font_size, expected.baseline, expected.line_height],
            "{label}"
        );
        assert_eq!(actual.glyphs, expected.glyphs, "{label}");
    }
}

/// 모든 길이가 정수이면 픽셀에 맞출 것이 없으므로 배율이 달라도 결과가 같다.
#[test]
fn whole_pixel_paragraphs_do_not_change_with_the_device_scale() {
    let source = |id, owners: &[u64], text: &str| TextSource {
        is_line_break: false,
        node: node(id),
        inline_ancestors: owners.iter().map(|owner| node(*owner)).collect(),
        text: text.to_owned(),
    };
    let mut input = paragraph(
        "",
        "Ahem",
        10.0,
        20.0,
        WhiteSpaceMode::Normal,
        WordBreakMode::Normal,
    );
    input.sources = vec![
        source(11, &[], "XX pX XXX "),
        source(12, &[2], "Xp XX "),
        source(13, &[2, 3], "XX pXX X"),
        source(14, &[], " XXX pX X XX"),
    ];
    input.style.letter_spacing = 2.0;
    input.style.word_spacing = 5.0;
    input.style.text_indent = 15.0;
    input.style.text_indent_percent = 0.1;
    input.inline_styles.insert(
        node(2),
        InlineBoxStyle {
            border: InlineEdges {
                top: 1.0,
                right: 2.0,
                bottom: 3.0,
                left: 4.0,
            },
            padding: InlineEdges {
                top: 5.0,
                right: 6.0,
                bottom: 7.0,
                left: 8.0,
            },
            margin_left: 9.0,
            margin_right: -3.0,
            direction: crate::TextDirection::Auto,
        },
    );
    input.inline_run_styles.insert(
        node(3),
        InlineRunStyle {
            font_family: "Ahem".to_owned(),
            font_size: 20.0,
            line_height: 40.0,
            letter_spacing: 1.0,
            word_spacing: 3.0,
            ..InlineRunStyle::default()
        },
    );
    let mut centered = input.clone();
    centered.style.text_align = TextAlignMode::Center;
    for (name, input) in [("왼쪽", &input), ("가운데", &centered)] {
        for width in [0.0, 100.0, 200.0, 1000.0] {
            let expected = engine().layout_paragraph(input, width).unwrap();
            for scale in [2.0, 4.0] {
                let layout = at_scale(scale).layout_paragraph(input, width).unwrap();
                assert_same_layout(&layout, &expected, &format!("{name} {width} {scale}"));
            }
        }
        let expected = engine().intrinsic_inline_sizes(input).unwrap();
        for scale in [2.0, 4.0] {
            let sizes = at_scale(scale).intrinsic_inline_sizes(input).unwrap();
            let lengths = [&sizes, &expected].map(|sizes| {
                [
                    sizes.min_content(),
                    sizes.max_content(),
                    sizes.min_content_height(),
                    sizes.max_content_height(),
                ]
            });
            assert_eq!(lengths[0], lengths[1], "{name} {scale}");
        }
    }
}

#[test]
fn ascent_and_leading_are_rounded_to_device_pixels() {
    // `--force-device-scale-factor`로 띄운 Chrome 159에서 잰 기준선과 높이. 단위는 화면의 픽셀이다.
    for (scale, family, size, line_height, baseline, height) in [
        (2.625, "Roboto", 16.0, 28.0, 51.0, 73.5),
        (2.625, "Roboto", 13.0, 20.0, 38.0, 52.5),
        (2.625, "Roboto", 14.0, 21.0, 40.0, 55.125),
        (2.625, "Ahem", 20.0, 28.0, 52.0, 73.5),
        (3.0, "Roboto", 16.0, 28.0, 58.0, 84.0),
        (3.0, "Roboto", 13.0, 20.0, 43.0, 60.0),
        (3.0, "Roboto", 14.0, 21.0, 46.0, 63.0),
        (3.0, "Ahem", 20.0, 28.0, 60.0, 84.0),
    ] {
        let input = paragraph(
            "XX",
            family,
            size,
            line_height,
            WhiteSpaceMode::Normal,
            WordBreakMode::Normal,
        );
        let layout = at_scale(scale).layout_paragraph(&input, 200.0).unwrap();
        let pixels = [layout.lines[0].baseline, layout.height].map(|css| css * scale);
        for (actual, expected) in pixels.into_iter().zip([baseline, height]) {
            assert!(
                (actual - expected).abs() < 0.001,
                "{scale} {family} {size} {actual} {expected}"
            );
        }
    }
}

#[test]
fn only_positive_finite_scales_are_accepted() {
    for scale in [0.0, -1.0, f32::NAN, f32::INFINITY, 65.0] {
        assert_eq!(
            engine().set_device_scale_factor(scale),
            Err(TextLayoutError::InvalidRasterScale)
        );
    }
}
