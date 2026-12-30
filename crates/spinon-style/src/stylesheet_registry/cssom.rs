use super::{
    AllowImportRules, Arc, MediaList, Origin, QuirksMode, SharedRwLock, Stylesheet, Url,
    UrlExtraData, acquire_standard_stylo_preferences, initialize_stylo_preferences,
};
use cssparser::ToCss;
use style::shared_lock::{SharedRwLockReadGuard, ToCssWithGuard};
use style::stylesheets::{CssRule, CssRuleTypes, RulesMutateError, StylesheetInDocument};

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
    let _preferences = acquire_standard_stylo_preferences();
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
    let _preferences = acquire_standard_stylo_preferences();
    initialize_stylo_preferences();
    let lock = SharedRwLock::new();
    let sheet = parse(source, &lock).ok_or(CssomInsertError::InvalidState)?;
    let guard = lock.read();
    let contents = sheet.contents(&guard);
    let rules = contents.rules.read_with(&guard);
    // Chrome은 @charset을 CSSOM 규칙으로 받지 않는다. 번호 오류가 구문 오류보다 앞선다.
    if index > rules.0.len() {
        return Err(CssomInsertError::IndexSize);
    }
    let mut parser = cssparser::Parser::new(input);
    if matches!(parser.next(), Ok(cssparser::Token::AtKeyword(name)) if name.eq_ignore_ascii_case("charset"))
    {
        return Err(CssomInsertError::Syntax);
    }
    let rule = rules
        .parse_rule_for_insert(
            &lock,
            input,
            contents,
            index,
            CssRuleTypes::default(),
            None,
            None,
            AllowImportRules::No,
        )
        .map_err(|error| match error {
            RulesMutateError::Syntax => CssomInsertError::Syntax,
            RulesMutateError::IndexSize => CssomInsertError::IndexSize,
            RulesMutateError::HierarchyRequest => CssomInsertError::HierarchyRequest,
            RulesMutateError::InvalidState => CssomInsertError::InvalidState,
        })?;
    serialize(&rule, &guard).ok_or(CssomInsertError::InvalidState)
}

#[cfg(test)]
mod tests {
    use super::*;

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
