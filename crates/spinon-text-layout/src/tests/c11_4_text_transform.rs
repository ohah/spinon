use crate::{
    LigatureMode, LineBreakMode, ParagraphInput, ParagraphStyle, TextDirection, TextLayoutEngine,
    TextSource, TextTransformMode, WhiteSpaceMode, WordBreakMode,
};

const NOTO_KR: &[u8] =
    include_bytes!("../../../../tests/fixtures/resources/c15/c15-3/NotoSansKR-VF.ttf");

fn paragraph(text: &str, text_transform: TextTransformMode) -> ParagraphInput {
    ParagraphInput {
        node: spinon_core::NodeId::new(1).unwrap(),
        sources: vec![TextSource {
            is_line_break: false,
            node: spinon_core::NodeId::new(2).unwrap(),
            inline_ancestors: Vec::new(),
            text: text.to_owned(),
        }],
        style: ParagraphStyle {
            font_family: "Noto Sans KR".to_owned(),
            font_size: 10.0,
            line_height: 10.0,
            line_height_is_normal: false,
            font_weight: 400.0,
            font_style: crate::FontStyleMode::Normal,
            white_space: WhiteSpaceMode::Normal,
            word_break: WordBreakMode::Normal,
            direction: TextDirection::Ltr,
            line_break: LineBreakMode::Normal,
            ligatures: LigatureMode::Normal,
            text_transform,
            ..ParagraphStyle::default()
        },
        inline_styles: Default::default(),
        inline_run_styles: Default::default(),
    }
}

fn engine() -> TextLayoutEngine {
    let mut engine = TextLayoutEngine::new_without_system_fonts();
    engine.register_font("Noto Sans KR", NOTO_KR).unwrap();
    engine
}

fn close_to(actual: f32, expected: f32, label: &str) {
    assert!(
        (actual - expected).abs() <= 0.03125,
        "{label}: expected {expected}, got {actual} CSS px"
    );
}

#[test]
fn c114_text_transform_changes_layout_only_ascii_and_preserves_source_ranges() {
    for (mode, expected_text, min_inline, max_inline) in [
        (TextTransformMode::None, "IIII ii", 11.734375, 19.46875),
        (TextTransformMode::Uppercase, "IIII II", 11.734375, 19.84375),
        (TextTransformMode::Lowercase, "iiii ii", 11.0, 18.71875),
    ] {
        let mut engine = engine();
        let input = paragraph("IIII ii", mode);
        let original_source = input.sources[0].text.clone();
        let intrinsic = engine.intrinsic_inline_sizes(&input).unwrap();
        close_to(intrinsic.min_content(), min_inline, "min-content");
        close_to(intrinsic.max_content(), max_inline, "max-content");
        close_to(intrinsic.min_content_height(), 20.0, "min-content height");
        close_to(intrinsic.max_content_height(), 10.0, "max-content height");

        let layout = engine.layout_paragraph(&input, 120.0).unwrap();
        assert_eq!(layout.text_transform, mode);
        assert_eq!(layout.text, expected_text);
        assert_eq!(input.sources[0].text, original_source);
        assert_eq!(input.sources[0].text, "IIII ii");
        assert_eq!(layout.sources.len(), 7);
        for (index, source) in layout.sources.iter().enumerate() {
            assert_eq!(source.node, spinon_core::NodeId::new(2).unwrap());
            assert_eq!(source.source_utf16, index..index + 1);
            assert_eq!(source.paragraph_utf8, index..index + 1);
        }
        assert_eq!(layout.lines.len(), 1);
        close_to(
            layout.lines[0].advance,
            max_inline,
            "max-content line advance",
        );
    }
}

#[test]
fn c114_text_transform_keeps_collapsed_space_source_mapping_one_to_one() {
    let mut engine = engine();
    let input = paragraph("II   ii", TextTransformMode::Lowercase);
    let layout = engine.layout_paragraph(&input, 120.0).unwrap();

    assert_eq!(layout.text, "ii ii");
    assert_eq!(input.sources[0].text, "II   ii");
    assert_eq!(layout.sources.len(), 7);
    for (index, source) in layout.sources[2..5].iter().enumerate() {
        assert_eq!(source.source_utf16, index + 2..index + 3);
        assert_eq!(source.paragraph_utf8, 2..3);
    }
    assert_eq!(layout.sources[5].source_utf16, 5..6);
    assert_eq!(layout.sources[5].paragraph_utf8, 3..4);
}

