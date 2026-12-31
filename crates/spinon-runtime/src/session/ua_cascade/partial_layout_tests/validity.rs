use super::*;
use spinon_core::HostNodeKind;

const PAGE: &str = r#"<!doctype html><html lang="ko"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><style>
body {margin:0}
input {display:block;width:60px;height:30px}
.marker {width:10px;height:10px}
input:valid ~ .marker {width:40px}
input:invalid ~ .marker {width:72px}
</style></head><body><input type="text"><div class="marker"></div></body></html>"#;

#[test]
fn validity_updates_sibling_after_value_and_eligibility_changes() {
    let mut doc = HostDocumentBridge::new_with_parsed_root_html(
        crate::root_html::ParsedRootHtml::parse(PAGE).unwrap(),
        true,
    )
    .unwrap();
    let base = doc.snapshot();
    let node = (1..=doc.node_count() as i32)
        .find(|&id| {
            matches!(base.node(doc.handle(id).unwrap()).unwrap().kind(),
            HostNodeKind::Element(e) if e.local_name()=="input")
        })
        .unwrap();
    let sibling = doc.handle(divs(&doc)[0]).unwrap();
    let (warm, _stats) = worker(false);
    for (attr, value, width) in [
        ("value", Some(""), 40.),
        ("required", Some("false"), 72.),
        ("value", Some("7"), 40.),
        ("value", Some(""), 72.),
        ("readonly", Some(""), 10.),
        ("disabled", Some(""), 10.),
        ("readonly", None, 10.),
        ("disabled", None, 72.),
        ("value", Some(" "), 40.),
        ("value", None, 72.),
        ("required", None, 40.),
    ] {
        let name = attr.into();
        let op = match value {
            Some(s) => DocumentBatchOperation::SetAttribute {
                node,
                name,
                value: s.encode_utf16().collect(),
            },
            None => DocumentBatchOperation::RemoveAttribute { node, name },
        };
        doc.commit_renderer(&[op]).unwrap();
        for (selector, expected) in [
            ("input:valid ~ .marker", 40.),
            ("input:invalid ~ .marker", 72.),
        ] {
            let found = spinon_style::query_dom(
                doc.snapshot(),
                None,
                spinon_style::DomQuery::All,
                selector,
            )
            .unwrap();
            assert_eq!(
                found.as_slice(),
                (width == expected).then_some(sibling).as_slice(),
                "{attr} {value:?} {selector}"
            );
        }
        let result = publish(&warm, &doc, 320.);
        let (cold, _stats) = worker(true);
        assert_eq!(result.frames, publish(&cold, &doc, 320.).frames);
        let frame = result
            .frames
            .iter()
            .find(|f| f.node_id == sibling.id().get())
            .unwrap();
        assert_eq!(frame.width, width, "{attr} {value:?}");
    }
}

#[test]
fn custom_validity_repaints_the_sibling_without_an_attribute_change() {
    let mut doc = HostDocumentBridge::new_with_parsed_root_html(
        crate::root_html::ParsedRootHtml::parse(PAGE).unwrap(),
        true,
    )
    .unwrap();
    let base = doc.snapshot();
    let node = (1..=doc.node_count() as i32)
        .find(|&id| {
            matches!(
                base.node(doc.handle(id).unwrap()).unwrap().kind(),
                HostNodeKind::Element(e) if e.local_name()=="input"
            )
        })
        .unwrap();
    let sibling = doc.handle(divs(&doc)[0]).unwrap();
    let (warm, _stats) = worker(false);
    for (text, width) in [("", 40.), ("중복", 72.), ("오류", 72.), ("", 40.)] {
        doc.set_custom_validity(node, text.encode_utf16().collect())
            .unwrap();
        let result = publish(&warm, &doc, 320.);
        let (cold, _stats) = worker(true);
        assert_eq!(result.frames, publish(&cold, &doc, 320.).frames);
        let frame = result
            .frames
            .iter()
            .find(|f| f.node_id == sibling.id().get())
            .unwrap();
        assert_eq!(frame.width, width, "{text}");
    }
}

