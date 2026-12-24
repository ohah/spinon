use serde_json::Value;

use super::*;
use crate::{InlineRunStyle, TextTransformMode, normalize::normalize};

fn mode(name: &Value) -> TextTransformMode {
    match name.as_str().unwrap() {
        "none" => TextTransformMode::None,
        "uppercase" => TextTransformMode::Uppercase,
        "lowercase" => TextTransformMode::Lowercase,
        "capitalize" => TextTransformMode::Capitalize,
        name => panic!("{name}"),
    }
}

/// 요소마다 변환을 정한 문단을 만든다. 텍스트 노드의 번호는 1000부터, 요소의 번호는 10부터 매긴다.
fn transformed(case: &Value) -> ParagraphInput {
    let mut input = paragraph(
        "",
        "Ahem",
        10.0,
        10.0,
        WhiteSpaceMode::Normal,
        WordBreakMode::Normal,
    );
    input.style.text_transform = mode(&case["transform"]);
    input.sources.clear();
    let mut next_owner = 10;
    for (index, source) in case["sources"].as_array().unwrap().iter().enumerate() {
        let mut inline_ancestors = Vec::new();
        for name in source[1].as_array().unwrap() {
            let owner = node(next_owner);
            next_owner += 1;
            let style = InlineRunStyle {
                font_family: "Ahem".to_owned(),
                font_size: 10.0,
                line_height: 10.0,
                text_transform: mode(name),
                ..InlineRunStyle::default()
            };
            input.inline_run_styles.insert(owner, style);
            inline_ancestors.push(owner);
        }
        input.sources.push(TextSource {
            node: node(1000 + index as u64),
            inline_ancestors,
            text: source[0].as_str().unwrap().to_owned(),
            is_line_break: source.get(2).is_some(),
        });
    }
    input
}

#[test]
fn words_are_transformed_like_chrome() {
    let reference: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/text-transform.json"
    )))
    .unwrap();
    let cases = reference["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 834);
    let mut errors = Vec::new();
    for case in cases {
        let input = transformed(case);
        let normalized = normalize(&input).unwrap();
        let expected = case["text"].as_str().unwrap();
        // 접힌 공백만 든 요소는 글이 없는 요소로 남는다. 글자만 비교한다.
        let text = normalized.text.char_indices();
        let text = text.filter(|(start, _)| !normalized.empties.contains(start));
        let text: String = text.map(|(_, character)| character).collect();
        if text.trim() != expected.trim() {
            errors.push(format!(
                "{}\n  Chrome {expected}\n  Spinon {}",
                case["html"], normalized.text
            ));
        }
        // 바뀐 글자마다 원래의 글자를 가리켜야 한다.
        for source in &normalized.sources {
            let text = &input.sources[(source.node.get() - 1000) as usize].text;
            let units: Vec<u16> = text.encode_utf16().collect();
            let original = String::from_utf16(&units[source.source_utf16.clone()]).unwrap();
            let changed = &normalized.text[source.paragraph_utf8.clone()];
            let folds =
                |text: &str| -> Vec<char> { text.to_lowercase().to_uppercase().chars().collect() };
            let is_space = original.chars().all(char::is_whitespace);
            assert!(
                is_space
                    || folds(changed)
                        .iter()
                        .all(|part| folds(&original).contains(part)),
                "{original:?} {changed:?}"
            );
        }
    }
    assert!(
        errors.is_empty(),
        "{}건\n{}",
        errors.len(),
        errors.join("\n")
    );
}

#[test]
fn transformed_words_change_the_layout_but_not_the_shaping_runs() {
    let mut input = paragraph(
        "",
        "Roboto",
        20.0,
        30.0,
        WhiteSpaceMode::Normal,
        WordBreakMode::Normal,
    );
    let source = |id, owners: &[u64], text: &str| TextSource {
        node: node(id),
        inline_ancestors: owners.iter().map(|owner| node(*owner)).collect(),
        text: text.to_owned(),
        is_line_break: false,
    };
    input.sources = vec![
        source(11, &[], "tav"),
        source(12, &[2], "awa"),
        source(13, &[], "van"),
    ];
    let inner = InlineRunStyle {
        font_family: "Roboto".to_owned(),
        font_size: 20.0,
        line_height: 30.0,
        text_transform: TextTransformMode::Uppercase,
        ..InlineRunStyle::default()
    };
    input.inline_run_styles.insert(node(2), inner);
    let transformed = engine().layout_paragraph(&input, 500.0).unwrap();
    // 처음부터 대문자로 쓴 글과 자간까지 같다.
    input.sources[1].text = "AWA".to_owned();
    input.inline_run_styles.clear();
    let written = engine().layout_paragraph(&input, 500.0).unwrap();
    assert_eq!(transformed.text, "tavAWAvan");
    assert_eq!(transformed.width, written.width);
    let places = |layout: &crate::TextLayoutSnapshot| -> Vec<(u32, f32)> {
        let glyphs = layout.runs.iter().flat_map(|run| &run.glyphs);
        glyphs.map(|glyph| (glyph.id, glyph.x)).collect()
    };
    assert_eq!(places(&transformed), places(&written));
}