#[test]
fn c114_text_transform_capitalize_uses_ascii_space_word_boundaries_and_preserves_ranges() {
    let mut engine = engine();
    for (source, expected, min_content, max_content) in [
        ("iiii ii", "Iiii Ii", 11.1875, 19.09375),
        ("iIII ii", "IIII Ii", 11.734375, 19.65625),
        ("ii   ii", "Ii Ii", 5.6875, 13.59375),
    ] {
        let input = paragraph(source, TextTransformMode::Capitalize);
        let original = input.sources[0].text.clone();
        let intrinsic = engine.intrinsic_inline_sizes(&input).unwrap();
        close_to(
            intrinsic.min_content(),
            min_content,
            "capitalize min-content",
        );
        close_to(
            intrinsic.max_content(),
            max_content,
            "capitalize max-content",
        );

        let layout = engine.layout_paragraph(&input, 120.0).unwrap();
        assert_eq!(layout.text_transform, TextTransformMode::Capitalize);
        assert_eq!(layout.text, expected);
        assert_eq!(input.sources[0].text, original);
        assert_eq!(layout.sources.len(), source.chars().count());
        for (index, mapped) in layout.sources.iter().enumerate() {
            assert_eq!(mapped.node, spinon_core::NodeId::new(2).unwrap());
            assert_eq!(mapped.source_utf16, index..index + 1);
            let expected_paragraph_range = if source == "ii   ii" {
                match index {
                    0 => 0..1,
                    1 => 1..2,
                    2..=4 => 2..3,
                    5 => 3..4,
                    6 => 4..5,
                    _ => unreachable!(),
                }
            } else {
                index..index + 1
            };
            assert_eq!(mapped.paragraph_utf8, expected_paragraph_range);
        }
    }
}

#[test]
fn c114_text_transform_capitalize_rejects_non_letter_ascii_and_other_whitespace() {
    for source in [
        "hello-world",
        "hello1",
        "hello\tworld",
        "hello\nworld",
        "İi",
    ] {
        let mut engine = engine();
        let input = paragraph(source, TextTransformMode::Capitalize);
        assert_eq!(
            engine.layout_paragraph(&input, 120.0),
            Err(crate::TextLayoutError::UnsupportedTextTransformProfile(
                input.node
            )),
            "unsupported capitalize source {source:?}"
        );
    }
}

#[cfg(not(feature = "c11-4-text-transform-unicode-fixture-test"))]
#[test]
fn capitalize_english_locale_alone_does_not_enable_unicode_fixtures() {
    let mut engine = engine();
    for source in ["ßeta", "well-known", "49ers"] {
        let mut input = paragraph(source, TextTransformMode::Capitalize);
        input.style.locale = Some("en".to_owned());
        assert_eq!(
            engine.layout_paragraph(&input, 120.0),
            Err(crate::TextLayoutError::UnsupportedTextTransformProfile(
                input.node
            )),
            "{source:?}"
        );
    }
}

#[test]
fn c114_text_transform_fails_closed_for_non_ascii_and_inline_sources() {
    let mut engine = engine();
    let mut non_ascii = paragraph("İi", TextTransformMode::Lowercase);
    assert_eq!(
        engine.layout_paragraph(&non_ascii, 120.0),
        Err(crate::TextLayoutError::UnsupportedTextTransformProfile(
            non_ascii.node
        ))
    );

    let mut inline = paragraph("II", TextTransformMode::Uppercase);
    inline.sources[0]
        .inline_ancestors
        .push(spinon_core::NodeId::new(3).unwrap());
    assert_eq!(
        engine.intrinsic_inline_sizes(&inline),
        Err(crate::TextLayoutError::UnsupportedTextTransformProfile(
            inline.node
        ))
    );

    let mut capitalize_inline = paragraph("II ii", TextTransformMode::Capitalize);
    capitalize_inline.sources[0]
        .inline_ancestors
        .push(spinon_core::NodeId::new(3).unwrap());
    assert_eq!(
        engine.intrinsic_inline_sizes(&capitalize_inline),
        Err(crate::TextLayoutError::UnsupportedTextTransformProfile(
            capitalize_inline.node
        ))
    );

    non_ascii.style.text_transform = TextTransformMode::None;
    let layout = engine.layout_paragraph(&non_ascii, 120.0).unwrap();
    assert_eq!(layout.text, "İi");
}