#[test]
fn edited_input_repaints_the_sibling_without_overwriting_default_value() {
    let mut doc = HostDocumentBridge::new_with_root_html(&PAGE.replace(
        r#"<input type="text">"#,
        r#"<input style="display:none" required placeholder="이름" value="old">"#,
    ))
    .unwrap();
    let node = (1..=doc.node_count() as i32)
        .find(|&id| {
            matches!(doc.snapshot().node(doc.handle(id).unwrap()).unwrap().kind(),
            HostNodeKind::Element(e) if e.local_name()=="input")
        })
        .unwrap();
    let sibling = doc.handle(divs(&doc)[0]).unwrap();
    let (warm, _stats) = worker(false);
    for (value, width) in [
        (None, 40.),
        (Some(""), 72.),
        (Some("새 값"), 40.),
        (Some(""), 72.),
    ] {
        if let Some(value) = value {
            doc.set_input_value(node, value.encode_utf16().collect(), 0, 0)
                .unwrap();
        }
        for (selector, found) in [
            ("input[value=old]", true),
            ("input:placeholder-shown", width == 72.),
            ("input:invalid", width == 72.),
        ] {
            let actual = spinon_style::query_dom(
                doc.snapshot(),
                None,
                spinon_style::DomQuery::All,
                selector,
            )
            .unwrap();
            assert_eq!(actual.len(), usize::from(found), "{selector}");
        }
        let result = publish(&warm, &doc, 320.);
        let (cold, _stats) = worker(true);
        assert_eq!(result.frames, publish(&cold, &doc, 320.).frames);
        assert_eq!(
            result
                .frames
                .iter()
                .find(|f| f.node_id == sibling.id().get())
                .unwrap()
                .width,
            width
        );
    }
}

#[test]
fn leaving_url_and_rewriting_the_same_default_refreshes_placeholder_and_validity() {
    let mut doc = HostDocumentBridge::new_with_root_html(&PAGE.replace(
        r#"<input type="text">"#,
        r#"<input type="text" style="display:none" required placeholder="이름" value=" ">"#,
    ))
    .unwrap();
    let node = (1..=doc.node_count() as i32)
        .find(|&id| {
            matches!(doc.snapshot().node(doc.handle(id).unwrap()).unwrap().kind(),
            HostNodeKind::Element(e) if e.local_name()=="input")
        })
        .unwrap();
    let sibling = doc.handle(divs(&doc)[0]).unwrap();
    let (warm, _stats) = worker(false);
    for (name, value, hint, width) in [
        ("type", "text", false, 40.),
        ("type", "url", true, 72.),
        ("type", "search", true, 72.),
        ("value", " ", false, 40.),
    ] {
        let previous = doc.snapshot();
        doc.commit(&[DocumentBatchOperation::SetAttribute {
            node,
            name: name.into(),
            value: value.encode_utf16().collect(),
        }])
        .unwrap();
        if name == "value" {
            use super::super::invalidation::{
                RuntimeStyleInvalidation, classify_style_invalidation,
            };
            assert_eq!(
                classify_style_invalidation(Some(&previous), &doc.snapshot()),
                RuntimeStyleInvalidation::Full
            );
        }
        for (selector, found) in [
            ("input:placeholder-shown", hint),
            ("input:invalid", width == 72.),
            ("input:valid", width == 40.),
        ] {
            let actual = spinon_style::query_dom(
                doc.snapshot(),
                None,
                spinon_style::DomQuery::All,
                selector,
            )
            .unwrap();
            assert_eq!(
                actual.len(),
                usize::from(found),
                "{name}={value} {selector}"
            );
        }
        let result = publish(&warm, &doc, 320.);
        let (cold, _stats) = worker(true);
        assert_eq!(
            result.frames,
            publish(&cold, &doc, 320.).frames,
            "{name}={value}"
        );
        assert_eq!(
            result
                .frames
                .iter()
                .find(|f| f.node_id == sibling.id().get())
                .unwrap()
                .width,
            width
        );
    }
}

#[test]
fn url_format_updates_the_sibling_after_edit_and_custom_error() {
    let mut doc = HostDocumentBridge::new_with_root_html(&PAGE.replace(
        r#"<input type="text">"#,
        r#"<input type="url" style="display:none" value="relative">"#,
    ))
    .unwrap();
    let base = doc.snapshot();
    let node = (1..=doc.node_count() as i32)
        .find(|&id| {
            matches!(base.node(doc.handle(id).unwrap()).unwrap().kind(),
            HostNodeKind::Element(e) if e.local_name()=="input")
        })
        .unwrap();
    let sibling = doc.handle(divs(&doc)[0]).unwrap();
    let (warm, _stats) = worker(false);
    for (value, error, width) in [
        (None, "", 72.),
        (Some("https://example.org/"), "", 40.),
        (None, "중복", 72.),
        (Some("https://"), "중복", 72.),
        (None, "", 72.),
        (Some(""), "", 40.),
    ] {
        if let Some(text) = value {
            doc.set_input_value(node, text.encode_utf16().collect(), 0, 0)
                .unwrap();
        }
        doc.set_custom_validity(node, error.encode_utf16().collect())
            .unwrap();
        let result = publish(&warm, &doc, 320.);
        let (cold, _stats) = worker(true);
        assert_eq!(result.frames, publish(&cold, &doc, 320.).frames);
        let marker = result
            .frames
            .iter()
            .find(|f| f.node_id == sibling.id().get())
            .unwrap();
        assert_eq!(marker.width, width, "{value:?} {error}");
    }
}

