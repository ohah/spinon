use super::*;

#[test]
fn lines_stack_by_their_exact_height() {
    let mut input = paragraph(
        "XX XX XX XX",
        "Ahem",
        10.0,
        13.25,
        WhiteSpaceMode::Normal,
        WordBreakMode::Normal,
    );
    input.sources[0].inline_ancestors = vec![node(9)];
    let layout = engine().layout_paragraph(&input, 20.0).unwrap();
    let tops: Vec<_> = layout.lines.iter().map(|line| line.line_top).collect();
    assert_eq!(tops, [0.0, 13.25, 26.5, 39.75]);
    // 글자와 요소의 상자도 줄과 함께 움직인다.
    for (run, top) in layout.runs.iter().zip(&tops) {
        assert_eq!(run.baseline, top + 9.0);
        assert_eq!(run.glyphs[0].y, top + 9.0);
    }
    for (item, top) in layout.inline_boxes.iter().zip(&tops) {
        assert_eq!(item.rect.y, top + 1.0);
    }
    assert_eq!(layout.inline_boxes.len(), 4);
    assert_eq!(layout.height, 53.0);
}

/// 너비가 10px인 글자로 줄 끝의 간격과 백분율 들여쓰기를 확인합니다.
fn spaced(text: &str) -> ParagraphInput {
    let mut input = paragraph(
        text,
        "Ahem",
        10.0,
        10.0,
        WhiteSpaceMode::Normal,
        WordBreakMode::Normal,
    );
    input.style.letter_spacing = 2.0;
    input.style.trailing_letter_spacing = true;
    input
}

#[test]
fn trailing_letter_spacing_counts_in_lines_and_intrinsic_sizes() {
    let mut engine = engine();
    let input = spaced("XX XX");
    let sizes = engine.intrinsic_inline_sizes(&input).unwrap();
    close_to(sizes.min_content(), 24.0);
    close_to(sizes.max_content(), 60.0);

    // 간격까지 들어가야 한 줄에 놓는다. 줄을 바꾼 곳의 공백은 간격과 함께 줄 밖에 매단다.
    for (width, lines) in [(60.0, 1), (59.0, 2)] {
        let layout = engine.layout_paragraph(&input, width).unwrap();
        assert_eq!(layout.lines.len(), lines, "{width}");
    }
    let layout = engine.layout_paragraph(&input, 24.0).unwrap();
    assert!(
        layout
            .lines
            .iter()
            .all(|line| (line.visible_width - 24.0).abs() < 0.02)
    );
}

#[test]
fn negative_spacing_wider_than_the_glyphs_makes_an_empty_line() {
    let mut input = spaced("XXX");
    input.style.letter_spacing = -12.0;
    let layout = engine().layout_paragraph(&input, 100.0).unwrap();
    assert_eq!(layout.lines[0].visible_width, 0.0);
}

#[test]
fn percent_indent_uses_the_line_width_but_not_intrinsic_sizes() {
    let mut engine = engine();
    let mut input = spaced("XX XX");
    input.style.text_indent = 3.0;
    input.style.text_indent_percent = 0.1;
    let sizes = engine.intrinsic_inline_sizes(&input).unwrap();
    close_to(sizes.max_content(), 63.0);
    let layout = engine.layout_paragraph(&input, 80.0).unwrap();
    assert_eq!(layout.lines.len(), 1);
    close_to(layout.lines[0].visible_x, 11.0);
}