#[cfg(feature = "c11-4-text-transform-unicode-fixture-test")]
#[test]
fn c114_text_transform_full_width_runs_before_intrinsic_sizing_and_preserves_ranges() {
    for (source, expected_source_count) in [("AB 12", 5), ("AB   12", 7)] {
        let mut input = paragraph(source, TextTransformMode::FullWidth);
        input.style.locale = Some("ja".to_owned());
        input.style.line_break = LineBreakMode::Strict;
        let mut engine = engine();
        let original = input.sources[0].text.clone();
        let intrinsic = engine.intrinsic_inline_sizes(&input).unwrap();
        close_to(intrinsic.min_content(), 20.0, "full-width min-content");
        close_to(intrinsic.max_content(), 50.0, "full-width max-content");
        close_to(
            intrinsic.min_content_height(),
            20.0,
            "full-width min-content height",
        );
        close_to(
            intrinsic.max_content_height(),
            10.0,
            "full-width max-content height",
        );

        let layout = engine.layout_paragraph(&input, 120.0).unwrap();
        assert_eq!(layout.text_transform, TextTransformMode::FullWidth);
        assert_eq!(input.style.word_break, WordBreakMode::Normal);
        assert_eq!(layout.text, "ＡＢ　１２");
        assert_eq!(input.sources[0].text, original);
        assert_eq!(layout.sources.len(), expected_source_count);
        assert_eq!(layout.lines.len(), 1);
        close_to(layout.lines[0].advance, 50.0, "full-width line advance");

        if source == "AB 12" {
            for (index, mapped) in layout.sources.iter().enumerate() {
                assert_eq!(mapped.source_utf16, index..index + 1);
                assert_eq!(mapped.paragraph_utf8, index * 3..(index + 1) * 3);
            }

            let wrapped = engine.layout_paragraph(&input, 20.0).unwrap();
            assert_eq!(wrapped.text, "ＡＢ　１２");
            assert_eq!(input.style.word_break, WordBreakMode::Normal);
            assert_eq!(wrapped.lines.len(), 2);
            for line in &wrapped.lines {
                close_to(line.advance, 20.0, "full-width min-content line");
            }
        } else {
            for mapped in &layout.sources[2..5] {
                assert_eq!(mapped.paragraph_utf8, 6..9);
            }
        }
    }
}

#[cfg(feature = "c11-4-text-transform-unicode-fixture-test")]
#[test]
fn c114_text_transform_full_width_rejects_unlisted_sources_and_non_japanese_locale() {
    for source in ["A 12", "AB 1", "AB-12", "ab 12", "ＡＢ　１２"] {
        let mut input = paragraph(source, TextTransformMode::FullWidth);
        input.style.locale = Some("ja".to_owned());
        input.style.line_break = LineBreakMode::Strict;
        let mut engine = engine();
        assert_eq!(
            engine.layout_paragraph(&input, 120.0),
            Err(crate::TextLayoutError::UnsupportedTextTransformProfile(
                input.node
            )),
            "unsupported full-width source {source:?}"
        );
    }

    let mut wrong_language = paragraph("AB 12", TextTransformMode::FullWidth);
    wrong_language.style.locale = Some("en".to_owned());
    wrong_language.style.line_break = LineBreakMode::Strict;
    let mut engine = engine();
    assert_eq!(
        engine.intrinsic_inline_sizes(&wrong_language),
        Err(crate::TextLayoutError::UnsupportedTextTransformProfile(
            wrong_language.node
        ))
    );

    let mut wrong_word_break = paragraph("AB 12", TextTransformMode::FullWidth);
    wrong_word_break.style.locale = Some("ja".to_owned());
    wrong_word_break.style.word_break = WordBreakMode::BreakAll;
    wrong_word_break.style.line_break = LineBreakMode::Strict;
    assert_eq!(
        engine.intrinsic_inline_sizes(&wrong_word_break),
        Err(crate::TextLayoutError::UnsupportedTextTransformProfile(
            wrong_word_break.node
        ))
    );

    let mut wrong_line_break = paragraph("AB 12", TextTransformMode::FullWidth);
    wrong_line_break.style.locale = Some("ja".to_owned());
    wrong_line_break.style.line_break = LineBreakMode::Normal;
    assert_eq!(
        engine.intrinsic_inline_sizes(&wrong_line_break),
        Err(crate::TextLayoutError::UnsupportedTextTransformProfile(
            wrong_line_break.node
        ))
    );

    let mut split = paragraph("AB 12", TextTransformMode::FullWidth);
    split.style.locale = Some("ja".to_owned());
    split.style.line_break = LineBreakMode::Strict;
    split.sources.push(split.sources[0].clone());
    assert_eq!(
        engine.intrinsic_inline_sizes(&split),
        Err(crate::TextLayoutError::UnsupportedTextTransformProfile(
            split.node
        ))
    );
}

