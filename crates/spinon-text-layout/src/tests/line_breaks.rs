use std::collections::BTreeSet;

use super::{super::intrinsic::BuiltParleyLayout, engine, paragraph};
use crate::{LineBreakMode, WhiteSpaceMode, WordBreakMode};

/// 글자 쌍마다 줄이 나뉘는지를 Chrome 159에서 잰 자료입니다.
const REFERENCE: &str = include_str!("../../../../tests/fixtures/css/references/line-breaks.txt");

#[test]
fn soft_wraps_between_character_pairs_match_chrome() {
    let mut engine = engine();
    let mut rows = REFERENCE.lines();
    let chars: Vec<&str> = rows.next().unwrap().split('\t').skip(1).collect();
    let (mut pairs, mut errors) = (0, Vec::new());
    for row in rows {
        let [mode, context, before, bits] = row.split('\t').collect::<Vec<_>>()[..] else {
            panic!("{row}");
        };
        let word_break = match mode {
            "break-all" => WordBreakMode::BreakAll,
            "keep-all" => WordBreakMode::KeepAll,
            _ => WordBreakMode::Normal,
        };
        let (left, right) = context.split_at(context.len() / 2);
        let sample = |after: &&str| [left, before, after, right].concat();
        let samples: Vec<String> = chars.iter().map(sample).collect();
        let text = samples.join("\n");
        let mode_of_space = WhiteSpaceMode::PreLine;
        let mut input = paragraph(&text, "Ahem", 10.0, 10.0, mode_of_space, word_break);
        if mode == "strict" {
            input.style.line_break = LineBreakMode::Strict;
        } else {
            input.style.line_break = LineBreakMode::Normal;
        }
        // 글꼴에 없는 글자도 나뉘는 자리는 같다. 글리프를 확인하기 전의 배치를 쓴다.
        let built = engine.build_parley_layout(
            &input,
            Vec::new(),
            crate::engine::line_breaks::BreakPurpose::Lines,
        );
        let BuiltParleyLayout {
            normalized,
            mut layout,
            ..
        } = built.unwrap();
        assert_eq!(normalized.text, text);
        layout.break_all_lines(Some(1.0));
        let starts: BTreeSet<_> = layout.lines().map(|line| line.text_range().start).collect();
        let mut start = 0;
        for (index, (sample, after)) in samples.iter().zip(&chars).enumerate() {
            let split = start + left.len() + before.len();
            let actual = starts.contains(&split);
            let bit = u8::from_str_radix(&bits[index / 4..=index / 4], 16).unwrap();
            let expected = bit >> (3 - index % 4) & 1 == 1;
            if actual != expected {
                errors.push(format!("{mode} {context} {before:?} {after:?} {expected}"));
            }
            start += sample.len() + 1;
            pairs += 1;
        }
    }
    assert!(
        errors.is_empty(),
        "{}건\n{}",
        errors.len(),
        errors.join("\n")
    );
    assert_eq!(pairs, 121_200);
}
