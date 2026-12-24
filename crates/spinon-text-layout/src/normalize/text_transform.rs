use std::{collections::BTreeMap, ops::Range};

use icu_casemap::{CaseMapper, options::TitlecaseOptions};
use icu_locale_core::LanguageIdentifier;
use icu_properties::{
    CodePointMapData, CodePointSetData,
    props::{Cased, GeneralCategory, GeneralCategoryGroup},
};
use icu_segmenter::{WordSegmenter, options::WordBreakInvariantOptions};
use spinon_core::NodeId;

use crate::{ParagraphInput, TextLayoutError, TextSourceRange, TextTransformMode};

use super::NormalizedText;

struct Replacement {
    source_utf8: Range<usize>,
    text: String,
}

struct CharacterOutput {
    source_utf8: Range<usize>,
    output_utf8: Vec<Range<usize>>,
}

/// 문단이나 그 안의 요소가 글자를 바꾸는지 확인합니다.
pub(super) fn is_needed(input: &ParagraphInput) -> bool {
    let inlines = input.inline_run_styles.values();
    let mut modes = inlines
        .map(|style| style.text_transform)
        .chain([input.style.text_transform]);
    modes.any(|mode| mode != TextTransformMode::None)
}

pub(super) fn apply(
    input: &ParagraphInput,
    normalized: &mut NormalizedText,
) -> Result<(), TextLayoutError> {
    let replacements = fixture_replacements(input, &normalized.text)
        .unwrap_or_else(|| case_replacements(input, normalized));
    if replacements.is_empty() {
        return Ok(());
    }
    apply_replacements(input, normalized, replacements)
}

/// 고정 장면에서만 쓰는 변환입니다.
fn fixture_replacements(input: &ParagraphInput, text: &str) -> Option<Vec<Replacement>> {
    #[cfg(feature = "c11-4-text-transform-unicode-fixture-test")]
    match input.style.text_transform {
        TextTransformMode::Capitalize if input.style.locale.as_deref() == Some("en") => {
            return Some(unicode_capitalize_replacements(text));
        }
        TextTransformMode::FullWidth => return Some(full_width_replacements(text)),
        TextTransformMode::FullSizeKana => return Some(full_size_kana_replacements(text)),
        _ => {}
    }
    let _ = (input, text);
    None
}

/// 텍스트 노드마다 가장 안쪽 요소의 `text-transform`으로 대문자나 소문자를 고릅니다.
fn case_replacements(input: &ParagraphInput, normalized: &NormalizedText) -> Vec<Replacement> {
    let mut replacements = Vec::new();
    let mut previous = ' ';
    for (range, source) in text_nodes(&normalized.sources) {
        let text = &normalized.text[range.clone()];
        let outputs = match transform_of(input, &source.inline_ancestors) {
            TextTransformMode::Uppercase => uppercase(text),
            TextTransformMode::Lowercase => lowercase(text),
            TextTransformMode::Capitalize => capitalize(text, previous),
            _ => Vec::new(),
        };
        replacements.extend(outputs.into_iter().map(|mut output| {
            output.source_utf8.start += range.start;
            output.source_utf8.end += range.start;
            output
        }));
        previous = text.chars().next_back().unwrap_or(previous);
    }
    replacements
}

fn transform_of(input: &ParagraphInput, owners: &[NodeId]) -> TextTransformMode {
    let mut styles = owners
        .iter()
        .rev()
        .filter_map(|owner| input.inline_run_styles.get(owner));
    styles
        .next()
        .map_or(input.style.text_transform, |style| style.text_transform)
}

/// 문단의 글자를 텍스트 노드마다 나눕니다. 두 노드가 함께 만든 공백은 앞의 노드에 넣습니다.
fn text_nodes(sources: &[TextSourceRange]) -> Vec<(Range<usize>, &TextSourceRange)> {
    let mut nodes = Vec::<(Range<usize>, &TextSourceRange)>::new();
    for source in sources {
        let covered = nodes.last().map_or(0, |(range, _)| range.end);
        let (start, end) = (source.paragraph_utf8.start, source.paragraph_utf8.end);
        if end <= covered || start >= end {
            continue;
        }
        match nodes.last_mut() {
            Some((range, first)) if first.node == source.node => range.end = end,
            _ => nodes.push((start.max(covered)..end, source)),
        }
    }
    nodes
}

/// 바뀐 글자만 모읍니다.
fn replacement(start: usize, character: char, text: String) -> Option<Replacement> {
    let is_same = text.chars().eq([character]);
    (!is_same).then(|| Replacement {
        source_utf8: start..start + character.len_utf8(),
        text,
    })
}

