use super::{HostDocumentBridge, raster::Raster};
use crate::session::ua_cascade::RuntimeUaCascadeCoordinator;
use std::{sync::Arc, time::Duration};

// 왼쪽 위부터 빨강, 초록, 파랑, 반투명 노랑인 2×2 RGBA8 PNG.
const TILE: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 2, 0, 0, 0, 2, 8, 6, 0,
    0, 0, 114, 182, 13, 36, 0, 0, 0, 23, 73, 68, 65, 84, 120, 156, 99, 248, 207, 192, 240, 31, 12,
    25, 24, 254, 255, 255, 255, 159, 161, 1, 0, 71, 75, 8, 121, 253, 110, 114, 111, 0, 0, 0, 0, 73,
    69, 78, 68, 174, 66, 96, 130,
];
const URL: &str =
    "spinon:///images/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.png";

fn layout(
    selector: &str,
    url: &str,
    data: Option<&[u8]>,
    extra: &str,
) -> crate::RuntimeLayoutSnapshot {
    let worker = RuntimeUaCascadeCoordinator::new_runtime_gpu_root_html_default_render().unwrap();
    let handle = worker.handle();
    if let Some(bytes) = data {
        handle.install_graph_png([(URL.to_owned(), Arc::new(bytes.to_vec()))].into());
    }
    let source = format!(
        r#"<!doctype html><html><head><style>body{{margin:0}}div{{width:8px;height:6px}}{selector}{{background-image:url("{url}");background-position:1px 1px;background-repeat:no-repeat;{extra}}}</style></head><body><div></div></body></html>"#
    );
    let doc = HostDocumentBridge::new_with_root_html(&source).unwrap();
    handle
        .register_document_snapshot(Arc::new(doc.snapshot()))
        .unwrap();
    handle
        .set_environment(360., 400., 1., spinon_style::CssMediaEnvironment::MOBILE)
        .unwrap();
    handle.wait_for_layout_snapshot(Duration::from_secs(5))
}

#[test]
fn background_png_paints_verified_graph_pixels_without_img() {
    for selector in ["div", "body", "html"] {
        let result = layout(selector, URL, Some(TILE), "");
        assert!(result.error.is_none(), "{selector} {:?}", result.error);
        let scene = result.completed.unwrap().render_snapshot.clone().unwrap();
        assert!(scene.images().is_empty());
        let raster = Raster::new(&scene, [8, 6], [255.; 3]);
        let pixels: Vec<_> = (0..6)
            .flat_map(|y| (0..8).map(move |x| [x, y]))
            .map(|at| raster.at(at).map(|v| v.round() as u8))
            .collect();
        println!("cpu-{selector} {pixels:?}");
        let mut expected = vec![[255; 3]; 48];
        expected[9] = [255, 0, 0];
        expected[10] = [0, 255, 0];
        expected[17] = [0, 0, 255];
        expected[18] = [255, 255, 127];
        assert_eq!(pixels, expected, "{selector}");
    }
}

#[test]
fn background_png_rejects_missing_corrupt_or_remote_images() {
    for (url, data) in [
        (URL, None),
        (URL, Some(&TILE[..32])),
        ("https://example.test/tile.png", Some(TILE)),
    ] {
        let result = layout("div", url, data, "");
        assert!(
            result.error.is_some() && result.completed.is_none(),
            "{url}"
        );
    }
}

#[test]
fn background_png_css_layers_match_chrome() {
    let image = format!("url(\"{URL}\")");
    for (name, value, at, expected) in [
        ("repeat", "@ repeat", 47, [255, 255, 127]),
        ("scaled", "@ 0 0 / 4px auto no-repeat", 9, [159, 64, 56]),
        ("cover", "@ 0 0 / cover no-repeat", 40, [128, 0, 128]),
        ("center", "@ 0 center / cover no-repeat", 0, [191, 0, 64]),
        ("bottom", "@ 0 bottom / cover no-repeat", 0, [128, 0, 128]),
        ("contain", "@ 0 0 / contain no-repeat", 27, [142, 170, 113]),
        (
            "layers",
            "@ no-repeat,linear-gradient(blue,blue)",
            9,
            [128, 128, 127],
        ),
        ("twice", "@ no-repeat,@ 2px 2px no-repeat", 18, [255, 0, 0]),
    ] {
        let extra = format!("background:{}", value.replace('@', &image));
        let result = layout("div", URL, Some(TILE), &extra);
        assert!(result.error.is_none(), "{name} {:?}", result.error);
        let scene = result.completed.unwrap().render_snapshot.clone().unwrap();
        let raster = Raster::new(&scene, [8, 6], [255.; 3]);
        let pixels: Vec<_> = (0..6)
            .flat_map(|y| (0..8).map(move |x| [x, y]))
            .map(|at| raster.at(at).map(|v| v.round() as u8))
            .collect();
        println!("runtime-{name} {pixels:?}");
        assert!(
            pixels[at]
                .iter()
                .zip(expected)
                .all(|(a, b)| a.abs_diff(b) <= 1),
            "{name} {:?}",
            pixels[at]
        );
    }
}

