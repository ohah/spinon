use super::{
    AllowImportRules, Arc, MediaList, Origin, QuirksMode, SharedRwLock, Stylesheet, Url,
    UrlExtraData, initialize_stylo_preferences,
};
use crate::stylo_dom::acquire_cssom_preferences;
use cssparser::ToCss;
use style::shared_lock::{SharedRwLockReadGuard, ToCssWithGuard};
use style::stylesheets::{
    CssRule, CssRuleType, CssRuleTypes, CssRules, RulesMutateError, StylesheetInDocument,
};

fn parse_media(source: &str) -> Option<MediaList> {
    initialize_stylo_preferences();
    let base = UrlExtraData::from(Url::parse("https://spinon.invalid/document.html").ok()?);
    let mut context = style::parser::ParserContext::new(
        Origin::Author,
        &base,
        None,
        style_traits::ParsingMode::DEFAULT,
        QuirksMode::NoQuirks,
        Default::default(),
        None,
        None,
        Default::default(),
    );
    let mut parser = cssparser::Parser::new(source);
    Some(MediaList::parse(&mut context, &mut parser))
}

/// HTML의 조건을 CSS 본문과 분리해 계산한다. 본문 파서의 규칙 경계를 바꾸지 않는다.
pub fn cssom_media_matches(source: &str, viewport: crate::CssViewport) -> Option<bool> {
    viewport.validate().ok()?;
    let _preferences = acquire_cssom_preferences();
    let list = parse_media(source)?;
    Some(crate::stylo_dom::media_applies(&list, viewport))
}

/// 쉼표가 포함된 함수와 잘못된 항목을 매체 질의 파서의 복구 규칙으로 분리한다.
pub fn cssom_media_queries(source: &str) -> Option<Vec<String>> {
    let _preferences = acquire_cssom_preferences();
    let list = parse_media(source)?;
    Some(
        list.media_queries
            .iter()
            .map(style_traits::ToCss::to_css_string)
            .collect(),
    )
}

mod tree;
pub use tree::{CssomContext, CssomGroup, CssomRow, cssom_rule_tree, cssom_tree_for_insert};

/// 최상위 CSS 규칙 하나의 유형과 표기, 스타일 규칙인 경우의 선택자다.
#[derive(Debug, Eq, PartialEq)]
pub struct CssomRule {
    pub kind: u16,
    pub text: String,
    pub selector: Option<String>,
}

fn parse(source: &str, lock: &SharedRwLock) -> Option<Stylesheet> {
    Some(Stylesheet::from_str(
        source,
        UrlExtraData::from(Url::parse("https://spinon.invalid/document.html").ok()?),
        Origin::Author,
        Arc::new(lock.wrap(MediaList::empty())),
        lock.clone(),
        None,
        None,
        QuirksMode::NoQuirks,
        AllowImportRules::No,
    ))
}

fn serialize(rule: &CssRule, guard: &SharedRwLockReadGuard) -> Option<CssomRule> {
    let mut text = String::new();
    rule.to_css(guard, &mut text).ok()?;
    let selector = if let CssRule::Style(style) = rule {
        Some(style.read_with(guard).selectors.to_css_string())
    } else {
        None
    };
    let kind = rule.rule_type() as u16;
    Some(CssomRule {
        kind: if kind < 16 { kind } else { 0 },
        text,
        selector,
    })
}

/// 렌더링용 변환을 적용하기 전의 원래 규칙을 읽는다. 외부 시트는 불러오지 않는다.
pub fn cssom_rules(source: &str) -> Option<Vec<CssomRule>> {
    let _preferences = acquire_cssom_preferences();
    initialize_stylo_preferences();
    let lock = SharedRwLock::new();
    let sheet = parse(source, &lock)?;
    let guard = lock.read();
    let rules = sheet.contents(&guard).rules.read_with(&guard);
    rules.0.iter().map(|rule| serialize(rule, &guard)).collect()
}

/// 위치 오류, 구문 오류, 계층 위반과 현재 시트 상태에 따른 거절을 구분한다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CssomInsertError {
    IndexSize,
    Syntax,
    HierarchyRequest,
    InvalidState,
}

/// 하나의 규칙만 받아 위치와 계층을 함께 검사한다. 오류를 복구하는 전체 시트 파싱과 구별한다.
pub fn cssom_rule_for_insert(
    source: &str,
    index: usize,
    input: &str,
) -> Result<CssomRule, CssomInsertError> {
    parse_for_insert(source, index, input, CssomContext::Sheet, serialize)
}

