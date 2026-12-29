use super::{AttributeName, types::valid_name};

#[test]
fn unqualified_attribute_storage_excludes_only_nul_and_html_space() {
    for code in 0..=127u8 {
        let name = format!("한{}A", char::from(code));
        let stored = AttributeName::new(None, &name);
        if matches!(code, 0 | 9 | 10 | 12 | 13 | 32) {
            assert_eq!(stored, None, "U+{code:04X}");
        } else {
            assert_eq!(stored.unwrap().local_name(), name);
        }
    }
    assert_eq!(AttributeName::new(None, ""), None);
    assert_eq!(AttributeName::new(Some("ns".into()), ""), None);
}

#[test]
fn attribute_space_exception_does_not_affect_elements_or_namespaces() {
    for space in [
        '\u{b}', '\u{85}', '\u{a0}', '\u{1680}', '\u{2000}', '\u{2028}', '\u{2029}', '\u{202f}',
        '\u{205f}', '\u{3000}',
    ] {
        let name = format!("키{space}열");
        assert_eq!(AttributeName::new(None, &name).unwrap().local_name(), name);
        assert_eq!(AttributeName::new(Some("ns".into()), &name), None);
        assert!(!valid_name(&name));
    }
    let key = AttributeName::new(Some("ns".into()), "A한글💙").unwrap();
    assert_eq!(key.local_name(), "A한글💙");
    assert_eq!(key.namespace(), Some("ns"));
}
