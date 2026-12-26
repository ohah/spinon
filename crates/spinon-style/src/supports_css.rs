//! `@supports`가 묻는 선언을 그릴 수 있는지에 따라 스타일 엔진의 답을 정합니다.
//!
//! 엔진은 읽을 수 있는 선언이면 그리지 못해도 맞다고 답한다. 그러면 페이지가 준비한 대체 모양 대신 오류로 끝난다. 그릴 수
//! 있으면 언제나 맞는 사용자 지정 속성으로, 그릴 수 없으면 언제나 틀린 이름으로 바꾼다. 원문에서의 자리는 달라지지 않는다.

use cssparser::{Parser, Token};

use crate::css_declarations::{Visitor, visit_css};

/// 기본 HTML에서 아직 그리지 못하는 가상 요소입니다.
const UNDRAWN_PARTS: [&str; 2] = ["::first-letter", "::marker"];

/// 엔진이 읽을 글로 바꿉니다. `is_drawn`은 `이름:값`을 받아 그릴 수 있는지 답합니다.
pub(crate) fn for_engine(source: String, is_drawn: &dyn Fn(&str) -> bool) -> String {
    if !source.to_ascii_lowercase().contains("@supports") {
        return source;
    }
    let mut conditions = Conditions {
        is_drawn,
        edits: Vec::new(),
    };
    visit_css(&source, true, &mut conditions);
    let mut css = String::with_capacity(source.len());
    let mut read = 0;
    for (start, text) in conditions.edits {
        css.push_str(&source[read..start]);
        css.push_str(text);
        read = start + text.len();
    }
    css.push_str(&source[read..]);
    css
}

struct Conditions<'a> {
    is_drawn: &'a dyn Fn(&str) -> bool,
    /// 바꿀 바이트의 시작과, 덮어쓸 글
    edits: Vec<(usize, &'static str)>,
}

impl Visitor for Conditions<'_> {
    fn at_rule(&mut self, name: &str, prelude: &mut Parser<'_>) {
        if name.eq_ignore_ascii_case("supports") {
            self.condition(prelude);
        }
    }
}

impl Conditions<'_> {
    fn condition(&mut self, input: &mut Parser<'_>) {
        loop {
            input.skip_whitespace();
            let at = input.position().byte_index();
            let is_selector = match input.next() {
                Ok(Token::ParenthesisBlock) => false,
                Ok(Token::Function(name)) if name.eq_ignore_ascii_case("selector") => true,
                Ok(_) => continue,
                Err(_) => return,
            };
            let _ = input.parse_nested_block(|input| {
                if is_selector {
                    self.selector(input, at);
                } else {
                    self.declaration_or_group(input);
                }
                Ok::<_, cssparser::ParseError<()>>(())
            });
        }
    }

    fn declaration_or_group(&mut self, input: &mut Parser<'_>) {
        input.skip_whitespace();
        let start = input.state();
        let from = input.position();
        let name = match input.next() {
            Ok(Token::Ident(name)) => Some(name.starts_with("--")),
            _ => None,
        };
        let is_declaration = name.is_some() && matches!(input.next(), Ok(Token::Colon));
        input.reset(&start);
        if !is_declaration {
            self.condition(input);
            return;
        }
        if name == Some(true) {
            return;
        }
        while input.next().is_ok() {}
        let is_drawn = (self.is_drawn)(input.slice_from(from));
        self.edits
            .push((from.byte_index(), if is_drawn { "--" } else { "x" }));
    }

    /// 함수의 이름을 바꾸면 엔진은 조건을 모른다고 보고 틀리다고 답한다.
    fn selector(&mut self, input: &mut Parser<'_>, at: usize) {
        let from = input.position();
        while input.next().is_ok() {}
        let selector = input.slice_from(from).to_ascii_lowercase();
        if UNDRAWN_PARTS.iter().any(|part| selector.contains(part)) {
            self.edits.push((at, "x"));
        }
    }
}

#[cfg(test)]
mod tests;
