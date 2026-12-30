use super::author_stylesheets::collect_runtime_author_stylesheets;
use super::*;
use spinon_core::{
    AttributeName, DocumentChangeBatch, DocumentOperation, HostDocument, HostParent, OwnerId,
};

const HTML: &str = "http://www.w3.org/1999/xhtml";

fn element(
    batch: &mut DocumentChangeBatch,
    node: spinon_core::HostNodeHandle,
    name: &str,
    attributes: &[(&str, &str)],
) {
    batch.push(DocumentOperation::CreateElement {
        node,
        namespace: HTML.to_owned(),
        local_name: name.to_owned(),
    });
    for (name, value) in attributes {
        batch.push(DocumentOperation::SetAttribute {
            node,
            name: AttributeName::new(None, *name).unwrap(),
            value: (*value).into(),
        });
    }
}

fn append(batch: &mut DocumentChangeBatch, parent: HostParent, node: spinon_core::HostNodeHandle) {
    batch.push(DocumentOperation::InsertBefore {
        parent,
        node,
        before: None,
    });
}

fn request(document: &HostDocument) -> WorkRequest {
    let snapshot = Arc::new(document.snapshot());
    WorkRequest {
        key: key_for(&snapshot, EnvironmentRevision::INITIAL),
        snapshot,
        viewport: CssViewport {
            width_css_px: 301.0,
            height_css_px: 100.0,
            device_scale_factor: 1.0,
            environment_revision: EnvironmentRevision::INITIAL,
            media_environment: CssMediaEnvironment::MOBILE,
        },
        previous_snapshot: None,
        force_full: true,
        invalidation: None,
        previous_styles: None,
    }
}

#[test]
fn author_style_in_one_host_root_is_available_to_every_root_cascade() {
    let mut document = HostDocument::new().unwrap();
    let first_root = document.reserve_node_handle().unwrap();
    let sheet = document.reserve_node_handle().unwrap();
    let sheet_text = document.reserve_node_handle().unwrap();
    let second_root = document.reserve_node_handle().unwrap();
    let mut batch =
        DocumentChangeBatch::new(OwnerId::new(9051).unwrap(), document.document_revision());
    element(&mut batch, first_root, "main", &[]);
    element(&mut batch, sheet, "style", &[]);
    element(&mut batch, second_root, "div", &[("id", "shared-target")]);
    batch.push(DocumentOperation::CreateText {
        node: sheet_text,
        data: "#shared-target { width: 71px; }".into(),
    });
    append(&mut batch, HostParent::Root, first_root);
    append(&mut batch, HostParent::Node(first_root), sheet);
    append(&mut batch, HostParent::Node(sheet), sheet_text);
    append(&mut batch, HostParent::Root, second_root);
    document.commit(batch).unwrap();

    let calculation = compute_request(&request(&document)).unwrap();
    assert_eq!(calculation.roots.len(), 2);
    assert_eq!(
        calculation.roots[1]
            .styles
            .elements
            .iter()
            .find(|style| style.node_id == second_root.id())
            .unwrap()
            .properties["width"],
        "71px"
    );
    assert_eq!(calculation.layout.unwrap_err().code, "multiple_host_roots");
}

#[test]
fn stylesheet_text_uses_connected_descendant_order_without_added_separators() {
    let mut document = HostDocument::new().unwrap();
    let root = document.reserve_node_handle().unwrap();
    let sheet = document.reserve_node_handle().unwrap();
    let opening = document.reserve_node_handle().unwrap();
    let declaration = document.reserve_node_handle().unwrap();
    let mut batch =
        DocumentChangeBatch::new(OwnerId::new(9054).unwrap(), document.document_revision());
    element(&mut batch, root, "div", &[]);
    element(&mut batch, sheet, "style", &[]);
    batch.push(DocumentOperation::CreateText {
        node: opening,
        data: "div{".into(),
    });
    batch.push(DocumentOperation::CreateText {
        node: declaration,
        data: "width:71px;}".into(),
    });
    append(&mut batch, HostParent::Root, root);
    append(&mut batch, HostParent::Node(root), sheet);
    append(&mut batch, HostParent::Node(sheet), opening);
    append(&mut batch, HostParent::Node(sheet), declaration);
    document.commit(batch).unwrap();

    let sources = collect_runtime_author_stylesheets(&document.snapshot()).unwrap();
    assert_eq!(sources.len(), 1);
    assert_eq!(sources[0].css, "div{width:71px;}");
}

