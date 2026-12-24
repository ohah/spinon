//! `vertical-align`로 옮긴 요소가 있는 문단의 줄입니다. Chrome과의 비교는 런타임의 검사에서 합니다.

use super::*;
use crate::{InlineRunStyle, TextLayoutSnapshot, VerticalAlign};

/// 글꼴의 크기와 줄 높이. 줄 높이가 없으면 `normal`이다.
type Font = (f32, Option<f32>);

/// 문단에 놓은 `X` 뒤로 요소를 하나씩 더 깊이 겹치고, 요소마다 대체 글꼴로 그리는 글자도 넣는다.
fn nested(root: Font, elements: &[Font]) -> ParagraphInput {
    let family = "Ahem, Roboto";
    let mut input = paragraph(
        "X Ж ",
        family,
        root.0,
        root.1.unwrap_or_default(),
        WhiteSpaceMode::Normal,
        WordBreakMode::Normal,
    );
    input.style.line_height_is_normal = root.1.is_none();
    let mut owners = Vec::new();
    for (index, (size, line_height)) in elements.iter().enumerate() {
        let owner = node(100 + index as u64);
        owners.push(owner);
        input.sources.push(TextSource {
            is_line_break: false,
            node: node(10 + index as u64),
            inline_ancestors: owners.clone(),
            text: if index % 2 == 0 { "XX Ж " } else { "X XXX " }.to_owned(),
        });
        let style = InlineRunStyle {
            font_family: family.to_owned(),
            font_size: *size,
            line_height: line_height.unwrap_or_default(),
            line_height_is_normal: line_height.is_none(),
            ..InlineRunStyle::default()
        };
        input.inline_run_styles.insert(owner, style);
    }
    input
}

fn heights(layout: &TextLayoutSnapshot) -> Vec<f32> {
    let lines = layout.lines.iter();
    let lines = lines.flat_map(|line| [line.line_top, line.line_height, line.baseline]);
    let glyphs = layout.runs.iter().flat_map(|run| &run.glyphs);
    let glyphs = glyphs.map(|glyph| glyph.y);
    lines.chain(glyphs).chain([layout.height]).collect()
}

/// 옮긴 요소가 없으면 줄의 높이와 기준선이 Parley가 구한 값과 같다.
#[test]
fn baseline_elements_keep_the_line_metrics() {
    let fonts = [
        (10., Some(10.)),
        (13., None),
        (20., Some(12.)),
        (17., None),
        (8., Some(30.5)),
    ];
    for scale in [1., 2.625] {
        let mut engine = engine();
        engine.set_device_scale_factor(scale).unwrap();
        for root in fonts {
            for first in fonts {
                for second in fonts {
                    let mut input = nested(root, &[first, second]);
                    for width in [60., 95., 400.] {
                        input.vertical_aligns = Default::default();
                        let expected = engine.layout_paragraph(&input, width).unwrap();
                        let aligns = &mut input.vertical_aligns.aligns;
                        aligns.insert(node(100), VerticalAlign::Baseline);
                        let actual = engine.layout_paragraph(&input, width).unwrap();
                        let [actual, expected] = [&actual, &expected].map(heights);
                        assert_eq!(actual.len(), expected.len());
                        for (actual, expected) in actual.iter().zip(&expected) {
                            let same = (actual - expected).abs() < 1e-2;
                            assert!(
                                same,
                                "{root:?} {first:?} {second:?} {width} {actual} {expected}"
                            );
                        }
                    }
                }
            }
        }
    }
}

/// 길이는 배율을 곱해 옮긴다. `sub`와 `super`에 더하는 1픽셀은 화면의 픽셀이다.
#[test]
fn shifts_are_measured_in_device_pixels() {
    let shift = |align: VerticalAlign, scale: f32| {
        let mut engine = engine();
        engine.set_device_scale_factor(scale).unwrap();
        let mut input = nested((20., Some(20.)), &[(20., Some(20.))]);
        input.vertical_aligns.aligns.insert(node(100), align);
        let layout = engine.layout_paragraph(&input, 400.).unwrap();
        let run = layout
            .runs
            .iter()
            .find(|run| !run.sources[0].inline_ancestors.is_empty());
        run.unwrap().baseline - layout.lines[0].baseline
    };
    let length = VerticalAlign::Length {
        px: 3.,
        percent: 0.25,
    };
    for scale in [1., 2., 2.625] {
        close_to(shift(length, scale), -8.);
        close_to(shift(VerticalAlign::Sub, scale), 4. + 1. / scale);
        close_to(shift(VerticalAlign::Super, scale), -20. / 3. - 1. / scale);
        close_to(shift(VerticalAlign::Top, scale), 0.);
    }
}