fn uppercase(text: &str) -> Vec<Replacement> {
    text.char_indices()
        .filter_map(|(start, character)| {
            replacement(start, character, character.to_uppercase().collect())
        })
        .collect()
}

fn lowercase(text: &str) -> Vec<Replacement> {
    // 그리스 문자 시그마는 낱말의 끝에서 모양이 다르므로 글 전체를 바꾼 결과에서 읽는다.
    let lowered = text.to_lowercase();
    let mut offset = 0;
    text.char_indices()
        .filter_map(|(start, character)| {
            let length: usize = match character {
                'Σ' => 'σ'.len_utf8(),
                _ => character.to_lowercase().map(char::len_utf8).sum(),
            };
            let output = lowered[offset..offset + length].to_owned();
            offset += length;
            replacement(start, character, output)
        })
        .collect()
}

/// 낱말의 첫 글자를 대문자로 바꿉니다. `previous`는 앞의 텍스트 노드가 끝난 글자이고, 이 글자에 이어지는
/// 첫 낱말은 바꾸지 않습니다.
///
/// Chrome처럼 UAX #29로 낱말을 나누되, 글자 사이의 마침표와 쌍점, 한글과 다른 글자의 사이에서도 나눕니다.
/// 낱말의 앞에 있는 부호는 건너뛰고, 숫자나 기호로 시작하는 낱말은 바꾸지 않습니다.
fn capitalize(text: &str, previous: char) -> Vec<Replacement> {
    let previous = CodePointMapData::<GeneralCategory>::new().get(previous);
    let continues_word = GeneralCategoryGroup::Letter.contains(previous);
    let before = if continues_word { 'a' } else { ' ' };
    let characters = text.chars().map(|character| match character {
        '\u{a0}' => ' ',
        // 쉼표는 숫자만 잇는다.
        '.' | ':' => ',',
        // 한자는 이웃한 글자와 한 낱말이 되지 않는다.
        '가'..='힣' => '一',
        // 띄어 쓰지 않는 태국, 라오스, 미얀마, 크메르 문자는 이웃한 글자와 이어진다.
        '\u{e00}'..='\u{eff}' | '\u{1000}'..='\u{109f}' | '\u{1780}'..='\u{17ff}'
            if character.is_alphabetic() =>
        {
            'a'
        }
        _ => character,
    });
    let word_text: String = [before].into_iter().chain(characters).collect();
    let segmenter =
        WordSegmenter::new_for_non_complex_scripts(WordBreakInvariantOptions::default());
    let starts: Vec<_> = segmenter.segment_str(&word_text).collect();
    let mapper = CaseMapper::new();
    let mut words = word_text.char_indices().skip(1);
    let mut is_word_start = false;
    text.char_indices()
        .filter_map(|(start, character)| {
            let (position, _) = words.next()?;
            is_word_start |= starts.binary_search(&position).is_ok();
            if !is_word_start || !can_start_word(character) {
                return None;
            }
            is_word_start = false;
            let word_start = character.to_string();
            let title = mapper.titlecase_segment_with_only_case_data_to_string(
                &word_start,
                &LanguageIdentifier::UNKNOWN,
                TitlecaseOptions::default(),
            );
            replacement(start, character, title.into_owned())
        })
        .collect()
}

/// 글자와 숫자, 기호입니다. 다른 글자를 꾸미는 문자는 대소문자가 있을 때만 셉니다.
fn can_start_word(character: char) -> bool {
    match CodePointMapData::<GeneralCategory>::new().get(character) {
        GeneralCategory::ModifierLetter => CodePointSetData::new::<Cased>().contains(character),
        category => {
            let groups = GeneralCategoryGroup::Letter
                .union(GeneralCategoryGroup::Number)
                .union(GeneralCategoryGroup::Symbol)
                .union(GeneralCategoryGroup::PrivateUse);
            groups.contains(category)
        }
    }
}

#[cfg(feature = "c11-4-text-transform-unicode-fixture-test")]
fn full_width_replacements(text: &str) -> Vec<Replacement> {
    text.char_indices()
        .filter_map(|(start, character)| {
            let full_width = match character {
                'A'..='Z' => char::from_u32(0xff21 + (character as u32 - 'A' as u32)),
                'a'..='z' => char::from_u32(0xff41 + (character as u32 - 'a' as u32)),
                '0'..='9' => char::from_u32(0xff10 + (character as u32 - '0' as u32)),
                ' ' => Some('\u{3000}'),
                _ => None,
            }?;
            Some(Replacement {
                source_utf8: start..start + character.len_utf8(),
                text: full_width.to_string(),
            })
        })
        .collect()
}