#[test]
fn import_diagnostic_fails_layout_and_gpu_profiles_without_fetching() {
    let mut document = HostDocument::new().unwrap();
    let root = document.reserve_node_handle().unwrap();
    let sheet = document.reserve_node_handle().unwrap();
    let text = document.reserve_node_handle().unwrap();
    let mut batch =
        DocumentChangeBatch::new(OwnerId::new(9052).unwrap(), document.document_revision());
    element(&mut batch, root, "div", &[]);
    element(&mut batch, sheet, "style", &[]);
    batch.push(DocumentOperation::CreateText {
        node: text,
        data: "@import url(\"https://spinon.invalid/remote.css\");".into(),
    });
    append(&mut batch, HostParent::Root, root);
    append(&mut batch, HostParent::Node(root), sheet);
    append(&mut batch, HostParent::Node(sheet), text);
    document.commit(batch).unwrap();

    let request = request(&document);
    let layout_error = compute_request(&request).unwrap_err();
    let gpu_error = compute_request_for_runtime_gpu(&request).unwrap_err();
    assert!(layout_error.contains("host-style:"));
    assert!(layout_error.contains("파싱 진단"));
    assert_eq!(layout_error, gpu_error);
}

#[test]
fn author_rule_revealing_style_text_remains_a_layout_error() {
    let mut document = HostDocument::new().unwrap();
    let root = document.reserve_node_handle().unwrap();
    let sheet = document.reserve_node_handle().unwrap();
    let text = document.reserve_node_handle().unwrap();
    let mut batch =
        DocumentChangeBatch::new(OwnerId::new(9053).unwrap(), document.document_revision());
    element(&mut batch, root, "div", &[]);
    element(&mut batch, sheet, "style", &[("id", "visible-sheet")]);
    batch.push(DocumentOperation::CreateText {
        node: text,
        data: "#visible-sheet { display: flex; }".into(),
    });
    append(&mut batch, HostParent::Root, root);
    append(&mut batch, HostParent::Node(root), sheet);
    append(&mut batch, HostParent::Node(sheet), text);
    document.commit(batch).unwrap();

    for calculation in [
        compute_request(&request(&document)).unwrap(),
        compute_request_for_runtime_gpu(&request(&document)).unwrap(),
    ] {
        let failure = calculation.layout.unwrap_err();
        assert_eq!(failure.code, "unsupported_text_node", "{failure:?}");
    }
}

#[test]
fn namespace_creation_does_not_turn_mixed_case_elements_into_stylesheets() {
    let mut document = HostDocument::new().unwrap();
    let mut batch =
        DocumentChangeBatch::new(OwnerId::new(9051).unwrap(), document.document_revision());
    for name in ["STYLE", "Style", "LINK", "Link", "style"] {
        let node = document.reserve_node_handle().unwrap();
        element(&mut batch, node, name, &[("rel", "stylesheet")]);
        append(&mut batch, HostParent::Root, node);
    }
    document.commit(batch).unwrap();
    let sources = collect_runtime_author_stylesheets(&document.snapshot()).unwrap();
    assert_eq!(sources.len(), 1);
}

