//! CSS 원문의 선언을 차례로 읽습니다.

use cssparser::{
    AtRuleParser, CowRcStr, DeclarationParser, ParseError, Parser, ParserState,
    QualifiedRuleParser, RuleBodyItemParser, RuleBodyParser, StyleSheetParser, Token,
};

const MAX_NESTED_RULE_DEPTH: usize = 64;

/// 선언의 이름과, 값을 읽을 파서, 선언이 시작하는 자리를 받습니다.
pub(crate) type Visit<'a> = dyn FnMut(&str, &mut Parser<'_>, &ParserState) + 'a;

/// 스타일시트나 `style` 속성에 있는 선언을 모두 넘깁니다. 규칙이 너무 깊게 겹쳐 다 읽지 못하면 `false`입니다.
pub(crate) fn visit_declarations(source: &str, is_stylesheet: bool, visit: &mut Visit<'_>) -> bool {
    let mut scanner = Scanner {
        visit,
        depth: 0,
        is_too_deep: false,
    };
    let mut input = Parser::new(source);
    if is_stylesheet {
        for _ in StyleSheetParser::new(&mut input, &mut scanner) {}
    } else {
        for _ in RuleBodyParser::new(&mut input, &mut scanner) {}
    }
    !scanner.is_too_deep
}

/// 남은 값을 모두 읽습니다.
pub(crate) fn drain(input: &mut Parser<'_>) -> Result<(), ParseError<()>> {
    while !input.is_exhausted() {
        match input.next_including_whitespace_and_comments()? {
            Token::Function(_)
            | Token::ParenthesisBlock
            | Token::CurlyBracketBlock
            | Token::SquareBracketBlock => input.parse_nested_block(drain)?,
            _ => {}
        }
    }
    Ok(())
}

struct Scanner<'a, 'b> {
    visit: &'a mut Visit<'b>,
    depth: usize,
    is_too_deep: bool,
}

impl Scanner<'_, '_> {
    fn nested(
        &mut self,
        input: &mut Parser<'_>,
        scan: impl FnOnce(&mut Self, &mut Parser<'_>),
    ) -> Result<(), ParseError<()>> {
        if self.depth >= MAX_NESTED_RULE_DEPTH {
            self.is_too_deep = true;
            return drain(input);
        }
        self.depth += 1;
        scan(self, input);
        self.depth -= 1;
        Ok(())
    }
}

impl<'i> DeclarationParser<'i> for Scanner<'_, '_> {
    type Declaration = ();
    type Error = ();

    fn parse_value(
        &mut self,
        name: CowRcStr<'i>,
        input: &mut Parser<'i>,
        start: &ParserState,
    ) -> Result<(), ParseError<()>> {
        (self.visit)(&name, input, start);
        drain(input)
    }
}

impl<'i> AtRuleParser<'i> for Scanner<'_, '_> {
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
        self.nested(
            input,
            |scanner, input| {
                for _ in StyleSheetParser::new(input, scanner) {}
            },
        )
    }
}

impl<'i> QualifiedRuleParser<'i> for Scanner<'_, '_> {
    type Prelude = ();
    type QualifiedRule = ();
    type Error = ();

    fn parse_prelude(&mut self, input: &mut Parser<'i>) -> Result<(), ParseError<()>> {
        drain(input)
    }

    fn parse_block(
        &mut self,
        _: (),
        _: &ParserState,
        input: &mut Parser<'i>,
    ) -> Result<(), ParseError<()>> {
        self.nested(
            input,
            |scanner, input| {
                for _ in RuleBodyParser::new(input, scanner) {}
            },
        )
    }
}

impl RuleBodyItemParser<'_, (), ()> for Scanner<'_, '_> {
    fn parse_declarations(&self) -> bool {
        true
    }

    fn parse_qualified(&self) -> bool {
        true
    }
}
