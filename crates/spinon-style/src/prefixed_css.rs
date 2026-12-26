//! 제조사 접두사가 붙은 선언을 Chrome처럼 다룹니다.

use cssparser::{
    AtRuleParser, CowRcStr, ParseError, Parser, ParserState, QualifiedRuleParser, StyleSheetParser,
    Token,
};

use crate::{
    css_declarations::{drain, visit_declarations},
    stylesheet_registry::CssParseDiagnostic,
    unread_css::is_only_for_controls,
};

/// Chrome 159가 화면에 반영하지만 스타일 엔진이 알리지 않고 버리는 속성과, 있어도 화면이 같은 값입니다.
///
/// 요소마다 기본값이 다른 여백과 테두리의 옛 이름에는 그런 값이 없습니다. 다른 속성이 있어야만 보이는 속성은
/// 적지 않습니다. 예를 들어 글자 외곽선의 색은 너비가 있어야 보이므로 너비만 확인합니다.
const DRAWN: &[(&str, &[&str])] = &[
    ("border-after", &[]),
    ("border-after-color", &[]),
    ("border-after-style", &[]),
    ("border-after-width", &[]),
    ("border-before", &[]),
    ("border-before-color", &[]),
    ("border-before-style", &[]),
    ("border-before-width", &[]),
    ("border-end", &[]),
    ("border-end-color", &[]),
    ("border-end-style", &[]),
    ("border-end-width", &[]),
    ("border-start", &[]),
    ("border-start-color", &[]),
    ("border-start-style", &[]),
    ("border-start-width", &[]),
    ("box-decoration-break", &["slice"]),
    ("box-reflect", &["none"]),
    ("column-break-after", &["auto"]),
    ("column-break-before", &["auto"]),
    ("column-break-inside", &["auto"]),
    ("column-count", &["auto"]),
    ("column-gap", &["normal"]),
    ("column-rule", &["none", "0"]),
    ("column-rule-style", &["none"]),
    ("column-span", &["none"]),
    ("column-width", &["auto"]),
    ("columns", &["auto"]),
    ("hyphenate-character", &["auto"]),
    ("line-break", &["auto"]),
    ("locale", &["auto"]),
    ("logical-height", &["auto"]),
    ("logical-width", &["auto"]),
    ("margin-after", &[]),
    ("margin-before", &[]),
    ("margin-end", &[]),
    ("margin-start", &[]),
    ("mask-box-image", &["none"]),
    ("mask-box-image-source", &["none"]),
    ("max-logical-height", &["none"]),
    ("max-logical-width", &["none"]),
    ("min-logical-height", &["0", "0px", "auto"]),
    ("min-logical-width", &["0", "0px", "auto"]),
    ("opacity", &["1"]),
    ("padding-after", &[]),
    ("padding-before", &[]),
    ("padding-end", &[]),
    ("padding-start", &[]),
    ("rtl-ordering", &["logical"]),
    ("ruby-position", &["before", "over"]),
    ("shape-outside", &["none"]),
    ("text-combine", &["none"]),
    ("text-emphasis", &["none"]),
    ("text-emphasis-style", &["none"]),
    ("text-orientation", &["mixed", "vertical-right"]),
    ("text-stroke", &["0", "0px"]),
    ("text-stroke-width", &["0", "0px"]),
    ("user-modify", &["read-only"]),
    ("writing-mode", &["horizontal-tb"]),
];

/// 어느 속성에서나 초기값이나 부모의 값을 쓰게 하는 말입니다.
const GLOBAL: [&str; 5] = ["inherit", "initial", "revert", "revert-layer", "unset"];

/// Chrome이 읽지 않는 접두사입니다.
const FOREIGN: [&str; 4] = ["-khtml-", "-moz-", "-ms-", "-o-"];

/// Chrome은 화면에 반영하지만 아직 그리지 못하는 선언입니다.
pub(crate) fn undrawn_declarations(source: &str, is_stylesheet: bool) -> Vec<CssParseDiagnostic> {
    let mut found = Vec::new();
    visit_declarations(source, is_stylesheet, |declaration, input| {
        let name = declaration.name.to_ascii_lowercase();
        let known = name.strip_prefix("-webkit-").and_then(|own| {
            let index = DRAWN.binary_search_by_key(&own, |(known, _)| known);
            index.ok().map(|index| DRAWN[index].1)
        });
        let is_unused = declaration.selectors.is_some_and(is_only_for_controls);
        // 변수에 담긴 `text`는 스타일 엔진이 아는 이름으로 바꾸지 못한다.
        let is_clip = matches!(name.as_str(), "background-clip" | "-webkit-background-clip");
        let is_undrawn = match known {
            Some(plain) => !is_unused && !is_plain(input, plain),
            None => is_clip && has_variable(input),
        };
        if is_undrawn {
            found.push(diagnostic(&name, declaration.start));
        }
    });
    found
}

fn has_variable(input: &mut Parser<'_>) -> bool {
    while let Ok(token) = input.next() {
        if matches!(token, Token::Function(name) if name.eq_ignore_ascii_case("var")) {
            return true;
        }
    }
    false
}

/// 화면이 달라지지 않는 값인지 여부입니다.
pub(crate) fn is_plain(input: &mut Parser<'_>, plain: &[&str]) -> bool {
    input.skip_whitespace();
    let start = input.position();
    let value = input.parse_until_before(cssparser::Delimiter::Bang, |value| {
        drain(value)?;
        Ok(value.slice_from(start).trim().to_ascii_lowercase())
    });
    value.is_ok_and(|value| {
        let is_global = !plain.is_empty() && GLOBAL.contains(&value.as_str());
        is_global || plain.contains(&value.as_str())
    })
}

