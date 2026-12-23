use super::*;

#[test]
fn indented_lines_leave_room_for_inline_edges() {
    // 들여쓰기 7.5px과 양쪽 여백 20px을 빼면 첫 줄에는 요소의 두 글자가 들어가지 않는다.
    let mut input = paragraph(
        "",
        "Ahem",
        15.0,
        21.0,
        WhiteSpaceMode::Normal,
        WordBreakMode::Normal,
    );
    let source = |id, owners: &[u64], text: &str| TextSource {
        is_line_break: false,
        node: node(id),
        inline_ancestors: owners.iter().map(|owner| node(*owner)).collect(),
        text: text.to_owned(),
    };
    input.sources = vec![
        source(11, &[], "XX XX "),
        source(12, &[2], "XX"),
        source(13, &[], " XX XX"),
    ];
    let edges = InlineEdges {
        left: 10.0,
        right: 10.0,
        ..Default::default()
    };
    input.inline_styles.insert(
        node(2),
        InlineBoxStyle {
            padding: edges,
            ..Default::default()
        },
    );
    for (indent, percent, hanging, expected) in [
        (0.0, 0.0, false, ["XX XX XX ", "XX XX"]),
        (7.5, 0.0, false, ["XX XX ", "XX XX XX"]),
        (0.0, 0.05, false, ["XX XX ", "XX XX XX"]),
        (7.5, 0.0, true, ["XX XX XX ", "XX XX"]),
        (-30.0, 0.0, false, ["XX XX XX ", "XX XX"]),
    ] {
        input.style.text_indent = indent;
        input.style.text_indent_percent = percent;
        input.style.text_indent_flags.hanging = hanging;
        let layout = engine().layout_paragraph(&input, 140.0).unwrap();
        let lines: Vec<_> = layout
            .lines
            .iter()
            .map(|line| &layout.text[line.text_range.clone()])
            .collect();
        assert_eq!(lines, expected, "{indent} {percent} {hanging}");
    }
}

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
