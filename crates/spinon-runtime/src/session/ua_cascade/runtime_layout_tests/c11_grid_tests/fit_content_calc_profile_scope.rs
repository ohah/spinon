use super::*;

use spinon_core::{AttributeName, DocumentChangeBatch, DocumentOperation, HostDocument};

const HTML_NAMESPACE: &str = "http://www.w3.org/1999/xhtml";

struct Scene {
    width: &'static str,
    height: &'static str,
    columns: &'static str,
    rows: &'static str,
    property: &'static str,
}

const SCENES: [Scene; 4] = [
    Scene {
        width: "max-content",
        height: "auto",
        columns: "fit-content(calc(50% + 4px))",
        rows: "auto",
        property: "grid-template-columns",
    },
    Scene {
        width: "20px",
        height: "max-content",
        columns: "20px",
        rows: "fit-content(calc(50% + 2px))",
        property: "grid-template-rows",
    },
    Scene {
        width: "40px",
        height: "20px",
        columns: "fit-content(calc(50% + 4px))",
        rows: "20px",
        property: "grid-template-columns",
    },
    Scene {
        width: "10px",
        height: "20px",
        columns: "fit-content(calc(50% + 4px))",
        rows: "20px",
        property: "grid-template-columns",
    },
];

#[test]
fn fit_content_calc_remains_rejected_outside_root_html_profile() {
    for (index, scene) in SCENES.iter().enumerate() {
        let (request, root) = request_for_scene(scene, index);
        let calculation = compute_request_for_block_flex_grid_track_sizing(&request)
            .unwrap_or_else(|error| panic!("scene {index} cascade: {error}"));
        let failure = calculation.layout.unwrap_err();
        assert_eq!(failure.code, "invalid_grid_track_list", "scene {index}");
        assert_eq!(
            failure.node_id,
            Some(root.id().get()),
            "scene {index} rejected owner"
        );
        assert_eq!(
            failure.property.as_deref(),
            Some(scene.property),
            "scene {index} rejected property"
        );
    }
}

fn request_for_scene(scene: &Scene, index: usize) -> (WorkRequest, spinon_core::HostNodeHandle) {
    let mut document = HostDocument::new().unwrap();
    let root = document.reserve_node_handle().unwrap();
    let item = document.reserve_node_handle().unwrap();
    let root_id = format!("profile-negative-grid-{index}");
    let item_id = format!("profile-negative-item-{index}");
    let root_style = format!(
        "box-sizing:border-box;display:grid;width:{};height:{};margin:0;padding:0;border:0;column-gap:0;row-gap:0;align-content:start;justify-content:start;grid-template-columns:{};grid-template-rows:{}",
        scene.width, scene.height, scene.columns, scene.rows
    );
    let item_style = "box-sizing:border-box;min-width:0;min-height:0;margin:0;padding:0;border:0;font-family:sans-serif;font-size:10px;font-weight:400;font-style:normal;line-height:10px;white-space-collapse:collapse;text-wrap-mode:wrap;word-break:normal;direction:ltr;line-break:auto;text-align:start;overflow-wrap:normal;text-transform:none;letter-spacing:normal;word-spacing:0px;text-indent:0px";
    let mut batch = DocumentChangeBatch::new(
        OwnerId::new(114_400 + index as u64).unwrap(),
        document.document_revision(),
    );
    for (node, id, parent, style) in [
        (root, root_id, HostParent::Root, root_style.as_str()),
        (item, item_id, HostParent::Node(root), item_style),
    ] {
        batch.push(DocumentOperation::CreateElement {
            node,
            namespace: HTML_NAMESPACE.to_owned(),
            local_name: "div".to_owned(),
        });
        for (name, value) in [
            ("id", id),
            ("data-node", String::new()),
            ("style", style.to_owned()),
        ] {
            batch.push(DocumentOperation::SetAttribute {
                node,
                name: AttributeName::new(None, name).unwrap(),
                value: value.into(),
            });
        }
        batch.push(DocumentOperation::InsertBefore {
            parent,
            node,
            before: None,
        });
    }
    document.commit(batch).unwrap();

    let snapshot = Arc::new(document.snapshot());
    let request = WorkRequest {
        key: key_for(&snapshot, EnvironmentRevision::INITIAL),
        snapshot,
        viewport: CssViewport {
            width_css_px: 320.0,
            height_css_px: 240.0,
            device_scale_factor: 1.0,
            environment_revision: EnvironmentRevision::INITIAL,
            media_environment: CssMediaEnvironment::MOBILE,
        },
        previous_snapshot: None,
        force_full: true,
        invalidation: None,
        previous_styles: None,
    };
    (request, root)
}