#[test]
fn rule_changes_recompute_connected_siblings_and_keep_previous_snapshots() {
    let mut doc = HostDocument::new().unwrap();
    let root = doc.reserve_node_handle().unwrap();
    let sheet = doc.reserve_node_handle().unwrap();
    let text = doc.reserve_node_handle().unwrap();
    let owner = OwnerId::new(9054).unwrap();
    let mut batch = DocumentChangeBatch::new(owner, doc.document_revision());
    element(&mut batch, root, "div", &[]);
    element(&mut batch, sheet, "style", &[]);
    batch.push(DocumentOperation::CreateText {
        node: text,
        data: "div {width:20px}".into(),
    });
    append(&mut batch, HostParent::Root, root);
    append(&mut batch, HostParent::Node(root), sheet);
    append(&mut batch, HostParent::Node(sheet), text);
    doc.commit(batch).unwrap();
    let initial = request(&doc);
    let width = |q: &WorkRequest| {
        let output = compute_request(q).unwrap();
        output.roots[0]
            .styles
            .elements
            .iter()
            .find(|s| s.node_id == root.id())
            .unwrap()
            .properties["width"]
            .clone()
    };
    let change = |doc: &mut HostDocument, css: Option<&str>, disabled| {
        let before = doc.snapshot();
        let mut batch = DocumentChangeBatch::new(owner, doc.document_revision());
        batch.push(DocumentOperation::SetStyleSheet {
            node: sheet,
            css: css.map(Into::into),
            disabled,
        });
        doc.commit(batch).unwrap();
        let after = doc.snapshot();
        assert!(matches!(
            invalidation::classify_style_invalidation(Some(&before), &after),
            invalidation::RuntimeStyleInvalidation::Full
        ));
        assert_eq!(after.text_content(sheet), before.text_content(sheet));
        width(&request(doc))
    };
    let edited = Some("div { width: 78px; }");
    assert_eq!(width(&initial), "20px");
    assert_eq!(change(&mut doc, edited, false), "78px");
    assert_eq!(change(&mut doc, edited, true), "auto");
    assert_eq!(change(&mut doc, edited, false), "78px");
    assert_eq!(change(&mut doc, Some(""), false), "auto");
    assert_eq!(change(&mut doc, None, false), "20px");
    assert_eq!(width(&initial), "20px");
}

#[test]
fn adopted_sheet_order_and_changes_invalidate_even_without_node_changes() {
    let mut doc = HostDocument::new().unwrap();
    let root = doc.reserve_node_handle().unwrap();
    let sheet = doc.reserve_node_handle().unwrap();
    let text = doc.reserve_node_handle().unwrap();
    let owner = OwnerId::new(9054).unwrap();
    let mut batch = DocumentChangeBatch::new(owner, doc.document_revision());
    element(&mut batch, root, "div", &[]);
    element(&mut batch, sheet, "style", &[]);
    batch.push(DocumentOperation::CreateText {
        node: text,
        data: "div{width:128px}".into(),
    });
    append(&mut batch, HostParent::Root, root);
    append(&mut batch, HostParent::Node(root), sheet);
    append(&mut batch, HostParent::Node(sheet), text);
    doc.commit(batch).unwrap();
    let initial = request(&doc);
    let width = |q: &WorkRequest| {
        let output = compute_request(q).unwrap();
        output.roots[0]
            .styles
            .elements
            .iter()
            .find(|s| s.node_id == root.id())
            .unwrap()
            .properties["width"]
            .clone()
    };
    let first = "div{width:88px}";
    let last = "div{width:61px}";
    for (inputs, expected) in [
        (vec![first, last], "61px"),
        (vec![last, first], "88px"),
        (vec![last, first, last], "61px"),
        (vec!["div{width:16px", first], "88px"),
        (vec![], "128px"),
    ] {
        let before = doc.snapshot();
        let mut batch = DocumentChangeBatch::new(owner, doc.document_revision());
        batch.push(DocumentOperation::SetAdoptedStyleSheets(
            inputs.iter().map(|s| s.to_string()).collect(),
        ));
        doc.commit(batch).unwrap();
        let after = doc.snapshot();
        assert_eq!(
            invalidation::classify_style_invalidation(Some(&before), &after),
            invalidation::RuntimeStyleInvalidation::Full
        );
        let sources = collect_runtime_author_stylesheets(&after).unwrap();
        assert_eq!(sources.len(), inputs.len() + 1);
        assert_eq!(sources[0].css, "div{width:128px}");
        assert_eq!(
            sources[1..]
                .iter()
                .map(|s| s.css.as_str())
                .collect::<Vec<_>>(),
            inputs
        );
        assert_eq!(width(&request(&doc)), expected);
    }
    assert_eq!(width(&initial), "128px");
}

