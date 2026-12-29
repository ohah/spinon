use super::view_for_inline_style;
use crate::{CssViewport, compute_runtime_block_paint_cascade};

fn computed(name: Option<&str>, css: &str) -> String {
    let (view, id) = view_for_inline_style(css);
    let mut viewport = CssViewport::C04_FIXTURE;
    viewport.media_environment.standard_font =
        name.map(|n| crate::CssStandardFont::new(n).unwrap());
    let result = compute_runtime_block_paint_cascade(&view, viewport, Default::default()).unwrap();
    result
        .elements
        .iter()
        .find(|e| e.node_id == id)
        .unwrap()
        .properties["font-family"]
        .clone()
}

#[test]
fn standard_font_changes_only_the_initial_family() {
    assert_eq!(computed(None, "display:block"), "serif");
    for css in [
        "display:block",
        "font-family:initial",
        "font-family:inherit",
        "font-family:unset",
        "font-family:revert",
    ] {
        assert_eq!(computed(Some("Georgia"), css), "Georgia", "{css}");
    }
    for family in ["serif", "Arial, sans-serif"] {
        assert_eq!(
            computed(Some("Georgia"), &format!("font-family:{family}")),
            family
        );
    }
}

#[test]
fn standard_font_is_one_literal_name() {
    for (name, expected) in [
        ("Apple SD Gothic Neo", "\"Apple SD Gothic Neo\""),
        ("한글", "한글"),
        ("serif", "\"serif\""),
        ("INHERIT", "\"INHERIT\""),
        ("A, B", "\"A, B\""),
        ("A\"B\\C", "\"A\\\"B\\\\C\""),
        ("A; color: red", "\"A; color: red\""),
        ("2nd", "\"2nd\""),
    ] {
        assert_eq!(computed(Some(name), "display:block"), expected, "{name}");
    }
}

#[test]
fn standard_font_is_scoped_to_the_device() {
    std::thread::scope(|s| {
        for (name, want) in [
            (Some("Georgia"), "Georgia"),
            (Some("Helvetica"), "Helvetica"),
            (None, "serif"),
        ] {
            s.spawn(move || {
                for _ in 0..8 {
                    assert_eq!(computed(name, "display:block"), want);
                }
            });
        }
    });
}

#[test]
fn standard_font_initial_does_not_inherit_the_author_family() {
    use spinon_core::{
        AttributeName, DocumentChangeBatch, DocumentOperation, HostDocument, HostParent, OwnerId,
    };
    use std::sync::Arc;

    let mut doc = HostDocument::new().unwrap();
    let root = doc.reserve_node_handle().unwrap();
    let mut batch = DocumentChangeBatch::new(OwnerId::new(22).unwrap(), doc.document_revision());
    let mut nodes = Vec::new();
    for (value, expected) in [
        ("Arial", "Arial"),
        ("initial", "Georgia"),
        ("inherit", "Arial"),
        ("unset", "Arial"),
        ("revert", "Arial"),
        ("serif", "serif"),
    ] {
        let parent = if nodes.is_empty() {
            HostParent::Root
        } else {
            HostParent::Node(root)
        };
        let node = if nodes.is_empty() {
            root
        } else {
            doc.reserve_node_handle().unwrap()
        };
        batch.push(DocumentOperation::CreateElement {
            node,
            namespace: super::HTML.to_owned(),
            local_name: "div".to_owned(),
        });
        batch.push(DocumentOperation::SetAttribute {
            node,
            name: AttributeName::new(None, "style").unwrap(),
            value: format!("display:block;font-family:{value}").into(),
        });
        batch.push(DocumentOperation::InsertBefore {
            parent,
            node,
            before: None,
        });
        nodes.push((node.id(), value, expected));
    }
    doc.commit(batch).unwrap();
    let view =
        crate::StyloDocumentView::new_html_fragment_child_shared(Arc::new(doc.snapshot()), root)
            .unwrap();
    let mut viewport = CssViewport::C04_FIXTURE;
    viewport.media_environment.standard_font = crate::CssStandardFont::new("Georgia");
    let result = compute_runtime_block_paint_cascade(&view, viewport, Default::default()).unwrap();
    for (id, value, expected) in nodes {
        let element = result.elements.iter().find(|e| e.node_id == id).unwrap();
        assert_eq!(element.properties["font-family"], expected, "{value}");
    }
}