#[test]
fn email_format_repaints_the_sibling_on_multiple_and_value_changes() {
    let mut doc = HostDocumentBridge::new_with_root_html(&PAGE.replace(
        r#"<input type="text">"#,
        r#"<input type="email" style="display:none" value=" a@b , c@d ">"#,
    ))
    .unwrap();
    let base = doc.snapshot();
    let node = (1..=doc.node_count() as i32)
        .find(|&id| {
            matches!(base.node(doc.handle(id).unwrap()).unwrap().kind(),
        HostNodeKind::Element(e) if e.local_name()=="input")
        })
        .unwrap();
    let sibling = doc.handle(divs(&doc)[0]).unwrap();
    let (warm, _stats) = worker(false);
    for (multiple, value, width) in [
        (false, None, 72.),
        (true, None, 40.),
        (false, None, 72.),
        (true, None, 40.),
        (true, Some("a@b,,c@d"), 72.),
        (true, Some("a@b"), 40.),
    ] {
        let name = "multiple".into();
        let op = if multiple {
            DocumentBatchOperation::SetAttribute {
                node,
                name,
                value: vec![],
            }
        } else {
            DocumentBatchOperation::RemoveAttribute { node, name }
        };
        doc.commit(&[op]).unwrap();
        if let Some(text) = value {
            doc.commit(&[DocumentBatchOperation::SetInputValue {
                node,
                value: text.encode_utf16().collect(),
            }])
            .unwrap();
        }
        let result = publish(&warm, &doc, 320.);
        let (cold, _stats) = worker(true);
        assert_eq!(result.frames, publish(&cold, &doc, 320.).frames);
        let frame = result
            .frames
            .iter()
            .find(|f| f.node_id == sibling.id().get())
            .unwrap();
        assert_eq!(frame.width, width, "{multiple} {value:?}");
    }
}

#[test]
fn number_constraints_refresh_range_and_validity_siblings() {
    let html = PAGE
        .replace(
            r#"<input type="text">"#,
            r#"<input type="number" style="display:none" min="0" max="1" step="0.5" value="0.5">"#,
        )
        .replace(
            "</style>",
            "input:in-range:invalid ~ .marker {width:54px}
       input:out-of-range ~ .marker {width:88px}</style>",
        );
    let mut doc = HostDocumentBridge::new_with_root_html(&html).unwrap();
    let base = doc.snapshot();
    let node = (1..=doc.node_count() as i32)
        .find(|&id| {
            matches!(base.node(doc.handle(id).unwrap()).unwrap().kind(),
            HostNodeKind::Element(e) if e.local_name()=="input")
        })
        .unwrap();
    let sibling = doc.handle(divs(&doc)[0]).unwrap();
    let (warm, _stats) = worker(false);
    for (name, text, width) in [
        ("edit", "0.5", 40.),
        ("edit", "0.3", 54.),
        ("step", "0.1", 40.),
        ("min", "0.4", 88.),
        ("disabled", "", 10.),
        ("remove", "disabled", 88.),
        ("edit", "0.7", 40.),
        ("max", "0.6", 88.),
        ("remove", "max", 40.),
        ("step", "1", 54.),
        ("remove", "min", 72.),
        ("value", "0.7", 40.),
    ] {
        let value = text.encode_utf16().collect();
        let op = match name {
            "edit" => DocumentBatchOperation::SetInputValue { node, value },
            "remove" => DocumentBatchOperation::RemoveAttribute {
                node,
                name: text.into(),
            },
            _ => DocumentBatchOperation::SetAttribute {
                node,
                name: name.into(),
                value,
            },
        };
        doc.commit(&[op]).unwrap();
        let result = publish(&warm, &doc, 320.);
        let (cold, _stats) = worker(true);
        assert_eq!(result.frames, publish(&cold, &doc, 320.).frames);
        let frame = result
            .frames
            .iter()
            .find(|f| f.node_id == sibling.id().get())
            .unwrap();
        assert_eq!(frame.width, width, "{name} {text}");
    }
}