fn parse_for_insert<T>(
    source: &str,
    index: usize,
    input: &str,
    context: CssomContext,
    convert: impl FnOnce(&CssRule, &SharedRwLockReadGuard) -> Option<T>,
) -> Result<T, CssomInsertError> {
    let _preferences = acquire_cssom_preferences();
    initialize_stylo_preferences();
    let lock = SharedRwLock::new();
    let sheet = parse(source, &lock).ok_or(CssomInsertError::InvalidState)?;
    let guard = lock.read();
    let contents = sheet.contents(&guard);
    let empty = CssRules(Vec::new());
    // 자식 위치는 현재 목록을 가진 V8에서 확인한다. 파서에는 부모 문맥과 이름공간을 넘긴다.
    let (rules, index, types, relative) = match context {
        CssomContext::Sheet | CssomContext::Constructed => (
            contents.rules.read_with(&guard),
            index,
            CssRuleTypes::default(),
            None,
        ),
        CssomContext::Style => (
            &empty,
            0,
            CssRuleType::Style.into(),
            Some(CssRuleType::Style),
        ),
        CssomContext::Scope => (
            &empty,
            0,
            CssRuleType::Scope.into(),
            Some(CssRuleType::Scope),
        ),
        CssomContext::Group => (&empty, 0, CssRuleType::Media.into(), None),
    };
    // 번호 오류가 구문 오류보다 앞선다. 생성 시트에서는 @import의 위치와 무관하게 구문 오류다.
    if index > rules.0.len() {
        return Err(CssomInsertError::IndexSize);
    }
    let mut parser = cssparser::Parser::new(input);
    if matches!(parser.next(), Ok(cssparser::Token::AtKeyword(name)) if name.eq_ignore_ascii_case("charset") || (context == CssomContext::Constructed && name.eq_ignore_ascii_case("import")))
    {
        return Err(CssomInsertError::Syntax);
    }
    let rule = rules
        .parse_rule_for_insert(
            &lock,
            input,
            contents,
            index,
            types,
            relative,
            None,
            AllowImportRules::No,
        )
        .map_err(|error| match error {
            RulesMutateError::Syntax => CssomInsertError::Syntax,
            RulesMutateError::IndexSize => CssomInsertError::IndexSize,
            RulesMutateError::HierarchyRequest => CssomInsertError::HierarchyRequest,
            RulesMutateError::InvalidState => CssomInsertError::InvalidState,
        })?;
    if context == CssomContext::Style
        && !matches!(
            rule,
            CssRule::Style(_)
                | CssRule::Media(_)
                | CssRule::Supports(_)
                | CssRule::Container(_)
                | CssRule::Scope(_)
                | CssRule::StartingStyle(_)
                | CssRule::NestedDeclarations(_)
        )
    {
        return Err(CssomInsertError::HierarchyRequest);
    }
    convert(&rule, &guard).ok_or(CssomInsertError::InvalidState)
}

/// CSSStyleRule의 선택자 하나를 해당 시트의 이름공간으로 해석한다.
/// 전체 규칙을 만들어 파싱하면 선택자 뒤의 선언 블록까지 허용할 수 있다.
pub fn cssom_selector(namespaces: &str, input: &str) -> Option<String> {
    cssom_selector_in(namespaces, input, CssomContext::Sheet)
}

pub fn cssom_selector_in(namespaces: &str, input: &str, context: CssomContext) -> Option<String> {
    use selectors::parser::SelectorList;
    use style::selector_parser::SelectorParser;

    let _preferences = acquire_cssom_preferences();
    initialize_stylo_preferences();
    let lock = SharedRwLock::new();
    let sheet = parse(namespaces, &lock)?;
    let guard = lock.read();
    let contents = sheet.contents(&guard);
    let parser = SelectorParser {
        stylesheet_origin: Origin::Author,
        namespaces: &contents.namespaces,
        url_data: &contents.url_data,
        for_supports_rule: false,
    };
    let mut tokens = cssparser::Parser::new(input);
    let list = SelectorList::parse(&parser, &mut tokens, tree::relative(context)).ok()?;
    tokens.expect_exhausted().ok()?;
    Some(tree::selector_text(&list, context))
}

