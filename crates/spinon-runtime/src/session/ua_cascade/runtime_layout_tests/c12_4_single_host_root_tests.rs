use super::*;

const HTML: &str = "http://www.w3.org/1999/xhtml";

#[test]
fn c124_rejects_multiple_host_roots_before_hidden_leaf_admission() {
    let mut document = HostDocument::new().unwrap();
    let owner = OwnerId::new(2).unwrap();
    let roots = (0..2)
        .map(|_| {
            (
                document.reserve_node_handle().unwrap(),
                document.reserve_node_handle().unwrap(),
            )
        })
        .collect::<Vec<_>>();
    let mut batch = DocumentChangeBatch::new(owner, document.document_revision());

    for (root, leaf) in &roots {
        for (node, style) in [
            (*root, "display:block;width:120px;height:80px"),
            (
                *leaf,
                "display:block;width:40px;height:30px;visibility:hidden",
            ),
        ] {
            batch.push(DocumentOperation::CreateElement {
                node,
                namespace: HTML.to_owned(),
                local_name: "div".to_owned(),
            });
            batch.push(DocumentOperation::SetAttribute {
                node,
                name: AttributeName::new(None, "style").unwrap(),
                value: style.into(),
            });
        }
        batch.push(DocumentOperation::InsertBefore {
            parent: HostParent::Root,
            node: *root,
            before: None,
        });
        batch.push(DocumentOperation::InsertBefore {
            parent: HostParent::Node(*root),
            node: *leaf,
            before: None,
        });
    }
    document.commit(batch).unwrap();

    let snapshot = Arc::new(document.snapshot());
    let request = WorkRequest {
        key: key_for(&snapshot, EnvironmentRevision::INITIAL),
        snapshot,
        viewport: CssViewport::C04_FIXTURE,
        previous_snapshot: None,
        force_full: true,
        invalidation: None,
        previous_styles: None,
    };

    let calculation = compute_request_for_block_flex_stacking(&request).unwrap();
    assert_eq!(calculation.roots.len(), 2);
    for (calculated_root, (_, leaf)) in calculation.roots.iter().zip(&roots) {
        let leaf_style = calculated_root
            .styles
            .elements
            .iter()
            .find(|style| style.node_id == leaf.id())
            .expect("each root should compute the hidden empty leaf style");
        assert_eq!(leaf_style.properties["visibility"], "hidden");
    }
    assert_eq!(calculation.layout.unwrap_err().code, "multiple_host_roots");
}

#[test]
fn c124_accepts_a_foreign_namespace_host_root_with_an_html_div_hidden_leaf() {
    const SVG: &str = "http://www.w3.org/2000/svg";

    let mut document = HostDocument::new().unwrap();
    let owner = OwnerId::new(2).unwrap();
    let root = document.reserve_node_handle().unwrap();
    let style = document.reserve_node_handle().unwrap();
    let stylesheet_text = document.reserve_node_handle().unwrap();
    let leaf = document.reserve_node_handle().unwrap();
    let mut batch = DocumentChangeBatch::new(owner, document.document_revision());
    batch.push(DocumentOperation::CreateElement {
        node: root,
        namespace: SVG.to_owned(),
        local_name: "svg".to_owned(),
    });
    batch.push(DocumentOperation::CreateElement {
        node: style,
        namespace: HTML.to_owned(),
        local_name: "style".to_owned(),
    });
    batch.push(DocumentOperation::CreateText {
        node: stylesheet_text,
        data: "html > body > * { display:block;position:relative;width:120px;height:80px; } #leaf { position:absolute;left:10px;top:10px;width:20px;height:20px;visibility:hidden; }".into(),
    });
    batch.push(DocumentOperation::CreateElement {
        node: leaf,
        namespace: HTML.to_owned(),
        local_name: "div".to_owned(),
    });
    batch.push(DocumentOperation::SetAttribute {
        node: leaf,
        name: AttributeName::new(None, "id").unwrap(),
        value: "leaf".into(),
    });
    batch.push(DocumentOperation::InsertBefore {
        parent: HostParent::Root,
        node: root,
        before: None,
    });
    batch.push(DocumentOperation::InsertBefore {
        parent: HostParent::Node(root),
        node: style,
        before: None,
    });
    batch.push(DocumentOperation::InsertBefore {
        parent: HostParent::Node(style),
        node: stylesheet_text,
        before: None,
    });
    batch.push(DocumentOperation::InsertBefore {
        parent: HostParent::Node(root),
        node: leaf,
        before: None,
    });
    document.commit(batch).unwrap();

    let snapshot = Arc::new(document.snapshot());
    let request = WorkRequest {
        key: key_for(&snapshot, EnvironmentRevision::INITIAL),
        snapshot,
        viewport: CssViewport::C04_FIXTURE,
        previous_snapshot: None,
        force_full: true,
        invalidation: None,
        previous_styles: None,
    };
    let calculation = compute_request_for_block_flex_stacking(&request).unwrap();
    assert_eq!(calculation.roots.len(), 1);
    let layout = calculation.layout.unwrap();
    let leaf_id = leaf.id().get();
    assert_eq!(
        layout
            .frames
            .iter()
            .find(|frame| frame.node_id == leaf_id)
            .map(|frame| [frame.x, frame.y, frame.width, frame.height]),
        Some([10.0, 10.0, 20.0, 20.0])
    );
    let render_snapshot = layout.render_snapshot.unwrap();
    assert!(
        render_snapshot
            .boxes()
            .iter()
            .all(|render_box| render_box.node_id().get() != leaf_id)
    );
}
