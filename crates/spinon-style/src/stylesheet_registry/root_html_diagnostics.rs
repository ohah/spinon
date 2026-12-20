use cssparser::Parser;

use super::css_profile::{
    is_invalid_fixed_px_gap_declaration_diagnostic,
    is_invalid_root_html_grid_self_alignment_declaration_diagnostic,
    is_invalid_root_html_named_grid_declaration_diagnostic,
    is_invalid_root_html_negative_fraction_track_diagnostic,
};

/// Stylo가 이미 버린 선언 중 기본 HTML에서 이전 선언으로 복귀하는 경우입니다.
pub(crate) fn ignored_inline_diagnostic(message: &str) -> bool {
    invalid_object_position(message)
        || is_invalid_fixed_px_gap_declaration_diagnostic(message)
        || is_invalid_root_html_negative_fraction_track_diagnostic(message)
        || is_invalid_root_html_grid_self_alignment_declaration_diagnostic(message)
}

pub(crate) fn ignored_author_diagnostic(message: &str) -> bool {
    ignored_inline_diagnostic(message)
        || is_invalid_root_html_named_grid_declaration_diagnostic(message)
}

fn invalid_object_position(message: &str) -> bool {
    // 고정된 Stylo의 값 오류만 다룬다. 파서 한도나 다른 속성의 진단은 보존한다.
    let Some(declaration) = message
        .strip_prefix("Unsupported property declaration: '")
        .and_then(|s| s.strip_suffix("', OtherInvalidValue"))
    else {
        return false;
    };
    let mut parser = Parser::new(declaration);
    parser.expect_ident_matching("object-position").is_ok() && parser.expect_colon().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_position_diagnostic_requires_an_exact_name_and_value_error() {
        for value in [
            "object-position:left right",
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