#[cfg(feature = "c11-4-text-transform-unicode-fixture-test")]
const FULL_SIZE_KANA_MAPPINGS: [(char, char); 58] = [
    ('\u{3041}', '\u{3042}'),  // U+3041 -> U+3042
    ('\u{3043}', '\u{3044}'),  // U+3043 -> U+3044
    ('\u{3045}', '\u{3046}'),  // U+3045 -> U+3046
    ('\u{3047}', '\u{3048}'),  // U+3047 -> U+3048
    ('\u{3049}', '\u{304A}'),  // U+3049 -> U+304A
    ('\u{3095}', '\u{304B}'),  // U+3095 -> U+304B
    ('\u{3096}', '\u{3051}'),  // U+3096 -> U+3051
    ('\u{1B132}', '\u{3053}'), // U+1B132 -> U+3053
    ('\u{3063}', '\u{3064}'),  // U+3063 -> U+3064
    ('\u{3083}', '\u{3084}'),  // U+3083 -> U+3084
    ('\u{3085}', '\u{3086}'),  // U+3085 -> U+3086
    ('\u{3087}', '\u{3088}'),  // U+3087 -> U+3088
    ('\u{308E}', '\u{308F}'),  // U+308E -> U+308F
    ('\u{1B150}', '\u{3090}'), // U+1B150 -> U+3090
    ('\u{1B151}', '\u{3091}'), // U+1B151 -> U+3091
    ('\u{1B152}', '\u{3092}'), // U+1B152 -> U+3092
    ('\u{30A1}', '\u{30A2}'),  // U+30A1 -> U+30A2
    ('\u{30A3}', '\u{30A4}'),  // U+30A3 -> U+30A4
    ('\u{30A5}', '\u{30A6}'),  // U+30A5 -> U+30A6
    ('\u{30A7}', '\u{30A8}'),  // U+30A7 -> U+30A8
    ('\u{30A9}', '\u{30AA}'),  // U+30A9 -> U+30AA
    ('\u{30F5}', '\u{30AB}'),  // U+30F5 -> U+30AB
    ('\u{31F0}', '\u{30AF}'),  // U+31F0 -> U+30AF
    ('\u{30F6}', '\u{30B1}'),  // U+30F6 -> U+30B1
    ('\u{1B155}', '\u{30B3}'), // U+1B155 -> U+30B3
    ('\u{31F1}', '\u{30B7}'),  // U+31F1 -> U+30B7
    ('\u{31F2}', '\u{30B9}'),  // U+31F2 -> U+30B9
    ('\u{30C3}', '\u{30C4}'),  // U+30C3 -> U+30C4
    ('\u{31F3}', '\u{30C8}'),  // U+31F3 -> U+30C8
    ('\u{31F4}', '\u{30CC}'),  // U+31F4 -> U+30CC
    ('\u{31F5}', '\u{30CF}'),  // U+31F5 -> U+30CF
    ('\u{31F6}', '\u{30D2}'),  // U+31F6 -> U+30D2
    ('\u{31F7}', '\u{30D5}'),  // U+31F7 -> U+30D5
    ('\u{31F8}', '\u{30D8}'),  // U+31F8 -> U+30D8
    ('\u{31F9}', '\u{30DB}'),  // U+31F9 -> U+30DB
    ('\u{31FA}', '\u{30E0}'),  // U+31FA -> U+30E0
    ('\u{30E3}', '\u{30E4}'),  // U+30E3 -> U+30E4
    ('\u{30E5}', '\u{30E6}'),  // U+30E5 -> U+30E6
    ('\u{30E7}', '\u{30E8}'),  // U+30E7 -> U+30E8
    ('\u{31FB}', '\u{30E9}'),  // U+31FB -> U+30E9
    ('\u{31FC}', '\u{30EA}'),  // U+31FC -> U+30EA
    ('\u{31FD}', '\u{30EB}'),  // U+31FD -> U+30EB
    ('\u{31FE}', '\u{30EC}'),  // U+31FE -> U+30EC
    ('\u{31FF}', '\u{30ED}'),  // U+31FF -> U+30ED
    ('\u{30EE}', '\u{30EF}'),  // U+30EE -> U+30EF
    ('\u{1B164}', '\u{30F0}'), // U+1B164 -> U+30F0
    ('\u{1B165}', '\u{30F1}'), // U+1B165 -> U+30F1
    ('\u{1B166}', '\u{30F2}'), // U+1B166 -> U+30F2
    ('\u{1B167}', '\u{30F3}'), // U+1B167 -> U+30F3
    ('\u{FF67}', '\u{FF71}'),  // U+FF67 -> U+FF71
    ('\u{FF68}', '\u{FF72}'),  // U+FF68 -> U+FF72
    ('\u{FF69}', '\u{FF73}'),  // U+FF69 -> U+FF73
    ('\u{FF6A}', '\u{FF74}'),  // U+FF6A -> U+FF74
    ('\u{FF6B}', '\u{FF75}'),  // U+FF6B -> U+FF75
    ('\u{FF6F}', '\u{FF82}'),  // U+FF6F -> U+FF82
    ('\u{FF6C}', '\u{FF94}'),  // U+FF6C -> U+FF94
    ('\u{FF6D}', '\u{FF95}'),  // U+FF6D -> U+FF95
    ('\u{FF6E}', '\u{FF96}'),  // U+FF6E -> U+FF96
];