#[cfg(feature = "c11-4-text-transform-unicode-fixture-test")]
#[test]
fn c114_text_transform_full_size_kana_maps_all_script_groups_before_intrinsic_sizing() {
    for (source, expected) in [
        ("ぁぃぅぇぉっゃゅょゎ", "あいうえおつやゆよわ"),
        ("ァィゥェォッャュョヮ", "アイウエオツヤユヨワ"),
        ("ｧｨｩｪｫｯｬｭｮ", "ｱｲｳｴｵﾂﾔﾕﾖ"),
        ("𛄲𛅐𛅑𛅒𛅕𛅤𛅥𛅦𛅧", "こゐゑをコヰヱヲン"),
        ("あカンABC 12", "あカンABC 12"),
    ] {
        let mut input = paragraph(source, TextTransformMode::FullSizeKana);
        input.style.locale = Some("ja".to_owned());
        input.style.line_break = LineBreakMode::Strict;
        let original_source = input.sources[0].text.clone();
        let mut engine = engine();

        let actual_intrinsic = engine.intrinsic_inline_sizes(&input).unwrap();
        let mut expected_input = paragraph(expected, TextTransformMode::None);
        expected_input.style.locale = Some("ja".to_owned());
        expected_input.style.line_break = LineBreakMode::Strict;
        let expected_intrinsic = engine.intrinsic_inline_sizes(&expected_input).unwrap();
        close_to(
            actual_intrinsic.min_content(),
            expected_intrinsic.min_content(),
            "full-size-kana min-content",
        );
        close_to(
            actual_intrinsic.max_content(),
            expected_intrinsic.max_content(),
            "full-size-kana max-content",
        );

        let layout = engine.layout_paragraph(&input, 240.0).unwrap();
        assert_eq!(layout.text_transform, TextTransformMode::FullSizeKana);
        assert_eq!(layout.text, expected, "source {source:?}");
        assert_eq!(input.sources[0].text, original_source);
        assert_eq!(input.sources[0].text, source);

        let output_characters = expected.chars().collect::<Vec<_>>();
        let source_characters = source.chars().collect::<Vec<_>>();
        assert_eq!(layout.sources.len(), output_characters.len(), "{source:?}");
        let mut source_utf16_start = 0;
        let mut output_utf8_start = 0;
        for ((source_character, output_character), mapped) in source_characters
            .iter()
            .zip(output_characters.iter())
            .zip(layout.sources.iter())
        {
            let source_utf16_end = source_utf16_start + source_character.len_utf16();
            let output_utf8_end = output_utf8_start + output_character.len_utf8();
            assert_eq!(mapped.source_utf16, source_utf16_start..source_utf16_end);
            assert_eq!(mapped.paragraph_utf8, output_utf8_start..output_utf8_end);
            source_utf16_start = source_utf16_end;
            output_utf8_start = output_utf8_end;
        }
    }
}

