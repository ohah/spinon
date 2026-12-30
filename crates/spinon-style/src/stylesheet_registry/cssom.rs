use super::{
    AllowImportRules, Arc, MediaList, Origin, QuirksMode, SharedRwLock, Stylesheet, Url,
    UrlExtraData, acquire_standard_stylo_preferences, initialize_stylo_preferences,
};
use cssparser::ToCss;
use style::shared_lock::ToCssWithGuard;
use style::stylesheets::{CssRule, StylesheetInDocument};

/// 최상위 CSS 규칙 하나의 유형과 표기, 스타일 규칙인 경우의 선택자다.
#[derive(Debug, Eq, PartialEq)]
pub struct CssomRule {
    pub kind: u16,
    pub text: String,
    pub selector: Option<String>,
}

/// 렌더링용 변환을 적용하기 전의 원래 규칙을 읽는다. 외부 시트는 불러오지 않는다.
pub fn cssom_rules(source: &str) -> Option<Vec<CssomRule>> {
    let _preferences = acquire_standard_stylo_preferences();
    initialize_stylo_preferences();
    let lock = SharedRwLock::new();
    let sheet = Stylesheet::from_str(
        source,
        UrlExtraData::from(Url::parse("https://spinon.invalid/document.html").ok()?),
        Origin::Author,
        Arc::new(lock.wrap(MediaList::empty())),
        lock.clone(),
        None,
        None,
        QuirksMode::NoQuirks,
        AllowImportRules::No,
    );
    let guard = lock.read();
    let rules = sheet.contents(&guard).rules.read_with(&guard);
    rules
        .0
        .iter()
        .map(|rule| {
            let mut text = String::new();
            rule.to_css(&guard, &mut text).ok()?;
            let selector = if let CssRule::Style(style) = rule {
                Some(style.read_with(&guard).selectors.to_css_string())
            } else {
                None
            };
            let kind = rule.rule_type() as u16;
            Some(CssomRule {
                kind: if kind < 16 { kind } else { 0 },
                text,
                selector,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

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
