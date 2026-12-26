use super::*;
use crate::{ParagraphStyle, TextSource};

const ROBOTO: &[u8] =
    include_bytes!("../../../../tests/fixtures/resources/c15/Roboto-Variable.ttf");

fn node(value: u64) -> NodeId {
    NodeId::new(value).unwrap()
}

fn line(kind: &str, is_double: bool, thickness: DecorationThickness) -> TextDecoration<u8> {
    TextDecoration {
        underline: kind == "underline",
        overline: kind == "overline",
        line_through: kind == "line-through",
        is_double,
        thickness,
        color: 0,
    }
}

/// 크기가 같은 글자에 선을 긋고, 기준선에서 잰 자리와 두께를 화면의 픽셀로 구한다.
fn rows(text: &str, size: f32, decoration: TextDecoration<u8>, scale: f32) -> Vec<[i32; 2]> {
    let mut engine = TextLayoutEngine::new_without_system_fonts();
    engine.register_font("Roboto", ROBOTO).unwrap();
    let input = ParagraphInput {
        node: node(1),
        sources: vec![TextSource {
            is_line_break: false,
            node: node(2),
            inline_ancestors: Vec::new(),
            text: text.to_owned(),
        }],
        style: ParagraphStyle {
            font_family: "Roboto".to_owned(),
            font_size: size,
            line_height: 60.0,
            ..Default::default()
        },
        boxes: Default::default(),
        vertical_aligns: Default::default(),
        inline_styles: BTreeMap::new(),
        inline_run_styles: BTreeMap::new(),
    };
    let layout = engine.layout_paragraph(&input, 1000.0).unwrap();
    let baseline = (layout.lines[0].baseline * scale).round() as i32;
    let runs = layout.runs.iter();
    let shifts: Vec<_> = runs.map(|run| vec![0.0; run.glyphs.len()]).collect();
    let decorations = ParagraphDecorations {
        blocks: &[decoration],
        inlines: &BTreeMap::new(),
        glyph_shifts: &shifts,
        inline_offsets: &BTreeMap::new(),
        crossed_inlines: &Default::default(),
        is_crossed: false,
    };
    let rects = engine.decoration_rects(&input, &layout, decorations, [0.0; 2], scale);
    let mut rows: Vec<_> = rects
        .unwrap()
        .iter()
        .map(|item| {
            let pixels =
                [item.rect.y, item.rect.height].map(|value| (value * scale).round() as i32);
            [pixels[0] - baseline, pixels[1]]
        })
        .collect();
    rows.sort_unstable();
    rows
}

/// 배율이 3인 Chrome 159의 화면에서 `abcd`에 그은 선을 픽셀로 잰 값입니다.
#[test]
fn lines_match_chrome_on_a_high_density_screen() {
    let auto = DecorationThickness::Auto;
    let length = DecorationThickness::Length { px: 3.0, em: 0.0 };
    let ratio = DecorationThickness::Length { px: 0.0, em: 0.12 };
    for (size, expected) in [
        (
            15.0,
            [
                &[[3, 4]][..],
                &[[-46, 4]],
                &[[-16, 4]],
                &[[3, 4], [9, 4]],
                &[[-51, 4], [-46, 4]],
                &[[-16, 4], [-11, 4]],
                &[[5, 9]],
                &[[-16, 5]],
            ],
        ),
        (
            16.0,
            [
                &[[3, 4]],
                &[[-49, 4]],
                &[[-17, 4]],
                &[[3, 4], [9, 4]],
                &[[-55, 4], [-49, 4]],
                &[[-17, 4], [-12, 4]],
                &[[5, 9]],
                &[[-18, 6]],
            ],
        ),
        (
            20.0,
            [
                &[[3, 6]],
                &[[-62, 6]],
                &[[-22, 6]],
                &[[3, 6], [10, 6]],
                &[[-69, 6], [-62, 6]],
                &[[-22, 6], [-15, 6]],
                &[[5, 9]],
                &[[-22, 7]],
            ],
        ),
        (
            24.0,
            [
                &[[4, 7]],
                &[[-74, 7]],
                &[[-26, 7]],
                &[[4, 7], [12, 7]],
                &[[-82, 7], [-74, 7]],
                &[[-26, 7], [-18, 7]],
                &[[5, 9]],
                &[[-27, 9]],
            ],
        ),
    ] {
        let lines = [
            line("underline", false, auto),
            line("overline", false, auto),
            line("line-through", false, auto),
            line("underline", true, auto),
            line("overline", true, auto),
            line("line-through", true, auto),
            line("underline", false, length),
            line("line-through", false, ratio),
        ];
        for (decoration, expected) in lines.into_iter().zip(expected) {
            let actual = rows("abcd", size, decoration, 3.0);
            assert_eq!(actual, expected, "{size} {decoration:?}");
        }
    }
}

#[test]
fn lines_skip_descenders_but_not_hangul_or_slashes() {
    let underline = line("underline", false, DecorationThickness::Auto);
    let count = |text: &str| rows(text, 20.0, underline, 1.0).len();
    assert_eq!(["xxx", "xgx", "xgxjx", "a/b_c"].map(count), [1, 2, 3, 1]);
    // 취소선은 글자를 피하지 않는다.
    let through = line("line-through", false, DecorationThickness::Auto);
    assert_eq!(rows("xgxjx", 20.0, through, 1.0).len(), 1);
    assert!(skip_ink::is_never_skipped('한') && skip_ink::is_never_skipped('漢'));
    assert!(!skip_ink::is_never_skipped('g') && !skip_ink::is_never_skipped('ع'));
}
