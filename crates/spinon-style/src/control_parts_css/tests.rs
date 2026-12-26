use super::for_engine;

#[test]
fn control_parts_become_selectors_of_the_same_length() {
    for (source, expected) in [
        (
            "p, input::-webkit-inner-spin-button:hover { height: auto }",
            "p, input:not(*)                    :hover { height: auto }",
        ),
        (
            "@media screen { ::-WebKit-Search-Decoration { appearance: none } }",
            "@media screen { :not(*)                     {                  } }",
        ),
    ] {
        assert_eq!(source.len(), expected.len());
        assert_eq!(for_engine(source.to_owned()), expected);
    }
}

/// 아무것도 가리키지 않는 규칙에서는 받지 못하는 단위나 값도 화면과 관계없다.
#[test]
fn rules_for_control_parts_lose_their_declarations() {
    let source =
        "::-webkit-clear-button,\n::-webkit-meter-bar {\n  height: 1lh; x: '가' }\np { x: y }";
    let expected =
        ":not(*)               ,\n:not(*)             {\n                      }\np { x: y }";
    assert_eq!(for_engine(source.to_owned()), expected);
}

#[test]
fn other_selectors_are_kept() {
    for source in [
        "p::before { content: '::-webkit-inner-spin-button' }",
        "::-webkit-scrollbar-thumb { background: red }",
        "::-webkit-resizer { display: none }",
        "p:-webkit-any-link { color: red }",
        "[title='::-webkit-meter-bar'] { color: red }",
        "/* ::-webkit-meter-bar */ p { color: red }",
    ] {
        assert_eq!(for_engine(source.to_owned()), source);
    }
}