#[cfg(feature = "c11-4-text-transform-unicode-fixture-test")]
fn full_size_kana_mapping(character: char) -> Option<char> {
    FULL_SIZE_KANA_MAPPINGS
        .iter()
        .find_map(|(source, destination)| (*source == character).then_some(*destination))
}

#[cfg(feature = "c11-4-text-transform-unicode-fixture-test")]
fn full_size_kana_replacements(text: &str) -> Vec<Replacement> {
    text.char_indices()
        .filter_map(|(start, character)| {
            let destination = full_size_kana_mapping(character)?;
            Some(Replacement {
                source_utf8: start..start + character.len_utf8(),
                text: destination.to_string(),
            })
        })
        .collect()
}

#[cfg(feature = "c11-4-text-transform-unicode-fixture-test")]
fn unicode_capitalize_replacements(text: &str) -> Vec<Replacement> {
    use icu_casemap::TitlecaseMapper;
    use icu_locale_core::langid;

    let segmenter =
        WordSegmenter::new_for_non_complex_scripts(WordBreakInvariantOptions::default());
    let categories = CodePointMapData::<GeneralCategory>::new();
    let lowercase = CodePointSetData::new::<icu_properties::props::Lowercase>();
    let mapper = TitlecaseMapper::new();
    const ENGLISH: icu_locale_core::LanguageIdentifier = langid!("en");
    let mut options = TitlecaseOptions::default();
    options.trailing_case = Some(icu_casemap::options::TrailingCase::Unchanged);

    let boundaries = segmenter.segment_str(text).collect::<Vec<_>>();
    let mut replacements = Vec::new();
    for boundary_pair in boundaries.windows(2) {
        let segment_start = boundary_pair[0];
        let segment_end = boundary_pair[1];
        let segment = &text[segment_start..segment_end];
        let Some((character_offset, character)) = segment
            .char_indices()
            .find(|(_, character)| is_typographic_letter_unit(categories.get(*character)))
        else {
            continue;
        };
        if !lowercase.contains(character) {
            continue;
        }

        let original = character.to_string();
        let transformed = mapper
            .titlecase_segment_to_string(&original, &ENGLISH, options)
            .into_owned();
        if transformed != original {
            let start = segment_start + character_offset;
            replacements.push(Replacement {
                source_utf8: start..start + character.len_utf8(),
                text: transformed,
            });
        }
    }
    replacements
}

#[cfg(feature = "c11-4-text-transform-unicode-fixture-test")]
fn is_typographic_letter_unit(category: icu_properties::props::GeneralCategory) -> bool {
    matches!(
        category,
        GeneralCategory::UppercaseLetter
            | GeneralCategory::LowercaseLetter
            | GeneralCategory::TitlecaseLetter
            | GeneralCategory::ModifierLetter
            | GeneralCategory::OtherLetter
            | GeneralCategory::DecimalNumber
            | GeneralCategory::LetterNumber
            | GeneralCategory::OtherNumber
    )
}

