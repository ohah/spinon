use super::for_engine;

#[test]
fn answers_follow_what_can_be_drawn() {
    let is_drawn = |declaration: &str| declaration.starts_with("display");
    for (source, expected) in [
        (
            "@supports (display: grid) { p { color: red } }",
            "@supports (--splay: grid) { p { color: red } }",
        ),
        (
            "@supports not ((Filter: blur(1px)) or (display:flex)) { }",
            "@supports not ((xilter: blur(1px)) or (--splay:flex)) { }",
        ),
        (
            "p { @supports (-webkit-foo: 1) and (--x: 1) { color: red } }",
            "p { @supports (xwebkit-foo: 1) and (--x: 1) { color: red } }",
        ),
        (
            "@supports selector(a > b) and selector(li::Marker) { }",
            "@supports selector(a > b) and xelector(li::Marker) { }",
        ),
        // 조건이 아닌 곳은 그대로 둔다.
        (
            "@media (width) { p { content: '@supports (filter:none)' } }",
            "@media (width) { p { content: '@supports (filter:none)' } }",
        ),
    ] {
        assert_eq!(for_engine(source.to_owned(), &is_drawn), expected);
    }
}
