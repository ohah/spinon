//! 중첩 규칙은 부모보다 뒤에 한 번씩만 전달한다. 자식 본문을 조상마다 복사하지 않는다.

use super::*;
use selectors::parser::{ParseRelative, SelectorList};
use style::selector_parser::SelectorImpl;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CssomContext {
    Sheet,
    Constructed,
    Group,
    Style,
    Scope,
}

/// 조건 이름과 선택자 경계는 직렬화한 규칙에서 다시 자르지 않는다.
#[derive(Debug, Eq, PartialEq)]
pub enum CssomGroup {
    /// 이름의 CSS 표기, 실제 식별자와 조건식을 원문 순서로 보존한다.
    Container(Vec<(String, String, String)>),
    Scope {
        start: Option<String>,
        end: Option<String>,
    },
}

#[derive(Debug, Eq, PartialEq)]
pub struct CssomRow {
    pub depth: usize,
    pub kind: u16,
    pub family: &'static str,
    pub header: String,
    pub declarations: String,
    pub group: Option<Box<CssomGroup>>,
}

fn child_context(rule: &CssRule, parent: CssomContext) -> CssomContext {
    match rule {
        CssRule::Style(_) => CssomContext::Style,
        CssRule::Scope(_) => CssomContext::Scope,
        _ if matches!(parent, CssomContext::Sheet | CssomContext::Constructed) => {
            CssomContext::Group
        }
        _ => parent,
    }
}

