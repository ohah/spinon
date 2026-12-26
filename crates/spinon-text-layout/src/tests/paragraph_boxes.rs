//! 글 사이에 한 글자처럼 놓은 상자의 자리입니다. 좌표는 Chrome 159에서 같은 크기의 `inline-block`을
//! Ahem 10px 글 사이에 놓고 읽었습니다.

use super::*;
use crate::{BOX_CHARACTER, ParagraphBoxSize, TextLayoutError, TextLayoutSnapshot};

enum Part {
    Text(&'static str),
    /// 너비와, 기준선의 위와 아래로 차지하는 높이
    Box(f32, f32, f32),
}
use Part::{Box, Text};

fn input(parts: &[Part]) -> ParagraphInput {
    let mut input = paragraph(
        "",
        "Ahem",
        10.0,
        10.0,
        WhiteSpaceMode::Normal,
        WordBreakMode::Normal,
    );
    input.sources.clear();
    for (index, part) in parts.iter().enumerate() {
        let id = node(10 + index as u64);
        let text = match *part {
            Text(text) => text.to_owned(),
            Box(width, ascent, descent) => {
                let size = ParagraphBoxSize {
                    is_break: false,
                    width,
                    ascent,
                    descent,
                    margin_left: 0.0,
                };
                input.boxes.insert(id, size);
                BOX_CHARACTER.to_string()
            }
        };
        input.sources.push(TextSource {
            is_line_break: false,
            node: id,
            inline_ancestors: Vec::new(),
            text,
        });
    }
    input
}

/// 문단의 높이와, 상자의 왼쪽 위, 글자가 이어지는 구간의 왼쪽 끝과 기준선
type Placement = (f32, Vec<(f32, f32)>, Vec<(f32, f32)>);

fn placement(layout: &TextLayoutSnapshot) -> Placement {
    let boxes = layout.placed_boxes.iter();
    let texts = layout.text_fragments.iter();
    (
        layout.height,
        boxes.map(|item| (item.rect.x, item.rect.y)).collect(),
        texts
            .map(|text| (text.x, layout.runs[text.first_glyph.0].baseline))
            .collect(),
    )
}

fn placed(parts: &[Part], width: f32) -> Placement {
    placement(&engine().layout_paragraph(&input(parts), width).unwrap())
}

#[test]
fn boxes_sit_on_the_baseline_and_make_room_in_the_line() {
    // 높이 20의 빈 상자는 아래쪽 변을 기준선에 맞춘다.
    assert_eq!(
        placed(&[Text("XX"), Box(20.0, 20.0, 0.0), Text("XX")], 100.0),
        (22.0, vec![(20.0, 0.0)], vec![(0.0, 20.0), (40.0, 20.0)])
    );
    // 줄보다 낮은 상자는 줄의 높이를 바꾸지 않는다.
    assert_eq!(
        placed(&[Text("XX"), Box(20.0, 4.0, 0.0), Text("XX")], 100.0),
        (10.0, vec![(20.0, 4.0)], vec![(0.0, 8.0), (40.0, 8.0)])
    );
    // 글이 든 상자는 글의 기준선을 맞춘다.
    assert_eq!(
        placed(&[Text("XX"), Box(20.0, 13.0, 7.0), Text("XX")], 100.0),
        (20.0, vec![(20.0, 0.0)], vec![(0.0, 13.0), (40.0, 13.0)])
    );
}

#[test]
fn boxes_wrap_like_words() {
    assert_eq!(
        placed(&[Text("XXXX XX"), Box(50.0, 10.0, 0.0), Text("XX")], 100.0),
        (22.0, vec![(0.0, 10.0)], vec![(0.0, 8.0), (50.0, 20.0)])
    );
    assert_eq!(
        placed(&[Text("XXXX"), Box(55.0, 10.0, 0.0), Text("XX")], 100.0),
        (22.0, vec![(40.0, 0.0)], vec![(0.0, 10.0), (0.0, 20.0)])
    );
    assert_eq!(
        placed(&[Box(60.0, 10.0, 0.0), Box(60.0, 10.0, 0.0)], 100.0),
        (24.0, vec![(0.0, 0.0), (0.0, 12.0)], vec![])
    );
    // 문단보다 넓은 상자도 한 줄에 둔다.
    assert_eq!(
        placed(&[Text("XX "), Box(140.0, 10.0, 0.0), Text(" XX")], 100.0),
        (32.0, vec![(0.0, 10.0)], vec![(0.0, 8.0), (0.0, 30.0)])
    );
}

/// 상자의 양옆에서는 문장 부호와 줄바꿈 없는 공백이 있어도 줄을 나눈다.
#[test]
fn lines_break_on_both_sides_of_a_box() {
    for text in ["X.", "X(", "X\u{a0}", "X\u{2060}"] {
        let (_, boxes, texts) = placed(&[Text(text), Box(95.0, 10.0, 0.0)], 100.0);
        assert_eq!((boxes, texts.len()), (vec![(0.0, 10.0)], 1), "{text:?}");
    }
    for text in [".", ")", "\u{a0}X", ", X"] {
        let (_, boxes, texts) = placed(&[Box(95.0, 10.0, 0.0), Text(text)], 100.0);
        assert_eq!(
            (boxes, texts),
            (vec![(0.0, 0.0)], vec![(0.0, 20.0)]),
            "{text:?}"
        );
    }
    // 상자 뒤의 공백은 줄 끝에 매달린다.
    let (_, _, texts) = placed(&[Box(95.0, 10.0, 0.0), Text(" X")], 100.0);
    assert_eq!(texts, vec![(0.0, 20.0)]);
}

#[test]
fn boxes_keep_the_spaces_around_them() {
    let (height, boxes, texts) = placed(&[Text(" XX "), Box(20.0, 10.0, 0.0), Text(" ")], 100.0);
    assert_eq!((height, boxes), (12.0, vec![(30.0, 0.0)]));
    assert_eq!(texts.len(), 1);
    // 상자는 바깥 여백이 음수이면 앞의 글과 겹친다.
    assert_eq!(
        placed(&[Text("XX"), Box(15.0, 12.0, 0.0), Text("XX")], 100.0),
        (14.0, vec![(20.0, 0.0)], vec![(0.0, 12.0), (35.0, 12.0)])
    );
}

#[test]
fn intrinsic_sizes_count_every_box_as_one_word() {
    let input = input(&[Text("XX XXX"), Box(35.0, 10.0, 0.0), Text("X")]);
    let sizes = engine().intrinsic_inline_sizes(&input).unwrap();
    assert_eq!((sizes.min_content(), sizes.max_content()), (35.0, 105.0));
}

#[test]
fn boxes_scale_with_the_device() {
    let input = input(&[Text("XX"), Box(20.0, 20.0, 0.0), Text("XX")]);
    let mut engine = engine();
    engine.set_device_scale_factor(2.0).unwrap();
    let layout = engine.layout_paragraph(&input, 100.0).unwrap();
    assert_eq!(
        placement(&layout),
        (22.0, vec![(20.0, 0.0)], vec![(0.0, 20.0), (40.0, 20.0)])
    );
}

#[test]
fn a_box_without_its_character_is_rejected() {
    let mut input = input(&[Text("XX"), Box(20.0, 20.0, 0.0)]);
    input.sources[1].text = "X".to_owned();
    assert_eq!(
        engine().layout_paragraph(&input, 100.0).unwrap_err(),
        TextLayoutError::InvalidParagraphBox(node(11))
    );
    input.sources.pop();
    assert_eq!(
        engine().layout_paragraph(&input, 100.0).unwrap_err(),
        TextLayoutError::InvalidParagraphBox(node(11))
    );
}
