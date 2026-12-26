//! 스타일 엔진이 읽지 못하지만, 지금 그리는 화면이 Chrome과 같은 선언을 찾습니다.
//!
//! 엔진이 모르는 이름은 두 가지입니다. Chrome도 모르는 이름은 Chrome처럼 버립니다. Chrome이 아는 이름 가운데 화면을
//! 바꾸는 것은 [`DRAWN`]에 적고, 있어도 화면이 같은 값만 받습니다. 여기에 없는 이름은 인쇄와 SVG, 폼 컨트롤, 아직
//! 없는 스크립트 기능처럼 지금 그리는 화면과 관계없는 것입니다.

use cssparser::{ParseError, Parser, Token};

use crate::{css_declarations::visit_declarations, prefixed_css::is_plain};

/// Chrome 159가 화면에 반영하지만 엔진이 읽지 못하는 속성과, 있어도 화면이 같은 값입니다. 접두사가 붙은 이름은
/// `prefixed_css`에 있습니다.
const DRAWN: &[(&str, &[&str])] = &[
    ("border-shape", &["none"]),
    ("column-count", &["auto"]),
    ("column-height", &["auto"]),
    ("column-rule", &["0", "0px", "none"]),
    ("column-rule-style", &["none"]),
    ("column-width", &["auto"]),
    ("columns", &["auto", "auto auto"]),
    ("container", &["none"]),
    ("container-type", &["normal"]),
    ("content-visibility", &["visible"]),
    ("counter-set", &["none"]),
    ("font-optical-sizing", &["auto"]),
    ("font-palette", &["normal"]),
    (
        "font-synthesis",
        &["style weight", "weight style", "weight style small-caps"],
    ),
    ("font-synthesis-style", &["auto"]),
    ("font-variant-emoji", &["normal"]),
    ("font-variation-settings", &["normal"]),
    ("hyphenate-character", &["auto"]),
    ("hyphens", &["manual"]),
    ("image-orientation", &["from-image"]),
    ("initial-letter", &["normal"]),
    ("interactivity", &["auto"]),
    ("margin-trim", &["none"]),
    ("object-view-box", &["none"]),
    ("offset", &["none"]),
    ("offset-position", &["auto", "normal"]),
    ("overlay", &["none"]),
    ("position-try", &["none"]),
    ("resize", &["none"]),
    ("row-rule", &["0", "0px", "none"]),
    ("row-rule-style", &["none"]),
    ("rule", &["0", "0px", "none"]),
    ("rule-style", &["none"]),
    ("scroll-axis-lock", &["auto"]),
    ("scroll-initial-target", &["none"]),
    ("scroll-marker-group", &["none"]),
    ("scroll-snap-type", &["none"]),
    ("text-autospace", &["no-autospace"]),
    ("text-box", &["none", "normal"]),
    ("text-box-trim", &["none"]),
    // `auto`와 `none`은 엔진이 아는 이름으로 바꿔 읽는다.
    ("text-decoration-skip-ink", &[]),
    ("text-emphasis", &["none"]),
    ("text-emphasis-style", &["none"]),
    ("text-fit", &["none"]),
    ("text-size-adjust", &["100%", "auto", "none"]),
    ("text-spacing-trim", &["normal"]),
    ("text-wrap", &["auto", "stable", "wrap"]),
    ("text-wrap-style", &["auto", "stable"]),
    ("writing-mode", &["horizontal-tb"]),
];

/// 아직 그리지 않는 폼 컨트롤입니다. 보이는 문서에 있으면 요소를 거부하므로 이 요소에만 쓰는 선언은 화면과 관계없습니다.
const CONTROLS: [&str; 5] = ["input", "meter", "progress", "select", "textarea"];

/// 엔진이 읽지 못해도 화면이 같은 선언이 시작하는 줄과 열입니다. 엔진이 아는 이름도 섞여 있을 수 있습니다.
pub(crate) fn unused_declarations(source: &str, is_stylesheet: bool) -> Vec<(u32, u32)> {
    let mut found = Vec::new();
    visit_declarations(source, is_stylesheet, |declaration, input| {
        let name = declaration.name.to_ascii_lowercase();
        // Chrome은 `-epub-`로 시작하는 옛 이름 몇 가지를 읽는다.
        let is_known_prefix = ["-webkit-", "-epub-"]
            .iter()
            .any(|prefix| name.starts_with(prefix));
        let known = DRAWN.binary_search_by_key(&name.as_str(), |(known, _)| known);
        let is_unused = match known {
            Ok(index) => {
                declaration.selectors.is_some_and(is_only_for_controls)
                    || is_plain(input, DRAWN[index].1)
            }
            Err(_) => !is_known_prefix,
        };
        if is_unused {
            let place = declaration.start.source_location();
            found.push((place.line, place.column));
        }
    });
    found
}

/// 쉼표로 나눈 선택자가 모두 폼 컨트롤이나 고칠 수 있는 글을 가리키는지 여부입니다. 둘 다 아직 없습니다.
pub(crate) fn is_only_for_controls(selectors: &str) -> bool {
    all_controls(&mut Parser::new(selectors))
}

fn all_controls(input: &mut Parser<'_>) -> bool {
    let (mut is_all, mut is_control) = (true, false);
    // 결합자 뒤의 첫 조각이 가리키는 요소를 정한다.
    let (mut is_start, mut is_after_colon) = (true, false);
    while let Ok(token) = input.next_including_whitespace().cloned() {
        let after_colon = std::mem::take(&mut is_after_colon);
        let own = match token {
            Token::Comma => {
                is_all &= is_control;
                (is_control, is_start) = (false, true);
                continue;
            }
            Token::WhiteSpace(_) => {
                is_start = true;
                continue;
            }
            Token::Delim('>' | '+' | '~') => {
                (is_control, is_start) = (false, true);
                continue;
            }
            _ if !is_start => continue,
            Token::Colon => {
                is_after_colon = true;
                continue;
            }
            Token::Ident(name) => {
                !after_colon
                    && CONTROLS
                        .iter()
                        .any(|known| name.eq_ignore_ascii_case(known))
            }
            Token::Function(name) if after_colon => {
                let is_list = ["is", "where"]
                    .iter()
                    .any(|known| name.eq_ignore_ascii_case(known));
                let inner =
                    input.parse_nested_block(|inner| Ok::<_, ParseError<()>>(all_controls(inner)));
                is_list && inner.unwrap_or(false)
            }
            Token::SquareBracketBlock => {
                let name = input.parse_nested_block(|inner| {
                    Ok::<_, ParseError<()>>(
                        inner
                            .expect_ident()?
                            .eq_ignore_ascii_case("contenteditable"),
                    )
                });
                name.unwrap_or(false)
            }
            _ => false,
        };
        (is_control, is_start) = (own, false);
    }
    is_all && is_control
}

#[cfg(test)]
mod tests;