#[test]
fn sheet_media_uses_the_current_viewport_and_preserves_independent_sources() {
    use super::author_stylesheets::collect_stylesheets_for_viewport;
    let mut doc = HostDocument::new().unwrap();
    let root = doc.reserve_node_handle().unwrap();
    let sheet = doc.reserve_node_handle().unwrap();
    let text = doc.reserve_node_handle().unwrap();
    let other = doc.reserve_node_handle().unwrap();
    let owner = OwnerId::new(9061).unwrap();
    let mut batch = DocumentChangeBatch::new(owner, doc.document_revision());
    element(&mut batch, root, "div", &[]);
    element(&mut batch, sheet, "style", &[("media", "PRINT")]);
    element(&mut batch, other, "style", &[("media", "screen")]);
    let original = "div {width:30px}";
    batch.push(DocumentOperation::CreateText {
        node: text,
        data: original.into(),
    });
    append(&mut batch, HostParent::Root, root);
    append(&mut batch, HostParent::Node(root), sheet);
    append(&mut batch, HostParent::Node(sheet), text);
    append(&mut batch, HostParent::Node(root), other);
    doc.commit(batch).unwrap();
    let initial = request(&doc);
    let width = |q: &WorkRequest| {
        let output = compute_request(q).unwrap();
        output.roots[0]
            .styles
            .elements
            .iter()
            .find(|s| s.node_id == root.id())
            .unwrap()
            .properties["width"]
            .clone()
    };
    let set = |doc: &mut HostDocument, media: Option<&str>| {
        let before = doc.snapshot();
        let mut batch = DocumentChangeBatch::new(owner, doc.document_revision());
        batch.push(DocumentOperation::SetStyleSheetMedia {
            node: sheet,
            media: media.map(Into::into),
        });
        doc.commit(batch).unwrap();
        let after = doc.snapshot();
        assert!(matches!(
            invalidation::classify_style_invalidation(Some(&before), &after),
            invalidation::RuntimeStyleInvalidation::Full
        ));
        assert_eq!(after.text_content(sheet), before.text_content(sheet));
        assert_eq!(after.text_content(other), before.text_content(other));
        request(doc)
    };
    assert_eq!(width(&initial), "auto");
    let wide = set(&mut doc, Some("(min-width: 301px), print"));
    let mut narrow = request(&doc);
    narrow.viewport.width_css_px = 300.0;
    assert_eq!(width(&wide), "30px");
    assert_eq!(width(&narrow), "auto");
    let sources = collect_stylesheets_for_viewport(&wide.snapshot, wide.viewport).unwrap();
    assert_eq!(sources.len(), 2);
    assert_eq!(sources[0].css, original);
    let malformed = set(&mut doc, Some("??? { } div { width: 49px } /*"));
    let remaining =
        collect_stylesheets_for_viewport(&malformed.snapshot, malformed.viewport).unwrap();
    assert_eq!(remaining, &sources[1..]);
    assert_eq!(width(&malformed), "auto");
    assert_eq!(width(&set(&mut doc, Some(""))), "30px");
    assert_eq!(width(&set(&mut doc, None)), "auto");
    assert_eq!(width(&wide), "30px");
    assert_eq!(width(&initial), "auto");
}