/// 스크롤 막대를 숨기기만 하는 `::-webkit-scrollbar` 규칙이 시작하는 줄과 열입니다. 막대를 그리지 않으므로 화면이
/// Chrome과 같습니다. 막대의 폭이나 색을 바꾸는 규칙은 넣지 않습니다.
pub(crate) fn hidden_scrollbar_rules(source: &str) -> Vec<(u32, u32)> {
    let mut found = ScrollbarRules(Vec::new());
    for _ in StyleSheetParser::new(&mut Parser::new(source), &mut found) {}
    found.0
}

struct ScrollbarRules(Vec<(u32, u32)>);

impl<'i> QualifiedRuleParser<'i> for ScrollbarRules {
    /// 선택자가 모두 스크롤 막대를 가리키는지 여부
    type Prelude = bool;
    type QualifiedRule = ();
    type Error = ();

    fn parse_prelude(&mut self, input: &mut Parser<'i>) -> Result<bool, ParseError<()>> {
        // 선택자마다 끝에서 이어진 `::-webkit-scrollbar`의 토큰 수
        let (mut matched, mut is_all) = (0, true);
        while !input.is_exhausted() {
            let is_block = match input.next_including_whitespace()? {
                Token::Comma => {
                    is_all &= matched == 3;
                    matched = 0;
                    false
                }
                Token::Colon => {
                    matched = if matched == 1 { 2 } else { 1 };
                    false
                }
                Token::Ident(name) => {
                    let is_bar = name.eq_ignore_ascii_case("-webkit-scrollbar");
                    matched = if matched == 2 && is_bar { 3 } else { 0 };
                    false
                }
                Token::WhiteSpace(_) => {
                    matched = if matched == 3 { 3 } else { 0 };
                    false
                }
                Token::Function(_)
                | Token::ParenthesisBlock
                | Token::CurlyBracketBlock
                | Token::SquareBracketBlock => true,
                _ => {
                    matched = 0;
                    false
                }
            };
            if is_block {
                matched = 0;
                input.parse_nested_block(drain)?;
            }
        }
        Ok(is_all && matched == 3)
    }

    fn parse_block(
        &mut self,
        is_scrollbar: bool,
        start: &ParserState,
        input: &mut Parser<'i>,
    ) -> Result<(), ParseError<()>> {
        let from = input.position();
        drain(input)?;
        let mut is_hidden = is_scrollbar;
        let body = input.slice_from(from);
        visit_declarations(body, false, |declaration, input| {
            let values: &[&str] = match declaration.name.to_ascii_lowercase().as_str() {
                "display" => &["none"],
                "width" | "height" => &["0", "0px"],
                _ => &[],
            };
            is_hidden &= !values.is_empty() && is_plain(input, values);
        });
        if is_hidden {
            let location = start.source_location();
            self.0.push((location.line, location.column));
        }
        Ok(())
    }
}

impl<'i> AtRuleParser<'i> for ScrollbarRules {
    type Prelude = ();
    type AtRule = ();
    type Error = ();

    fn parse_prelude(
        &mut self,
        _: CowRcStr<'i>,
        input: &mut Parser<'i>,
    ) -> Result<(), ParseError<()>> {
        drain(input)
    }

    fn parse_block(
        &mut self,
        _: (),
        _: &ParserState,
        input: &mut Parser<'i>,
    ) -> Result<(), ParseError<()>> {
        for _ in StyleSheetParser::new(input, self) {}
        Ok(())
    }
}

fn diagnostic(name: &str, start: &ParserState) -> CssParseDiagnostic {
    let location = start.source_location();
    CssParseDiagnostic {
        line: location.line,
        column: location.column,
        message: format!("Unsupported property declaration: '{name}', UnknownProperty"),
    }
}

/// Chrome도 읽지 않는, 다른 브라우저만을 위한 선언이나 규칙이라서 생긴 진단인지 여부입니다.
pub(crate) fn is_for_another_browser(message: &str) -> bool {
    let source = ["Unsupported property declaration: '", "Invalid rule: '"]
        .iter()
        .find_map(|start| message.strip_prefix(start));
    // 따옴표 뒤에는 이유가 있다.
    let source = source.and_then(|rest| rest.rsplit_once("', "));
    source.is_some_and(|(source, _)| has_foreign_name(&mut Parser::new(source)))
}

fn has_foreign_name(input: &mut Parser<'_>) -> bool {
    let is_foreign = |name: &str| {
        let name = name.to_ascii_lowercase();
        FOREIGN.iter().any(|prefix| name.starts_with(prefix))
    };
    while let Ok(token) = input.next().cloned() {
        let is_block = matches!(
            token,
            Token::Function(_)
                | Token::ParenthesisBlock
                | Token::CurlyBracketBlock
                | Token::SquareBracketBlock
        );
        let is_named =
            matches!(&token, Token::Ident(name) | Token::Function(name) if is_foreign(name));
        let is_inside = is_block
            && input
                .parse_nested_block(|inner| {
                    Ok::<_, cssparser::ParseError<()>>(has_foreign_name(inner))
                })
                .unwrap_or(false);
        if is_named || is_inside {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests;