#[cfg(feature = "c11-4-text-transform-unicode-fixture-test")]
#[test]
fn c114_text_transform_full_size_kana_rejects_out_of_profile_inputs() {
    let mut wrong_language = paragraph("ぁぃぅぇぉっゃゅょゎ", TextTransformMode::FullSizeKana);
    wrong_language.style.locale = Some("en".to_owned());
    wrong_language.style.line_break = LineBreakMode::Strict;
    let mut engine = engine();
    assert_eq!(
        engine.intrinsic_inline_sizes(&wrong_language),
        Err(crate::TextLayoutError::UnsupportedTextTransformProfile(
            wrong_language.node
        ))
    );

    let mut wrong_direction = paragraph("ぁぃぅぇぉっゃゅょゎ", TextTransformMode::FullSizeKana);
    wrong_direction.style.locale = Some("ja".to_owned());
    wrong_direction.style.line_break = LineBreakMode::Strict;
    wrong_direction.style.direction = TextDirection::Rtl;
    assert_eq!(
        engine.intrinsic_inline_sizes(&wrong_direction),
        Err(crate::TextLayoutError::UnsupportedTextTransformProfile(
            wrong_direction.node
        ))
    );

    let mut wrong_whitespace = paragraph("ぁぃぅぇぉっゃゅょゎ", TextTransformMode::FullSizeKana);
    wrong_whitespace.style.locale = Some("ja".to_owned());
    wrong_whitespace.style.line_break = LineBreakMode::Strict;
    wrong_whitespace.style.white_space = WhiteSpaceMode::Pre;
    assert_eq!(
        engine.intrinsic_inline_sizes(&wrong_whitespace),
        Err(crate::TextLayoutError::UnsupportedTextTransformProfile(
            wrong_whitespace.node
        ))
    );

    let mut wrong_word_break = paragraph("ぁぃぅぇぉっゃゅょゎ", TextTransformMode::FullSizeKana);
    wrong_word_break.style.locale = Some("ja".to_owned());
    wrong_word_break.style.line_break = LineBreakMode::Strict;
    wrong_word_break.style.word_break = WordBreakMode::BreakAll;
    assert_eq!(
        engine.intrinsic_inline_sizes(&wrong_word_break),
        Err(crate::TextLayoutError::UnsupportedTextTransformProfile(
            wrong_word_break.node
        ))
    );

    let mut wrong_line_break = paragraph("ぁぃぅぇぉっゃゅょゎ", TextTransformMode::FullSizeKana);
    wrong_line_break.style.locale = Some("ja".to_owned());
    assert_eq!(
        engine.intrinsic_inline_sizes(&wrong_line_break),
        Err(crate::TextLayoutError::UnsupportedTextTransformProfile(
            wrong_line_break.node
        ))
    );

    let mut unlisted = paragraph("ぁぃ!", TextTransformMode::FullSizeKana);
    unlisted.style.locale = Some("ja".to_owned());
    unlisted.style.line_break = LineBreakMode::Strict;
    assert_eq!(
        engine.intrinsic_inline_sizes(&unlisted),
        Err(crate::TextLayoutError::UnsupportedTextTransformProfile(
            unlisted.node
        ))
    );

    let mut split = paragraph("ぁぃぅぇぉっゃゅょゎ", TextTransformMode::FullSizeKana);
    split.style.locale = Some("ja".to_owned());
    split.style.line_break = LineBreakMode::Strict;
    split.sources.push(split.sources[0].clone());
    assert_eq!(
        engine.intrinsic_inline_sizes(&split),
        Err(crate::TextLayoutError::UnsupportedTextTransformProfile(
            split.node
        ))
    );
}

#[cfg(not(feature = "c11-4-text-transform-unicode-fixture-test"))]
#[test]
fn c114_text_transform_full_width_requires_the_opt_in_fixture_feature() {
    let input = paragraph("AB 12", TextTransformMode::FullWidth);
    let mut engine = engine();
    assert_eq!(
        engine.layout_paragraph(&input, 120.0),
        Err(crate::TextLayoutError::UnsupportedTextTransformProfile(
            input.node
        ))
    );
}

#[cfg(not(feature = "c11-4-text-transform-unicode-fixture-test"))]
#[test]
fn c114_text_transform_full_size_kana_requires_the_opt_in_fixture_feature() {
    let input = paragraph("ぁぃぅぇぉっゃゅょゎ", TextTransformMode::FullSizeKana);
    let mut engine = engine();
    assert_eq!(
        engine.layout_paragraph(&input, 120.0),
        Err(crate::TextLayoutError::UnsupportedTextTransformProfile(
            input.node
        ))
    );
}
