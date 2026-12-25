use super::*;
use crate::{FontStyleMode, InlineRunStyle, TextDirection, TextLayoutSnapshot};

const ARABIC: &[u8] =
    include_bytes!("../../../../tests/fixtures/resources/c15/c15-3/NotoSansArabic-VF.ttf");

/// 글꼴과 크기는 같고 줄 높이만 다른 요소로 글을 나눕니다. Parley는 이런 글자의 모양을 함께 정합니다.
fn styled(parts: &[&str], family: &str, direction: TextDirection) -> ParagraphInput {
    let mut input = paragraph(
        "",
        family,
        20.0,
        28.0,
        WhiteSpaceMode::Normal,
        WordBreakMode::Normal,
    );
    input.style.direction = direction;
    input.sources.clear();
    for (index, part) in parts.iter().enumerate() {
        let id = index as u64 * 2;
        let (owner, text) = (node(id + 10), node(id + 11));
        input.sources.push(TextSource {
            is_line_break: false,
            node: text,
            inline_ancestors: vec![owner],
            text: (*part).to_owned(),
        });
        let style = InlineRunStyle {
            font_family: family.to_owned(),
            font_size: 20.0,
            line_height: 28.0 + index as f32,
            line_height_is_normal: false,
            font_weight: input.style.font_weight,
            font_style: FontStyleMode::Normal,
            letter_spacing: 0.0,
            word_spacing: 0.0,
            text_transform: Default::default(),
            white_space: input.style.white_space,
            word_break: input.style.word_break,
            overflow_wrap: input.style.overflow_wrap,
        };
        input.inline_run_styles.insert(owner, style);
    }
    input
}

/// 화면에 놓인 순서대로 글자 번호와 왼쪽 끝을 모읍니다.
fn placed(layout: &TextLayoutSnapshot) -> Vec<(u32, f32)> {
    let glyphs = layout.runs.iter().flat_map(|run| &run.glyphs);
    glyphs.map(|glyph| (glyph.id, glyph.x)).collect()
}

#[test]
fn styles_sharing_one_shaped_run_keep_their_own_glyphs_and_fragments() {
    let mut engine = engine();
    engine.register_font("Noto Sans Arabic", ARABIC).unwrap();
    let (rtl, ltr) = (TextDirection::Rtl, TextDirection::Ltr);
    let (roboto, arabic) = ("Roboto", "Noto Sans Arabic");
    for (parts, family, direction) in [
        (["ab", "cd e", "f"], roboto, ltr),
        (["درس", " كتاب", " باب"], arabic, rtl),
        (["السَّلَامُ", " 12", "3 درس"], arabic, rtl),
        // 합쳐서 그리는 글자가 요소의 경계를 지난다.
        (["of", "fi", "ce"], roboto, ltr),
    ] {
        let text = parts.concat();
        let layout = engine.layout_paragraph(&styled(&parts, family, direction), 400.0);
        let layout = layout.unwrap_or_else(|error| panic!("{text} {error:?}"));
        let mut whole = styled(&[&text], family, direction);
        whole.inline_run_styles.clear();
        let whole = engine.layout_paragraph(&whole, 400.0).unwrap();
        close_to(layout.width, whole.width);

        let (actual, expected) = (placed(&layout), placed(&whole));
        assert_eq!(actual.len(), expected.len(), "{text}");
        for ((id, x), (expected_id, expected_x)) in actual.into_iter().zip(expected) {
            assert_eq!(id, expected_id, "{text}");
            close_to(x, expected_x);
        }
        for run in &layout.runs {
            for glyph in &run.glyphs {
                let range = &glyph.cluster_text_range;
                assert!(
                    run.text_range.start <= range.start && range.end <= run.text_range.end,
                    "{text}"
                );
            }
        }
        // 요소의 영역은 자기 줄 높이만큼이다. 합쳐서 그린 글자에 속한 요소는 앞 요소의 줄 높이를 따른다.
        if text != "office" {
            let fragments = layout.inline_fragments.iter();
            for fragment in fragments.filter(|fragment| fragment.node.get() % 2 == 1) {
                let index = (fragment.node.get() - 10) / 2;
                close_to(fragment.rect.height, 28.0 + index as f32);
            }
        }
        // 방향이 다른 숫자를 사이에 둔 요소의 영역은 숫자까지 덮으므로 더하지 않는다.
        if !text.contains(char::is_numeric) {
            let fragments = layout.inline_fragments.iter();
            let texts = fragments.filter(|fragment| fragment.node.get() % 2 == 1);
            close_to(
                texts.map(|fragment| fragment.rect.width).sum(),
                layout.width,
            );
        }
    }
}