pub(super) fn selector_text(list: &SelectorList<SelectorImpl>, context: CssomContext) -> String {
    if context != CssomContext::Style {
        return list.to_css_string();
    }
    // 각 선택자에 부모 기호가 이미 있는지 확인한다. 문자열 안의 &와 구별한다.
    list.slice()
        .iter()
        .map(|selector| {
            let text = selector.to_css_string();
            if selector.has_parent_selector() {
                text
            } else {
                format!("& {text}")
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

pub(super) fn relative(context: CssomContext) -> ParseRelative {
    match context {
        CssomContext::Style => ParseRelative::ForNesting,
        CssomContext::Scope => ParseRelative::ForScope,
        _ => ParseRelative::No,
    }
}

fn row(
    rule: &CssRule,
    guard: &SharedRwLockReadGuard,
    depth: usize,
    context: CssomContext,
) -> Option<CssomRow> {
    let kind = rule.rule_type() as u16;
    let mut declarations = String::new();
    let mut fields = None;
    let (family, header) = match rule {
        CssRule::Style(style) => {
            let style = style.read_with(guard);
            style
                .block
                .read_with(guard)
                .to_css(&mut declarations)
                .ok()?;
            ("style", selector_text(&style.selectors, context))
        }
        CssRule::NestedDeclarations(style) => {
            style
                .read_with(guard)
                .block
                .read_with(guard)
                .to_css(&mut declarations)
                .ok()?;
            ("declarations", String::new())
        }
        CssRule::Media(media) => (
            "media",
            style_traits::ToCss::to_css_string(media.media_queries.read_with(guard)),
        ),
        CssRule::Supports(group) => (
            "supports",
            style_traits::ToCss::to_css_string(&group.condition),
        ),
        CssRule::Container(group) => {
            let entries = group
                .conditions
                .0
                .iter()
                .map(|item| {
                    let (css_name, name) = item
                        .name()
                        .0
                        .first()
                        .map(|ident| {
                            (
                                style_traits::ToCss::to_css_string(ident),
                                ident.0.to_string(),
                            )
                        })
                        .unwrap_or_default();
                    let query = item
                        .query_condition()
                        .map(style_traits::ToCss::to_css_string)
                        .unwrap_or_default();
                    (css_name, name, query)
                })
                .collect();
            fields = Some(Box::new(CssomGroup::Container(entries)));
            (
                "container",
                style_traits::ToCss::to_css_string(&group.conditions),
            )
        }
        CssRule::LayerBlock(group) => (
            "layer",
            group
                .name
                .as_ref()
                .map(style_traits::ToCss::to_css_string)
                .unwrap_or_default(),
        ),
        CssRule::StartingStyle(_) => ("starting-style", String::new()),
        CssRule::Scope(group) => {
            let start = group.bounds.start.as_ref().map(|s| s.to_css_string());
            let end = group.bounds.end.as_ref().map(|s| s.to_css_string());
            let mut bounds = start.as_ref().map(|s| format!("({s})")).unwrap_or_default();
            if let Some(end) = &end {
                if !bounds.is_empty() {
                    bounds.push(' ');
                }
                bounds.push_str(&format!("to ({end})"));
            }
            fields = Some(Box::new(CssomGroup::Scope { start, end }));
            ("scope", bounds)
        }
        _ => ("other", serialize(rule, guard)?.text),
    };
    Some(CssomRow {
        depth,
        kind: if kind < 16 { kind } else { 0 },
        family,
        header,
        declarations,
        group: fields,
    })
}

fn flatten(
    rules: &[CssRule],
    guard: &SharedRwLockReadGuard,
    context: CssomContext,
) -> Option<Vec<CssomRow>> {
    let mut rows = Vec::new();
    let mut stack = vec![(rules.iter(), context)];
    while let Some((list, context)) = stack.last_mut() {
        let Some(rule) = list.next() else {
            stack.pop();
            continue;
        };
        let context = *context;
        let next = row(rule, guard, stack.len() - 1, context)?;
        if next.family != "other" {
            let children = rule.children(guard);
            if !children.is_empty() {
                stack.push((children.iter(), child_context(rule, context)));
            }
        }
        rows.push(next);
    }
    Some(rows)
}

pub fn cssom_rule_tree(source: &str) -> Option<Vec<CssomRow>> {
    let _preferences = acquire_cssom_preferences();
    initialize_stylo_preferences();
    let lock = SharedRwLock::new();
    let sheet = parse(source, &lock)?;
    let guard = lock.read();
    flatten(
        &sheet.contents(&guard).rules.read_with(&guard).0,
        &guard,
        CssomContext::Sheet,
    )
}

pub fn cssom_tree_for_insert(
    source: &str,
    index: usize,
    input: &str,
    context: CssomContext,
) -> Result<Vec<CssomRow>, CssomInsertError> {
    parse_for_insert(source, index, input, context, |rule, guard| {
        flatten(std::slice::from_ref(rule), guard, context)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_input_preserves_context_and_separates_later_declarations() {
        let rows=cssom_rule_tree(r#"p { width: 9px; b, &.next {height:3px} @media all{ > i {} } color:red } @media all{b{}}"#).unwrap();
        assert_eq!(
            rows.iter().map(|r| r.depth).collect::<Vec<_>>(),
            [0, 1, 1, 2, 1, 0, 1]
        );
        assert_eq!(rows[1].header, "& b, &.next");
        assert_eq!(rows[3].header, "& > i");
        assert_eq!(rows[4].family, "declarations");
        assert_eq!(rows[4].declarations, "color: red;");
        assert_eq!(rows[6].header, "b");
        assert_eq!(rows[0].declarations, "width: 9px;");
        assert_eq!(
            cssom_selector_in("", "a, > b", CssomContext::Style).as_deref(),
            Some("& a, & > b")
        );
        assert!(cssom_selector_in("", "> b", CssomContext::Group).is_none());
    }

    #[test]
    fn group_fields_survive_escapes_lists_and_nested_insertion() {
        let rows = cssom_tree_for_insert(
            "",
            0,
            r#"@scope ([title=") to ("]) to (:is(.end,.stop)) { @container c\)ard (width > 50px), (height < 3px) {p{}} }"#,
            CssomContext::Group,
        ).unwrap();
        assert_eq!(rows.len(), 3);
        assert_eq!(
            rows[0].group.as_deref(),
            Some(&CssomGroup::Scope {
                start: Some(r#"[title=") to ("]"#.into()),
                end: Some(":is(.end, .stop)".into()),
            })
        );
        assert_eq!(
            rows[1].group.as_deref(),
            Some(&CssomGroup::Container(vec![
                (r"c\)ard".into(), "c)ard".into(), "(width > 50px)".into()),
                (String::new(), String::new(), "(height < 3px)".into()),
            ]))
        );
        assert!(rows[2].group.is_none());
        for text in ["@scope (.a) to {}", "@container x (width > 50px), {}"] {
            assert_eq!(
                cssom_tree_for_insert("", 0, text, CssomContext::Group),
                Err(CssomInsertError::Syntax),
                "{text}"
            );
        }
    }

    #[test]
    fn insert_uses_parent_rules_for_grammar_and_exception_types() {
        use CssomContext::*;
        use CssomInsertError::*;
        let insert = |input: &str, ctx| cssom_tree_for_insert("", 0, input, ctx);
        assert_eq!(
            insert("width:44px;", Style).unwrap()[0].family,
            "declarations"
        );
        assert_eq!(insert("width:44px;", Group), Err(Syntax));
        assert_eq!(insert("> b{}", Style).unwrap()[0].header, "& > b");
        assert_eq!(insert("a{} b{}", Style), Err(Syntax));
        for input in [
            "@namespace x url(\"urn:x\");",
            "@font-face {}",
            "@layer example {}",
        ] {
            assert_eq!(insert(input, Style), Err(HierarchyRequest), "{input}");
        }
        assert_eq!(
            insert("@layer example {}", Group).unwrap()[0].family,
            "layer"
        );
        assert_eq!(
            insert("@media all { b{} }", Style).unwrap()[1].header,
            "& b"
        );
    }
}

#[cfg(test)]
#[test]
fn group_rules_survive_reads_and_insertions_without_changing_the_cascade_profile() {
    let sheet = r#"@namespace x url("urn:x"); @layer demo {} @container card (width > 50px){} @starting-style {} @scope (.outer) { .item {} }"#;
    let rows = cssom_rule_tree(sheet).unwrap();
    assert_eq!(
        rows.iter().map(|r| r.family).collect::<Vec<_>>(),
        [
            "other",
            "layer",
            "container",
            "starting-style",
            "scope",
            "style"
        ]
    );
    assert_eq!(rows[4].header, "(.outer)");
    for (text, family) in [
        ("@scope (.outer) {}", "scope"),
        ("@container card (width > 50px){}", "container"),
        ("@starting-style {}", "starting-style"),
    ] {
        assert_eq!(
            cssom_tree_for_insert("", 0, text, CssomContext::Sheet).unwrap()[0].family,
            family
        );
    }
    let _guard = crate::stylo_dom::acquire_standard_stylo_preferences();
    assert!(!stylo_static_prefs::pref!("layout.css.at-scope.enabled"));
    assert!(!stylo_static_prefs::pref!(
        "layout.container-queries.enabled"
    ));
    assert!(!stylo_static_prefs::pref!(
        "layout.css.starting-style-at-rules.enabled"
    ));
}
