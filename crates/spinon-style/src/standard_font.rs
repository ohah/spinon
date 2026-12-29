//! 한 세션에서 기본값으로 쓸 글꼴 이름을 CSS 구문과 구별한다.

use style::properties::style_structs::Font;
use style::values::computed::font::{
    FamilyName, FontFamily, FontFamilyList, FontFamilyNameSyntax, SingleFontFamily,
};
use style::{ArcSlice, Atom};

/// 호스트가 지정한 한 글꼴의 이름이다. 일반 글꼴 키워드와 같은 이름도 실제 이름으로 처리한다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CssStandardFont {
    bytes: [u8; Self::MAX_BYTES],
    len: u8,
}

impl CssStandardFont {
    /// 환경 snapshot에 복사해 보관할 UTF-8 이름의 최대 바이트 수다.
    pub const MAX_BYTES: usize = 64;

    /// 빈 이름, 앞뒤 공백, 제어 문자, 길이 초과는 거부한다. 내부 공백은 보존한다.
    pub fn new(name: &str) -> Option<Self> {
        if name.is_empty()
            || name.len() > Self::MAX_BYTES
            || name.trim() != name
            || name.chars().any(char::is_control)
        {
            return None;
        }
        let mut bytes = [0; Self::MAX_BYTES];
        bytes[..name.len()].copy_from_slice(name.as_bytes());
        Some(Self {
            bytes,
            len: name.len() as u8,
        })
    }

    /// 호스트가 제공한 글꼴 이름을 원문 그대로 돌려준다.
    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.bytes[..self.len as usize])
            .expect("생성할 때 UTF-8 원문을 복사했다")
    }

    pub(crate) fn initial_font(&self) -> Font {
        let name = self.as_str();
        let family = SingleFontFamily::FamilyName(FamilyName {
            name: Atom::from(name),
            syntax: syntax(name),
        });
        let mut font = Font::initial_values();
        font.font_family = FontFamily {
            families: FontFamilyList {
                list: ArcSlice::from_iter(std::iter::once(family)),
            },
            is_system_font: false,
            is_initial: true,
        };
        font.compute_font_hash();
        font
    }
}

// 단일 식별자로 그대로 읽을 수 있는 이름만 따옴표 없이 출력한다.
fn syntax(name: &str) -> FontFamilyNameSyntax {
    let mut ident = String::new();
    cssparser::serialize_identifier(name, &mut ident).expect("문자열에 기록한다");
    if ident != name
        || matches!(
            name.to_ascii_lowercase().as_str(),
            "initial"
                | "inherit"
                | "unset"
                | "revert"
                | "revert-layer"
                | "default"
                | "serif"
                | "sans-serif"
                | "monospace"
                | "cursive"
                | "fantasy"
                | "system-ui"
                | "ui-serif"
                | "ui-sans-serif"
                | "ui-monospace"
                | "ui-rounded"
                | "emoji"
                | "math"
                | "fangsong"
                | "-moz-fixed"
                | "-webkit-body"
        )
    {
        FontFamilyNameSyntax::Quoted
    } else {
        FontFamilyNameSyntax::Identifiers
    }
}

#[cfg(test)]
mod tests {
    use super::CssStandardFont;

    #[test]
    fn standard_font_rejects_ambiguous_or_overlong_input() {
        let exact = "한".repeat(21) + "a";
        assert_eq!(CssStandardFont::new(&exact).unwrap().as_str(), exact);
        for s in [
            "",
            " ",
            " a",
            "a ",
            "a\0b",
            "a\nb",
            "a\u{7f}",
            &(exact + "a"),
        ] {
            assert_eq!(CssStandardFont::new(s), None);
        }
    }
}
