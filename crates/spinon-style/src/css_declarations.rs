//! CSS 원문의 선언을 차례로 읽습니다.

use cssparser::{
    AtRuleParser, CowRcStr, DeclarationParser, ParseError, Parser, ParserState,
    QualifiedRuleParser, RuleBodyItemParser, RuleBodyParser, StyleSheetParser, Token,
};

const MAX_NESTED_RULE_DEPTH: usize = 64;

/// 원문에 적힌 선언 하나입니다.
pub(crate) struct Declaration<'a> {
    pub(crate) name: &'a str,
    /// 선언이 시작하는 자리
    pub(crate) start: &'a ParserState,
    /// 선언을 담은 규칙의 선택자. `style` 속성에는 없다.
    pub(crate) selectors: Option<&'a str>,
}

/// 원문을 읽으면서 만나는 것을 받습니다.
pub(crate) trait Visitor {
    /// 선언과, 값을 읽을 파서를 받습니다.
    fn declaration(&mut self, _: &Declaration<'_>, _: &mut Parser<'_>) {}

    /// `@` 뒤의 이름과, 블록 앞의 조건을 읽을 파서를 받습니다.
    fn at_rule(&mut self, _: &str, _: &mut Parser<'_>) {}
}

/// 선언만 읽습니다.
struct Declarations<F>(F);

impl<F: FnMut(&Declaration<'_>, &mut Parser<'_>)> Visitor for Declarations<F> {
    fn declaration(&mut self, declaration: &Declaration<'_>, input: &mut Parser<'_>) {
        (self.0)(declaration, input);
    }
}

/// 스타일시트나 `style` 속성에 있는 선언을 모두 넘깁니다. 규칙이 너무 깊게 겹쳐 다 읽지 못하면 `false`입니다.
pub(crate) fn visit_declarations(
    source: &str,
    is_stylesheet: bool,
    visit: impl FnMut(&Declaration<'_>, &mut Parser<'_>),
) -> bool {
    visit_css(source, is_stylesheet, &mut Declarations(visit))
}

/// 스타일시트나 `style` 속성을 처음부터 읽습니다. 규칙이 너무 깊게 겹쳐 다 읽지 못하면 `false`입니다.
pub(crate) fn visit_css(source: &str, is_stylesheet: bool, visitor: &mut dyn Visitor) -> bool {
    let mut scanner = Scanner {
        visitor,
        selectors: Vec::new(),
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

struct Scanner<'a> {
    visitor: &'a mut dyn Visitor,
    /// 지금 읽는 규칙의 선택자. 안쪽 규칙이 뒤에 있다.
    selectors: Vec<String>,
    depth: usize,
    is_too_deep: bool,
}

impl Scanner<'_> {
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

impl<'i> DeclarationParser<'i> for Scanner<'_> {
    type Declaration = ();
    type Error = ();

    fn parse_value(
        &mut self,
        name: CowRcStr<'i>,
        input: &mut Parser<'i>,
        start: &ParserState,
    ) -> Result<(), ParseError<()>> {
        let declaration = Declaration {
            name: &name,
            start,
            selectors: self.selectors.last().map(String::as_str),
        };
        self.visitor.declaration(&declaration, input);
        drain(input)
    }
}

impl<'i> AtRuleParser<'i> for Scanner<'_> {
    type Prelude = ();
    type AtRule = ();
    type Error = ();

    fn parse_prelude(
        &mut self,
        name: CowRcStr<'i>,
        input: &mut Parser<'i>,
    ) -> Result<(), ParseError<()>> {
        self.visitor.at_rule(&name, input);
        drain(input)
    }

    fn parse_block(
        &mut self,
        _: (),
        _: &ParserState,
        input: &mut Parser<'i>,
    ) -> Result<(), ParseError<()>> {
        self.nested(input, |scanner, input| {
            // 규칙 안에 있는 `@media`에는 선언이 바로 들어갈 수 있다.
            if scanner.selectors.is_empty() {
                for _ in StyleSheetParser::new(input, scanner) {}
            } else {
                for _ in RuleBodyParser::new(input, scanner) {}
            }
        })
    }
}

impl<'i> QualifiedRuleParser<'i> for Scanner<'_> {
    type Prelude = String;
    type QualifiedRule = ();
    type Error = ();

    fn parse_prelude(&mut self, input: &mut Parser<'i>) -> Result<String, ParseError<()>> {
        let from = input.position();
        drain(input)?;
        Ok(input.slice_from(from).to_owned())
    }

    fn parse_block(
        &mut self,
        selectors: String,
        _: &ParserState,
        input: &mut Parser<'i>,
    ) -> Result<(), ParseError<()>> {
        self.selectors.push(selectors);
        let result = self.nested(
            input,
            |scanner, input| {
                for _ in RuleBodyParser::new(input, scanner) {}
            },
        );
        self.selectors.pop();
        result
    }
}

impl RuleBodyItemParser<'_, (), ()> for Scanner<'_> {
    fn parse_declarations(&self) -> bool {
        true
    }

    fn parse_qualified(&self) -> bool {
        true
    }
}
