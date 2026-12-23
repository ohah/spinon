use super::{engine, node, paragraph};
use crate::{
    InlineBoxStyle, InlineEdges, TextAlignMode, TextDirection, WhiteSpaceMode, WordBreakMode,
};

#[test]
fn alignment_moves_inline_boxes_with_their_text() {
    // 글자 하나는 10px이고, 가운데 낱말은 좌우에 5px씩 안쪽 여백이 있는 인라인 상자에 들어 있다.
    let mut input = paragraph(
        "XX ",
        "Ahem",
        10.0,
        10.0,
        WhiteSpaceMode::Normal,
        WordBreakMode::Normal,
    );
    let span = node(3);
    for (id, ancestors, text) in [(4, vec![span], "XX"), (5, Vec::new(), " XXXXXXXX")] {
        input.sources.push(crate::TextSource {
            is_line_break: false,
            node: node(id),
            inline_ancestors: ancestors,
            text: text.into(),
        });
    }
    let sides = InlineEdges {
        left: 5.0,
        right: 5.0,
        ..InlineEdges::default()
    };
    input.inline_styles.insert(
        span,
        InlineBoxStyle {
            border: InlineEdges::default(),
            padding: sides,
            ..InlineBoxStyle::default()
        },
    );
    for (align, direction, first, boxed, second) in [
        (TextAlignMode::Start, TextDirection::Ltr, 0.0, 30.0, 0.0),
        (TextAlignMode::Center, TextDirection::Ltr, 20.0, 50.0, 10.0),
        (TextAlignMode::End, TextDirection::Ltr, 40.0, 70.0, 20.0),
        (TextAlignMode::Justify, TextDirection::Ltr, 0.0, 70.0, 0.0),
    ] {
        input.style.text_align = align;
        input.style.direction = direction;
        let snapshot = engine().layout_paragraph(&input, 100.0).unwrap();
        assert_eq!(snapshot.lines.len(), 2);
        let left_of = |id: u64, line: usize| {
            let mut fragments = snapshot.inline_fragments.iter();
            let found = fragments.find(|item| item.node == node(id) && item.line_index == line);
            found.unwrap().rect.x
        };
        let actual = [left_of(2, 0), left_of(3, 0), left_of(4, 0), left_of(5, 1)];
        let expected = [first, boxed, boxed + 5.0, second];
        for (actual, expected) in actual.into_iter().zip(expected) {
            assert!(
                (actual - expected).abs() < 0.01,
                "{align:?} {actual} {expected}"
            );
        }
        assert_eq!(
            snapshot.lines[0].visible_width,
            if align == TextAlignMode::Justify {
                100.0
            } else {
                60.0
            }
        );
    }
}