fn apply_replacements(
    input: &ParagraphInput,
    normalized: &mut NormalizedText,
    replacements: Vec<Replacement>,
) -> Result<(), TextLayoutError> {
    let replacements = replacements
        .into_iter()
        .map(|replacement| (replacement.source_utf8.start, replacement))
        .collect::<BTreeMap<_, _>>();
    let original_text = std::mem::take(&mut normalized.text);
    let original_sources = std::mem::take(&mut normalized.sources);
    let original_tab_advances = std::mem::take(&mut normalized.tab_advances);
    let mut text = String::with_capacity(original_text.len());
    let mut boundary_offsets = vec![None; original_text.len() + 1];
    let mut character_outputs = Vec::new();

    for (source_start, character) in original_text.char_indices() {
        let source_end = source_start + character.len_utf8();
        let output_start = text.len();
        boundary_offsets[source_start] = Some(output_start);
        let output = replacements.get(&source_start).map_or_else(
            || character.to_string(),
            |replacement| replacement.text.clone(),
        );
        text.push_str(&output);
        let output_utf8 = output
            .char_indices()
            .map(|(offset, output_character)| {
                let start = output_start + offset;
                start..start + output_character.len_utf8()
            })
            .collect();
        boundary_offsets[source_end] = Some(text.len());
        character_outputs.push(CharacterOutput {
            source_utf8: source_start..source_end,
            output_utf8,
        });
    }
    boundary_offsets[original_text.len()] = Some(text.len());

    let mut sources = Vec::with_capacity(original_sources.len() + replacements.len());
    for source in original_sources {
        if source.paragraph_utf8.start > source.paragraph_utf8.end
            || source.paragraph_utf8.end > original_text.len()
        {
            return Err(TextLayoutError::InvalidGlyphLayout(input.node));
        }
        if source.paragraph_utf8.is_empty() {
            let position = boundary_offsets
                .get(source.paragraph_utf8.start)
                .and_then(|offset| *offset)
                .ok_or(TextLayoutError::InvalidGlyphLayout(input.node))?;
            let mut mapped = source;
            mapped.paragraph_utf8 = position..position;
            sources.push(mapped);
            continue;
        }

        let first = character_outputs
            .partition_point(|output| output.source_utf8.end <= source.paragraph_utf8.start);
        for output in character_outputs[first..]
            .iter()
            .take_while(|output| output.source_utf8.start < source.paragraph_utf8.end)
        {
            for output_range in &output.output_utf8 {
                let mut mapped = source.clone();
                mapped.paragraph_utf8 = output_range.clone();
                sources.push(mapped);
            }
        }
    }
    sources.sort_by_key(|source| (source.paragraph_utf8.start, source.paragraph_utf8.end));

    let tab_advances = original_tab_advances
        .into_iter()
        .map(|mut advance| {
            advance.text_index = boundary_offsets
                .get(advance.text_index)
                .and_then(|offset| *offset)
                .ok_or(TextLayoutError::InvalidGlyphLayout(input.node))?;
            Ok(advance)
        })
        .collect::<Result<_, TextLayoutError>>()?;

    normalized.text = text;
    normalized.sources = sources;
    normalized.tab_advances = tab_advances;
    Ok(())
}

#[cfg(all(test, feature = "c11-4-text-transform-unicode-fixture-test"))]
mod tests {
    use super::{
        FULL_SIZE_KANA_MAPPINGS, full_size_kana_mapping, full_size_kana_replacements,
        unicode_capitalize_replacements,
    };
    use std::collections::BTreeSet;

    #[test]
    fn unicode_full_titlecase_mapping_covers_ligature_and_supplementary_letters() {
        for (source, expected) in [("ǆ", "ǅ"), ("𐐨", "𐐀"), ("ß", "Ss")] {
            let replacements = unicode_capitalize_replacements(source);
            assert_eq!(replacements.len(), 1, "{source:?}");
            assert_eq!(replacements[0].text, expected, "{source:?}");
        }
    }

    #[test]
    fn full_size_kana_table_has_58_unique_sources_and_maps_every_entry() {
        assert_eq!(FULL_SIZE_KANA_MAPPINGS.len(), 58);
        let sources = FULL_SIZE_KANA_MAPPINGS
            .iter()
            .map(|(source, _)| *source)
            .collect::<BTreeSet<_>>();
        assert_eq!(sources.len(), FULL_SIZE_KANA_MAPPINGS.len());

        for (source, destination) in FULL_SIZE_KANA_MAPPINGS {
            assert_eq!(full_size_kana_mapping(source), Some(destination));
            let replacements = full_size_kana_replacements(&source.to_string());
            assert_eq!(replacements.len(), 1, "source {source:?}");
            assert_eq!(
                replacements[0].text,
                destination.to_string(),
                "source {source:?}"
            );
        }
        assert_eq!(full_size_kana_mapping('あ'), None);
        assert_eq!(full_size_kana_mapping('A'), None);
    }
}
