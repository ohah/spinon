use cssparser::Parser;

use super::css_profile::{
    is_invalid_fixed_px_gap_declaration_diagnostic,
    is_invalid_root_html_grid_self_alignment_declaration_diagnostic,
    is_invalid_root_html_named_grid_declaration_diagnostic,
    is_invalid_root_html_negative_fraction_track_diagnostic,
};

/// Stylo가 이미 버린 선언 중 기본 HTML에서 이전 선언으로 복귀하는 경우입니다. Chrome도 읽지 않는 선언입니다.
pub(crate) fn ignored_inline_diagnostic(message: &str) -> bool {
    crate::prefixed_css::is_for_another_browser(message)
        || invalid_image_declaration(message)
        || is_invalid_fixed_px_gap_declaration_diagnostic(message)
        || is_invalid_root_html_negative_fraction_track_diagnostic(message)
        || is_invalid_root_html_grid_self_alignment_declaration_diagnostic(message)
}

pub(crate) fn ignored_author_diagnostic(message: &str) -> bool {
    ignored_inline_diagnostic(message)
        || is_invalid_root_html_named_grid_declaration_diagnostic(message)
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