/// 시트에서 직렬화한 스타일 규칙의 선언과 중첩 부분을 분리한다.
/// 중괄호를 기준으로 자르면 선택자와 선언 값 안의 문자열이 깨진다.
pub fn cssom_rule_parts(namespaces: &str, input: &str) -> Option<(String, String)> {
    let _preferences = acquire_cssom_preferences();
    initialize_stylo_preferences();
    let lock = SharedRwLock::new();
    let sheet = parse(&format!("{namespaces}\n{input}"), &lock)?;
    let guard = lock.read();
    let rules = sheet.contents(&guard).rules.read_with(&guard);
    let (CssRule::Style(rule), prefix) = rules.0.split_last()? else {
        return None;
    };
    if !prefix.iter().all(|r| matches!(r, CssRule::Namespace(..))) {
        return None;
    }
    let style = rule.read_with(&guard);
    let mut declarations = String::new();
    style
        .block
        .read_with(&guard)
        .to_css(&mut declarations)
        .ok()?;
    let mut children = String::new();
    if let Some(list) = &style.rules {
        let nested = list.read_with(&guard);
        if !nested.is_empty() {
            nested
                .to_css_block_without_opening(&guard, &mut children)
                .ok()?;
        }
    }
    Some((declarations, children))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn media_list_display_and_matching_share_the_same_parser() {
        let viewport = crate::CssViewport::C04_FIXTURE;
        for (text, expected, applies) in [
            ("", "", true),
            (" \t\n", "", true),
            ("PRINT", "print", false),
            ("???", "not all", false),
            (
                "screen and (min-width: 800px)",
                "screen and (min-width: 800px)",
                true,
            ),
            ("(max-width: 799px)", "(max-width: 799px)", false),
            ("print, screen", "print, screen", true),
            ("(orientation: portrait)", "(orientation: portrait)", false),
        ] {
            assert_eq!(
                cssom_media_queries(text).unwrap().join(", "),
                expected,
                "{text}"
            );
            assert_eq!(cssom_media_matches(text, viewport), Some(applies), "{text}");
        }
        let invalid = crate::CssViewport {
            width_css_px: f32::NAN,
            ..viewport
        };
        assert_eq!(cssom_media_matches("screen", invalid), None);
    }

    #[test]
    fn rule_selector_consumes_the_entire_input_with_its_own_namespaces() {
        let ns = r#"@namespace x url("urn:x");"#;
        assert_eq!(cssom_selector(ns, " x|p , b ").as_deref(), Some("x|p, b"));
        assert_eq!(
            cssom_selector("", r#"[title="}"]"#).as_deref(),
            Some(r#"[title="}"]"#)
        );
        for bad in [
            "",
            ",b",
            "a,",
            "p; b",
            "a{}",
            "a{width:0} b",
            "x|p",
            ":not(",
        ] {
            assert_eq!(cssom_selector("", bad), None, "{bad}");
        }
    }

    #[test]
    fn rule_parts_keep_nested_rules_and_quoted_delimiters() {
        let (css, tail) = cssom_rule_parts(
            "",
            r#"[title="}"] { width: 12px; --token: "}"; & > b { height: 14px } }"#,
        )
        .unwrap();
        assert!(
            css.contains("width: 12px;") && css.contains(r#""}""#),
            "{css:?}"
        );
        assert!(!css.contains("height"));
        assert!(
            tail.contains("height: 14px;") && tail.ends_with('}'),
            "{tail:?}"
        );
        assert_eq!(cssom_rule_parts("", "a{} b{}"), None);
        assert_eq!(cssom_rule_parts("", "@media screen{}"), None);
        assert_eq!(
            cssom_rule_parts(r#"@namespace x url("urn:x");"#, "x|a{}"),
            Some((String::new(), String::new()))
        );
    }

    #[test]
    fn single_rule_edit_checks_syntax_before_accepting_the_candidate() {
        for invalid in ["", "bad", "a{} b{}", "p{};", "@charset \"utf-8\";"] {
            assert_eq!(
                cssom_rule_for_insert("", 0, invalid),
                Err(CssomInsertError::Syntax),
                "{invalid}"
            );
        }
        assert_eq!(
            cssom_rule_for_insert("p{}", 2, "?"),
            Err(CssomInsertError::IndexSize)
        );
        assert_eq!(
            cssom_rule_for_insert("p{}", 1, "/*a*/ b{} /*x*/")
                .unwrap()
                .text,
            "b { }"
        );
        assert!(cssom_rule_for_insert("", 0, "@import 'a.css';").is_err());
        let source = r#"@namespace x url("urn:x"); p { width: 20px }"#;
        assert_eq!(
            cssom_rule_for_insert(source, 0, r#"@namespace y url("urn:y");"#),
            Err(CssomInsertError::InvalidState)
        );
        assert_eq!(
            cssom_rule_for_insert(source, 0, "b{}"),
            Err(CssomInsertError::HierarchyRequest)
        );
        assert_eq!(
            cssom_rule_for_insert("p{}", 1, "@media screen{div{ color:red }}")
                .unwrap()
                .kind,
            4
        );
    }

    #[test]
    fn cssom_rules_preserve_order_and_delimiters_in_strings() {
        let rules = cssom_rules(
            r#"/* } */p{width:20px;color:red} #a, b{height:8px}
            [title="}"] { --name: ";{"; }
            @media screen { p { height: 6px; } }
            @layer x { .box { width: 4px; } }"#,
        )
        .unwrap();
        assert_eq!(
            rules.iter().map(|rule| rule.kind).collect::<Vec<_>>(),
            [1, 1, 1, 4, 0]
        );
        assert_eq!(rules[0].text, "p { width: 20px; color: red; }");
        assert_eq!(rules[1].selector.as_deref(), Some("#a, b"));
        assert!(rules[2].text.contains(r#"";{""#));
        assert!(rules[3].selector.is_none());
        assert!(cssom_rules("").unwrap().is_empty());
    }
}
