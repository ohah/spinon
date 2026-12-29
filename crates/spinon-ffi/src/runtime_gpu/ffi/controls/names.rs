// 단순 문서에서는 역할별로 하나의 대체 이름만 사용한다. 편집 중인 값은 이름이 아니다.
pub(super) fn control_name(
    kind: &str,
    attr: impl Fn(&str) -> Option<String>,
    text: impl FnOnce() -> Option<String>,
) -> String {
    let explicit = attr("aria-label");
    if kind == "p" {
        return explicit
            .or_else(|| attr("alt"))
            .or_else(|| attr("placeholder"))
            .or_else(text)
            .unwrap_or_default();
    }
    explicit
        .filter(|value| !value.trim_ascii().is_empty())
        .or_else(|| match kind {
            "button" | "a" => text(),
            "img" => attr("alt"),
            "input" => attr("placeholder"),
            _ => None,
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::control_name;

    #[test]
    fn fallback_depends_on_role_and_ignores_unrelated_attributes() {
        for label in [None, Some(""), Some(" \t\n ")] {
            let attr = |key: &str| {
                match key {
                    "aria-label" => label,
                    "alt" => Some("그림"),
                    "placeholder" => Some("힌트"),
                    _ => panic!("예상하지 않은 속성 {key}"),
                }
                .map(String::from)
            };
            for kind in ["button", "a"] {
                assert_eq!(control_name(kind, attr, || Some("본문".into())), "본문");
                assert_eq!(control_name(kind, attr, || None), "");
            }
            let no_text = || panic!("본문을 조회하지 않아야 합니다");
            assert_eq!(control_name("img", attr, no_text), "그림");
            assert_eq!(control_name("input", attr, no_text), "힌트");
        }
    }

    #[test]
    fn explicit_label_is_lazy_and_preserves_original_spelling() {
        for kind in ["a", "button", "img", "input"] {
            let attr = |key: &str| {
                assert_eq!(key, "aria-label");
                Some(" 확인 ".into())
            };
            assert_eq!(
                control_name(kind, attr, || panic!("불필요한 본문 조회")),
                " 확인 "
            );
        }
    }

    #[test]
    fn unnamed_controls_do_not_borrow_a_value_or_an_unrelated_hint() {
        for kind in ["a", "button", "img", "input"] {
            assert_eq!(control_name(kind, |_| None, || None), "");
            assert_eq!(
                control_name(kind, |_| Some(String::new()), || Some(String::new())),
                ""
            );
        }
        assert_eq!(
            control_name(
                "img",
                |key| (key == "placeholder").then(|| "힌트".into()),
                || None
            ),
            ""
        );
        assert_eq!(
            control_name(
                "input",
                |key| (key == "alt" || key == "value").then(|| "제외".into()),
                || None
            ),
            ""
        );
    }
}
