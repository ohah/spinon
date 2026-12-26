use cssparser::Parser;

use super::css_profile::{
    is_invalid_fixed_px_gap_declaration_diagnostic,
    is_invalid_root_html_grid_self_alignment_declaration_diagnostic,
    is_invalid_root_html_named_grid_declaration_diagnostic,
    is_invalid_root_html_negative_fraction_track_diagnostic,
};

/// Stylo가 이미 버린 선언 중 기본 HTML에서 이전 선언으로 복귀하는 경우입니다. Chrome도 읽지 않는 선언입니다.
pub(crate) fn ignored_inline_diagnostic(message: &str) -> bool {
    message.ends_with(super::UNUSED)
        || crate::prefixed_css::is_for_another_browser(message)
        || invalid_image_declaration(message)
        || is_invalid_fixed_px_gap_declaration_diagnostic(message)
        || is_invalid_root_html_negative_fraction_track_diagnostic(message)
        || is_invalid_root_html_grid_self_alignment_declaration_diagnostic(message)
}

pub(crate) fn ignored_author_diagnostic(message: &str) -> bool {
    ignored_inline_diagnostic(message)
        || is_ignored_rule(message)
        || is_invalid_root_html_named_grid_declaration_diagnostic(message)
}

/// 화면을 바꾸지만 아직 받지 못하는 규칙입니다. Chrome이 모르는 규칙과 인쇄나 전환에만 쓰는 규칙은 넣지 않습니다.
const UNDRAWN_RULES: [&str; 7] = [
    "container",
    "counter-style",
    "font-face",
    "function",
    "import",
    "namespace",
    "scope",
];

/// Chrome도 버리거나 지금 화면과 관계없어서 넘어갈 규칙의 진단인지 여부입니다. 알 수 없는 미디어 조건은 스타일 엔진도
/// Chrome처럼 틀리다고 답합니다.
fn is_ignored_rule(message: &str) -> bool {
    if message.starts_with("Invalid media rule:") {
        return true;
    }
    // 다른 규칙 안에 적은 규칙은 선언의 오류로 알려 준다.
    let starts = [
        "Invalid rule: '@",
        "Unsupported rule: '@",
        "Unsupported property declaration: '@",
    ];
    let rule = starts.iter().find_map(|start| message.strip_prefix(start));
    rule.is_some_and(|rule| {
        let end = rule.find(|char: char| !(char.is_ascii_alphanumeric() || char == '-'));
        let name = &rule[..end.unwrap_or(rule.len())];
        !UNDRAWN_RULES
            .iter()
            .any(|known| name.eq_ignore_ascii_case(known))
    })
}

fn invalid_image_declaration(message: &str) -> bool {
    // 고정된 Stylo의 값 오류만 다룬다. 파서 한도나 다른 속성의 진단은 보존한다.
    let Some(declaration) = message
        .strip_prefix("Unsupported property declaration: '")
        .and_then(|s| s.strip_suffix("', OtherInvalidValue"))
    else {
        return false;
    };
    let mut parser = Parser::new(declaration);
    let Ok(name) = parser.expect_ident() else {
        return false;
    };
    (name.eq_ignore_ascii_case("object-position") || name.eq_ignore_ascii_case("image-rendering"))
        && parser.expect_colon().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_sampling_and_position_diagnostics_require_an_exact_name_and_value_error() {
        for value in [
            "object-position:left right",
            "IMAGE-RENDERING /**/:invalid",
            r"image-\72 endering:4",
            "OBJECT-POSITION /**/:top 2px right !important;",
            r"object-\70 osition:bottom 2px center",
        ] {
            let message = format!("Unsupported property declaration: '{value}', OtherInvalidValue");
            assert!(ignored_inline_diagnostic(&message));
            assert!(ignored_author_diagnostic(&message));
        }
        for message in [
            "Unsupported property declaration: 'object-position:right 2px center', too many nested blocks",
            "Unsupported property declaration: 'object-position:invalid', found unexpected token",
            "Unsupported property declaration: 'object-position-x:0', OtherInvalidValue",
            "Unsupported property declaration: 'image-rendering-x:0', OtherInvalidValue",
            "Unsupported property declaration: 'image-rendering:bogus', too many nested blocks",
            "Unsupported property declaration: 'image-rendering bogus', OtherInvalidValue",
            "Unsupported property declaration: 'object-position left right', OtherInvalidValue",
            "Unsupported property declaration: 'object-fit:left right', OtherInvalidValue",
            "Unsupported property declaration: 'content:\"object-position:foo\"', OtherInvalidValue",
            "Unsupported property declaration: '--object-position:foo', OtherInvalidValue",
        ] {
            assert!(!ignored_inline_diagnostic(message));
            assert!(!ignored_author_diagnostic(message));
        }
    }
}