#[cfg(feature = "cli-document-style")]
#[test]
fn background_png_style_and_graph_reach_the_first_layout_without_js_edits() {
    use serde_json::json;
    use sha2::{Digest, Sha256};
    let css = format!("body{{margin:0;background:url(\"{URL}\")}}");
    let script = b"export {};";
    let bytes: [&[u8]; 3] = [script, css.as_bytes(), TILE];
    let hashes = bytes.map(|data| {
        use std::fmt::Write;
        let mut result = String::new();
        for byte in Sha256::digest(data) {
            write!(result, "{byte:02x}").unwrap();
        }
        result
    });
    let objects: [_; 3] = std::array::from_fn(
        |i| json!({"id":format!("sha256:{}",hashes[i]),"sizeBytes":bytes[i].len()}),
    );
    let model = json!({
        "graphSchemaVersion":1,"applicationId":"example","runtimeId":"dev","snapshotId":"local:1",
        "target":{"platform":"ios","architecture":"arm64"},
        "features":[{"id":"main","entryChunkId":"app.js"}],
        "chunks":[{"id":"app.js","kind":"entry","moduleFormat":"esm","javascriptResourceId":"app.js","dependencies":[],"resourceIds":["app.css"]}],
        "resources":[
            {"id":"app.js","kind":"javascript","mediaType":"text/javascript","objectId":objects[0]["id"]},
            {"id":"app.css","kind":"stylesheet","mediaType":"text/css","objectId":objects[1]["id"],"references":[{"kind":"asset-url","resourceId":URL}]},
            {"id":URL,"kind":"image","mediaType":"image/png","objectId":objects[2]["id"]}
        ],
        "objects":objects
    });
    let graph = || {
        let mut loader = spinon_graph::Loader::new(spinon_graph::Host {
            application_id: "example".into(),
            runtime_id: "dev".into(),
            platform: "ios".into(),
            architecture: "arm64".into(),
        });
        loader
            .load_bytes(&serde_json::to_vec(&model).unwrap(), |key, _| {
                Ok(bytes[hashes.iter().position(|h| h == key).unwrap()].to_vec())
            })
            .unwrap();
        loader.into_active().unwrap()
    };
    let source = "<!doctype html><html><head><style></style></head><body></body></html>";
    let (session, _) = crate::RuntimeSession::new_runtime_gpu_app(source).unwrap();
    session
        .set_root_html_environment(360., 400., 1., spinon_style::CssMediaEnvironment::MOBILE)
        .unwrap();
    let timeout = Duration::from_secs(5);
    let priority = crate::TaskPriority::UserVisible;
    let before = session.wait_for_layout_snapshot(timeout);
    assert!(before.error.is_none());
    assert_eq!(session.eval("allow-empty-graph", priority).status, 0);
    let invalid = session.eval_document_graph(graph(), "main", priority, Some("</style>".into()));
    assert_eq!(invalid.status, crate::session::ERR_ARGUMENT);
    let response = session.eval_document_graph(graph(), "main", priority, Some(css));
    assert_eq!(response.status, 0, "{}", response.report);
    let result = session.wait_for_layout_snapshot(timeout);
    assert!(result.error.is_none(), "{:?}", result.error);
    let scene = result.completed.unwrap().render_snapshot.clone().unwrap();
    let raster = Raster::new(&scene, [8, 6], [255.; 3]);
    assert_eq!(raster.at([0, 0]), [255., 0., 0.]);
    assert_eq!(raster.at([1, 0]), [0., 255., 0.]);
}
