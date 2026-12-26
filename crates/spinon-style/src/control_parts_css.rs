//! 폼 컨트롤의 안쪽을 가리키는 `::-webkit-` 가상 요소를 스타일 엔진에 전합니다.
//!
//! 엔진은 모르는 가상 요소가 하나라도 있으면 규칙 전체를 버린다. Chrome은 이런 이름을 언제나 올바른 선택자로 보고, 같은
//! 목록에 있는 다른 선택자의 규칙은 그대로 적용한다. 폼 컨트롤을 아직 그리지 않으므로, 아무것도 가리키지 않는 같은 길이의
//! 선택자로 바꾼다. 그런 선택자만 있는 규칙은 내용도 지운다.

use std::ops::Range;

use cssparser::{
    AtRuleParser, CowRcStr, ParseError, Parser, ParserState, QualifiedRuleParser, StyleSheetParser,
    Token,
};

use crate::css_declarations::drain;

/// 지금 그리는 화면을 바꾸거나 따로 다루는 이름입니다. 스크롤 막대와 상자의 크기를 바꾸는 손잡이가 있습니다.
const DRAWN: [&str; 2] = ["-webkit-resizer", "-webkit-scrollbar"];
const NOTHING: &str = ":not(*)";

/// 폼 컨트롤의 안쪽을 가리키는 선택자를 바꿉니다. 원문에서의 줄과 열은 달라지지 않습니다.
pub(crate) fn for_engine(source: String) -> String {
    if !source.to_ascii_lowercase().contains("::-webkit-") {
        return source;
    }
    let mut parts = ControlParts(Vec::new());
    for _ in StyleSheetParser::new(&mut Parser::new(&source), &mut parts) {}
    let mut css = String::with_capacity(source.len());
    let mut read = 0;
    for Hidden { range, text } in parts.0 {
        css.push_str(&source[read..range.start]);
        css.push_str(text);
        // 줄은 그대로 두고 나머지는 빈칸으로 바꾼다.
        let rest = source[range.start + text.len()..range.end].chars();
        for char in rest {
            match char {
                '\n' | '\r' | '\u{c}' => css.push(char),
                _ => css.extend(std::iter::repeat_n(' ', char.len_utf16())),
            }
        }
        read = range.end;
    }
    css.push_str(&source[read..]);
    css
}

struct ControlParts(Vec<Hidden>);

/// 원문에서 지울 바이트와, 그 앞쪽에 대신 적을 글입니다.
struct Hidden {
    range: Range<usize>,
    text: &'static str,
}

impl<'i> QualifiedRuleParser<'i> for ControlParts {
    /// 모든 선택자가 폼 컨트롤의 안쪽을 가리키는지 여부
    type Prelude = bool;
    type QualifiedRule = ();
    type Error = ();

    fn parse_prelude(&mut self, input: &mut Parser<'i>) -> Result<bool, ParseError<()>> {
        // 이어진 쌍점이 시작한 자리와 개수
        let (mut start, mut colons) = (0, 0);
        let (mut is_all, mut is_part) = (true, false);
        while !input.is_exhausted() {
            let at = input.position().byte_index();
            let is_block = match input.next_including_whitespace()? {
                Token::Colon => {
                    if colons == 0 {
                        start = at;
                    }
                    colons += 1;
                    continue;
                }
                Token::Ident(name) if colons == 2 && is_control_part(name) => {
                    let end = input.position().byte_index();
                    self.0.push(Hidden {
                        range: start..end,
                        text: NOTHING,
                    });
                    is_part = true;
                    false
                }
                Token::Comma => {
                    is_all &= is_part;
                    is_part = false;
                    false
                }
                Token::Function(_)
                | Token::ParenthesisBlock
                | Token::CurlyBracketBlock
                | Token::SquareBracketBlock => true,
                _ => false,
            };
            colons = 0;
            if is_block {
                input.parse_nested_block(drain)?;
            }
        }
        Ok(is_all && is_part)
    }

    fn parse_block(
        &mut self,
        is_hidden: bool,
        _: &ParserState,
        input: &mut Parser<'i>,
    ) -> Result<(), ParseError<()>> {
        let start = input.position().byte_index();
        drain(input)?;
        if is_hidden {
            self.0.push(Hidden {
                range: start..input.position().byte_index(),
                text: "",
            });
        }
        Ok(())
    }
}

impl<'i> AtRuleParser<'i> for ControlParts {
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

fn is_control_part(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    name.starts_with("-webkit-") && !DRAWN.iter().any(|drawn| name.starts_with(drawn))
}

#[cfg(test)]
mod tests;
