//! 문단 안의 요소마다 다른 `white-space`를 적용한 글입니다. 줄은 Chrome 159에서 Ahem 10px로 읽었습니다.

use super::*;
use crate::{OverflowWrapMode, normalize::normalize};

/// 글과, 그 글을 감싼 요소의 규칙입니다. 규칙이 없으면 문단에 바로 놓습니다.
type Part<'a> = (Option<WhiteSpaceMode>, &'a str);

fn input(white_space: WhiteSpaceMode, parts: &[Part<'_>]) -> ParagraphInput {
    let word_break = WordBreakMode::Normal;
    let mut input = paragraph("", "Ahem", 10.0, 10.0, white_space, word_break);
    input.sources.clear();
    for (index, (own, text)) in parts.iter().enumerate() {
        let index = index as u64;
        let element = own.map(|white_space| {
            let element = node(100 + index);
            let style = crate::InlineRunStyle {
                font_family: "Ahem".to_owned(),
                font_size: 10.0,
                line_height: 10.0,
                white_space,
                ..Default::default()
            };
            input.inline_run_styles.insert(element, style);
            element
        });
        input.sources.push(TextSource {
            is_line_break: false,
            node: node(10 + index),
            inline_ancestors: Vec::from_iter(element),
            text: (*text).to_owned(),
        });
    }
    input
}

/// 줄마다의 글입니다. 줄을 나누게 하려고 넣은 글자는 `|`로 적습니다.
fn lines(input: &ParagraphInput, width: f32) -> Vec<String> {
    let layout = engine().layout_paragraph(input, width).unwrap();
    let lines = layout.lines.iter();
    let lines = lines.map(|line| layout.text[line.text_range.clone()].replace('\u{200b}', "|"));
    lines.collect()
}

#[test]
fn spaces_follow_their_own_element() {
    use WhiteSpaceMode::*;
    for (own, parts, expected) in [
        (
            Normal,
            [(None, "X  "), (Some(Pre), "  X"), (None, "  X")],
            "X   X X",
        ),
        (
            Normal,
            [(None, "X  "), (Some(Pre), "\nX"), (None, "  X")],
            "X \nX X",
        ),
        (
            Normal,
            [(None, "X"), (Some(Pre), "X\n"), (None, "  X")],
            "XX\nX",
        ),
        (
            Pre,
            [(None, "X  "), (Some(Normal), "  X  X"), (None, " X")],
            "X   X X X",
        ),
        // 줄을 나누지 않는 공백에 합쳐진 공백은 그 자리에서 줄을 나눈다.
        (
            Normal,
            [(Some(NoWrap), "X "), (None, "  "), (Some(Normal), " X")],
            "X ||X",
        ),
        (
            Normal,
            [(None, "X "), (Some(NoWrap), " X "), (Some(NoWrap), " X")],
            "X X X",
        ),
    ] {
        let normalized = normalize(&input(own, &parts)).unwrap();
        let text = normalized.text.replace('\u{200b}', "|");
        assert_eq!(text, expected, "{own:?} {parts:?}");
    }
}

#[test]
fn an_unwrapped_element_moves_to_the_next_line_whole() {
    use WhiteSpaceMode::*;
    for (own, width, parts, expected) in [
        (
            Normal,
            80.0,
            vec![(None, "XX "), (Some(NoWrap), "XXX XXX"), (None, " XX")],
            vec!["XX ", "XXX XXX ", "XX"],
        ),
        // 요소의 끝에 있는 공백 뒤에서는 나누지 않는다.
        (
            Normal,
            80.0,
            vec![(None, "XXX"), (Some(NoWrap), "XXX "), (None, "XXXXX")],
            vec!["XXXXXX XXXXX"],
        ),
        // 공백이 합쳐졌으면 나눈다.
        (
            Normal,
            80.0,
            vec![(None, "XXX"), (Some(NoWrap), "XXX "), (None, " XXXXX")],
            vec!["XXXXXX |", "XXXXX"],
        ),
        // 두 요소의 사이에서는 바깥의 규칙을 따른다.
        (
            Normal,
            60.0,
            vec![(Some(NoWrap), "XXX-"), (Some(NoWrap), "XXXX")],
            vec!["XXX-", "XXXX"],
        ),
        (
            NoWrap,
            60.0,
            vec![(None, "XX "), (Some(Normal), "XXX XXX"), (None, " XXX")],
            vec!["XX XXX ", "XXX ", "XXX"],
        ),
        (
            NoWrap,
            60.0,
            vec![(None, "XX "), (Some(NoWrap), "XXX XXX"), (None, " XXX")],
            vec!["XX XXX XXX XXX"],
        ),
    ] {
        assert_eq!(lines(&input(own, &parts), width), expected, "{parts:?}");
    }
}

/// 글자 사이에서 나누는 규칙은 앞 글자의 요소가 정한다.
#[test]
fn letters_split_after_the_element_that_allows_it() {
    for (rule, parts, expected) in [
        (0, ["XXX", "XXXX"], vec!["XXX", "XXXX"]),
        (1, ["XXX", "XXXX"], vec!["XXXXX", "XX"]),
    ] {
        let mode = Some(WhiteSpaceMode::Normal);
        let parts = parts.map(|text| (mode, text));
        let mut input = input(WhiteSpaceMode::Normal, &parts);
        let style = input.inline_run_styles.get_mut(&node(100 + rule));
        style.unwrap().overflow_wrap = OverflowWrapMode::Anywhere;
        assert_eq!(lines(&input, 50.0), expected);
    }
}
