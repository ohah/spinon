use super::*;

fn inline_declaration(
    source: &str,
    operation: InlineOperation<'_>,
) -> Result<InlineDeclaration, InlineStyleError> {
    super::inline_declaration(source, operation, false)
}

#[test]
fn block_assignment_and_individual_edits_have_different_important_order() {
    let css = "width: 3px !important; height: 5px; top: 4px !important;";
    let read = super::inline_declaration(css, InlineOperation::Read("width"), true).unwrap();
    assert_eq!(read.names, ["width", "height", "top"]);
    let raw = inline_declaration(css, InlineOperation::Read("width")).unwrap();
    assert_eq!(raw.names, ["height", "width", "top"]);
    let replaced = super::inline_declaration("", InlineOperation::Replace(css), true).unwrap();
    assert_eq!(replaced.names, raw.names);
    let short = inline_declaration("margin: 1px 2px;", InlineOperation::Remove("margin")).unwrap();
    assert!(short.previous_value.is_empty() && short.write && short.names.is_empty());
}

fn set(css: &str, name: &str, value: &str, important: bool) -> InlineDeclaration {
    inline_declaration(
        css,
        InlineOperation::Set {
            name,
            value,
            important,
        },
    )
    .unwrap()
}

#[test]
fn cascade_and_serialization_preserve_the_surviving_declaration() {
    let input = "width: 4px; height: 6px; width: 8px!important; width: 9px";
    let got = inline_declaration(input, InlineOperation::Read("WIDTH")).unwrap();
    assert!(!got.write);
    assert!(got.important);
    assert_eq!(got.previous_value, "8px");
    assert_eq!(got.names.len(), 2);
    let replaced = set(input, "width", "10px", false);
    assert!(replaced.write);
    assert_eq!(replaced.previous_value, "8px");
    assert!(!replaced.css_text.contains("important"));
    let removed = inline_declaration(&replaced.css_text, InlineOperation::Remove("width")).unwrap();
    assert!(removed.write);
    assert_eq!(removed.previous_value, "10px");
    assert_eq!(removed.css_text, "height: 6px;");
    assert_eq!(removed.names, ["height"]);
    assert!(!set(&removed.css_text, "width", "", true).write);
}

#[test]
fn one_property_never_injects_a_second_declaration() {
    for (prop, value) in [
        ("width", "5px; height: 0"),
        ("unknown", "4px"),
        ("--x", "red; color: blue"),
        ("width", "5px !important"),
        ("width", "-5px"),
        ("width", "1"),
        ("width", "3px junk"),
    ] {
        let got = set("height: 12px;", prop, value, true);
        assert_eq!(got.css_text, "height: 12px;", "{prop} {value}");
        assert!(!got.write);
    }
}

#[test]
fn a_custom_property_is_case_sensitive_and_can_contain_nested_tokens() {
    let got = set("--X: 1px;", "--x", "\"a;b\"", true);
    assert_eq!(got.names, ["--X", "--x"]);
    let read = inline_declaration(&got.css_text, InlineOperation::Read("--x")).unwrap();
    assert!(read.important);
    assert_eq!(read.previous_value, "\"a;b\"");
    let got = set(&read.css_text, "--X", "", false);
    assert_eq!(got.previous_value, "1px");
    assert_eq!(got.names, ["--x"]);
    assert!(got.write);
}

#[test]
fn replacement_drops_invalid_values_and_removes_all_prior_properties() {
    let got = inline_declaration(
        "color: red",
        InlineOperation::Replace("width:9px; height:no;"),
    )
    .unwrap();
    assert_eq!(got.css_text, "width: 9px;");
    assert!(got.write);
    let empty = inline_declaration("height: 2px", InlineOperation::Replace("bad")).unwrap();
    assert!(empty.css_text.is_empty() && empty.write);
}

#[test]
fn cssom_font_family_preserves_names_keywords_and_priority() {
    let name = "font-family";
    let value = r#""Georgia", Times New Roman, "serif", serif, "A,B", "한글", "a\"b", "c\\d", """#;
    let expected = r#"Georgia, "Times New Roman", "serif", serif, "A,B", 한글, "a\"b", "c\\d", """#;
    let set = set("color: red", name, value, true);
    assert_eq!(
        set.css_text,
        format!("color: red; font-family: {expected} !important;")
    );
    let raw = format!("font-family: {value} !important; color: red;");
    let read = inline_declaration(&raw, InlineOperation::Read(name)).unwrap();
    assert_eq!(read.previous_value, expected);
    assert!(read.important);
    assert_eq!(read.css_text, set.css_text);
    let removed = inline_declaration(&raw, InlineOperation::Remove(name)).unwrap();
    assert_eq!(removed.previous_value, expected);
    assert_eq!(removed.css_text, "color: red;");
    let custom = r#"--family: "Georgia"; font-family: var(--family);"#;
    let read = inline_declaration(custom, InlineOperation::Read(name)).unwrap();
    assert_eq!(read.previous_value, "var(--family)");
    assert!(read.css_text.contains(r#""Georgia""#));
}

#[test]
fn width_edits_preserve_container_declarations_without_leaking_preferences() {
    let css = "container: card / inline-size; height: 10cqw; width: 30px";
    let updated = set(css, "width", "60px", false);
    for (name, expected) in [
        ("container-type", "inline-size"),
        ("container-name", "card"),
        ("height", "10cqw"),
        ("width", "60px"),
    ] {
        let read = super::inline_declaration(&updated.css_text, InlineOperation::Read(name), true)
            .unwrap();
        assert_eq!(
            read.previous_value, expected,
            "{name}: {}",
            updated.css_text
        );
    }
    let bad = set(
        &updated.css_text,
        "container-type",
        "size; color: red",
        false,
    );
    assert_eq!(bad.css_text, updated.css_text);
    assert!(!bad.write);
    let _guard = crate::stylo_dom::acquire_standard_stylo_preferences();
    assert!(!stylo_static_prefs::pref!(
        "layout.container-queries.enabled"
    ));
}
