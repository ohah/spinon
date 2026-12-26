use super::{DRAWN, hidden_scrollbar_rules, is_for_another_browser, undrawn_declarations};

fn found(source: &str, is_stylesheet: bool) -> Vec<(u32, u32, String)> {
    let found = undrawn_declarations(source, is_stylesheet).into_iter();
    found
        .map(|item| (item.line, item.column, item.message))
        .collect()
}

#[test]
fn names_are_sorted_for_binary_search() {
    assert!(DRAWN.is_sorted_by_key(|(name, _)| name));
}

#[test]
fn drawn_webkit_properties_are_reported_where_they_are_written() {
    let message =
        |name: &str| format!("Unsupported property declaration: '{name}', UnknownProperty");
    assert_eq!(
        found("color: red; -webkit-text-stroke: 1px red", false),
        [(0, 13, message("-webkit-text-stroke"))]
    );
    // 겹친 규칙과 조건 안에서도 찾는다. 이름의 대소문자는 구별하지 않는다.
    let sheet = "p { color: red }\n@media (width > 1px) {\n  p { b { -WEBKIT-Text-Emphasis: dot !important } } }";
    assert_eq!(
        found(sheet, true),
        [(2, 11, message("-webkit-text-emphasis"))]
    );
}

#[test]
fn values_that_change_nothing_are_not_reported() {
    for source in [
        "-webkit-text-stroke: 0",
        "-webkit-text-stroke:0px!important",
        "-webkit-text-emphasis: none",
        // 글자를 칠하는 색은 그릴 수 있다.
        "-webkit-text-fill-color: red",
        "-webkit-box-decoration-break: slice",
        "-webkit-line-break: initial",
        // 글자 외곽선의 색은 너비가 없으면 보이지 않는다.
        "-webkit-text-stroke-color: red",
        // 화면에 영향이 없거나 Chrome이 모르는 이름이다.
        "-webkit-font-smoothing: antialiased; -webkit-tap-highlight-color: transparent",
        "-webkit-overflow-scrolling: touch; -webkit-text-size-adjust: 100%",
        // `display:-webkit-box`가 아니면 아무 일도 하지 않는다.
        "-webkit-box-pack: center; -webkit-box-orient: vertical; -webkit-line-clamp: 2",
        // 글자는 선언이 아니다.
        "--note: '-webkit-text-stroke: 1px'; background: url(-webkit-text-stroke:1px)",
        "/* -webkit-text-stroke: 1px */ color: red",
    ] {
        assert_eq!(found(source, false), [], "{source}");
    }
    // 변수로 정한 자르는 방법은 `text`일 수 있다.
    for (source, count) in [
        ("background-clip: var(--clip)", 1),
        ("-webkit-background-clip: var(--clip, text)", 1),
        ("background-clip: text; background: var(--card)", 0),
    ] {
        assert_eq!(found(source, false).len(), count, "{source}");
    }
    // 요소마다 기본값이 다르면 0도 화면을 바꾼다.
    assert_eq!(found("-webkit-margin-before: 0", false).len(), 1);
    assert_eq!(found("-webkit-margin-before: initial", false).len(), 1);
}

#[test]
fn declarations_for_other_browsers_are_ignored() {
    let declaration = "Unsupported property declaration: ";
    for (message, expected) in [
        (
            format!("{declaration}'-moz-osx-font-smoothing', UnknownProperty"),
            true,
        ),
        (
            format!("{declaration}'display:-moz-box', OtherInvalidValue"),
            true,
        ),
        (
            format!("{declaration}'width:calc(-moz-fit-content)', OtherInvalidValue"),
            true,
        ),
        (
            format!("{declaration}'background:-O-linear-gradient(red,blue)', OtherInvalidValue"),
            true,
        ),
        (
            "Invalid rule: 'input::-moz-placeholder{', SelectorError(UnexpectedIdent)".to_owned(),
            true,
        ),
        (
            "Invalid rule: 'a:is(b:-ms-input-placeholder){', SelectorError(UnexpectedIdent)"
                .to_owned(),
            true,
        ),
        // Chrome이 읽는 이름과 접두사가 없는 이름은 남긴다.
        (
            format!("{declaration}'cursor:-webkit-grab', OtherInvalidValue"),
            false,
        ),
        (format!("{declaration}'foo', UnknownProperty"), false),
        (
            format!("{declaration}'content:\"-moz-box\"', OtherInvalidValue"),
            false,
        ),
        (
            format!("{declaration}'width:min-moz-box', OtherInvalidValue"),
            false,
        ),
        (
            "Invalid rule: 'a::-webkit-scrollbar{', SelectorError(UnexpectedIdent)".to_owned(),
            false,
        ),
        ("Invalid keyframe: '-moz-x'".to_owned(), false),
    ] {
        assert_eq!(is_for_another_browser(&message), expected, "{message}");
    }
}

#[test]
fn rules_that_only_hide_scrollbars_are_found() {
    for source in [
        "::-webkit-scrollbar { display: none }",
        "ul::-webkit-scrollbar{display:none!important}",
        "*::-WebKit-Scrollbar , .a[b='::'] > nav::-webkit-scrollbar { width:0; height:0px }",
        "::-webkit-scrollbar {}",
    ] {
        assert_eq!(hidden_scrollbar_rules(source), [(0, 1)], "{source}");
    }
    let sheet =
        "p { color: red }\n@media (width > 1px) {\n  nav::-webkit-scrollbar { display: none }\n}";
    assert_eq!(hidden_scrollbar_rules(sheet), [(2, 3)]);
    for source in [
        // 막대의 모양을 바꾸거나 다른 요소도 함께 바꾼다.
        "::-webkit-scrollbar { width: 4px }",
        "::-webkit-scrollbar { display: none; background: red }",
        "::-webkit-scrollbar-thumb { display: none }",
        "nav, nav::-webkit-scrollbar { display: none }",
        "nav::-webkit-scrollbar, nav { display: none }",
        "nav::-webkit-scrollbar:hover { display: none }",
        "nav:-webkit-scrollbar { display: none }",
        "nav { display: none }",
        "/* ::-webkit-scrollbar { display: none } */ nav { color: red }",
    ] {
        assert_eq!(hidden_scrollbar_rules(source), [], "{source}");
    }
}
