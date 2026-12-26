use super::{DRAWN, unused_declarations};
use crate::stylesheet_registry::{CssOrigin, StylesheetRegistry, StylesheetSource};
use crate::stylo_dom::enable_unimplemented_preferences;

fn is_unused(source: &str, is_stylesheet: bool) -> bool {
    !unused_declarations(source, is_stylesheet).is_empty()
}

#[test]
fn names_are_sorted_for_binary_search() {
    assert!(DRAWN.is_sorted_by_key(|(name, _)| name));
}

#[test]
fn declarations_without_a_visible_effect_are_found_where_they_are_written() {
    let sheet = "p { font-variation-settings: normal }\n@media (width > 1px) {\n  p { color: red; orphans: 3 } }";
    assert_eq!(unused_declarations(sheet, true)[..1], [(0, 5)]);
    assert!(unused_declarations(sheet, true).contains(&(2, 19)));
    for source in [
        "font-variation-settings: INHERIT",
        "text-wrap: wrap!important",
        "scroll-margin-top: 56px",
        "accent-color: red",
        // Chrome도 모르는 이름이다.
        "font-smooth: always",
        "-apple-trailing-word: -apple-partial-balance",
    ] {
        assert!(is_unused(source, false), "{source}");
    }
    for source in [
        "font-variation-settings: 'wght' 700",
        "text-wrap: balance",
        "columns: 2",
        "resize: vertical",
        "-webkit-text-stroke: 1px",
        "-epub-writing-mode: vertical-rl",
    ] {
        assert!(!is_unused(source, false), "{source}");
    }
}

/// 폼 컨트롤에만 쓰는 값은 그 컨트롤을 그리기 전까지 화면과 관계없다.
#[test]
fn values_for_form_controls_are_unused() {
    for (selectors, expected) in [
        ("textarea", true),
        (".form > TEXTAREA:focus, input[type=text]", true),
        (":where(textarea)", true),
        (":is(input, select):focus", true),
        ("[contenteditable]:not([contenteditable=false])", true),
        (":where([contenteditable])", true),
        ("textarea, div", false),
        (":where(textarea, p)", false),
        (":where(textarea) p", false),
        ("[type=text]", false),
        ("textarea div", false),
        (".textarea", false),
        ("*", false),
        ("div:not(textarea)", false),
    ] {
        let sheet = format!("{selectors} {{ resize: vertical }}");
        assert_eq!(is_unused(&sheet, true), expected, "{selectors}");
    }
    assert!(!is_unused("resize: vertical", false));
}

/// Chrome에서 확인한 이름과 값입니다. 화면을 바꾸는 값이 하나라도 있는 이름은 `DRAWN`에 있고, 그 표에서 받는 값은 모두
/// 화면이 같아야 합니다.
#[test]
fn accepted_values_look_the_same_in_chrome() {
    let reference = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/unread-properties.json"
    ));
    let reference: serde_json::Value = serde_json::from_str(reference).unwrap();
    let words = |value: &serde_json::Value| {
        let words = value.as_array().unwrap().iter();
        words
            .map(|word| word.as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    let known = words(&reference["known"]);
    // 엔진이 읽지 못하는 이름의 목록이 엔진과 같다.
    let _preferences = enable_unimplemented_preferences();
    let is_unread = |name: &str| {
        let mut registry = StylesheetRegistry::new();
        let sheet = StylesheetSource {
            id: "one".to_owned(),
            base_url: "https://spinon.invalid/".to_owned(),
            origin: CssOrigin::Author,
            css: format!("p {{ {name}: initial }}"),
        };
        let sheet = registry.append_with_stylo_preferences_held(sheet).unwrap();
        !sheet.diagnostics().is_empty()
    };
    let mut checked = 0;
    for item in reference["unread"].as_array().unwrap() {
        let name = item["name"].as_str().unwrap();
        let [same, drawn] = ["same", "drawn"].map(|key| words(&item[key]));
        if !is_unread(name) {
            continue;
        }
        checked += 1;
        assert!(known.iter().any(|known| known == name), "{name}");
        for value in &drawn {
            assert!(
                !is_unused(&format!("{name}: {value}"), false),
                "{name}: {value}"
            );
        }
        let accepted = DRAWN.iter().find(|(known, _)| *known == name);
        for value in accepted.map_or(&[][..], |(_, values)| *values) {
            assert!(!drawn.iter().any(|drawn| drawn == value), "{name}: {value}");
        }
        for value in same.iter().filter(|_| accepted.is_none()) {
            assert!(
                is_unused(&format!("{name}: {value}"), false),
                "{name}: {value}"
            );
        }
    }
    let unread = known.iter().filter(|name| !name.starts_with("-webkit-"));
    assert_eq!(unread.filter(|name| is_unread(name)).count(), checked);
    assert!(checked > 200);
}
