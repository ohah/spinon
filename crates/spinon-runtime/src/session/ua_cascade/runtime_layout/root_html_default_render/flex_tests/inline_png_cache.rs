use crate::host::{DocumentBatchOperation, HostDocumentBridge};
use crate::session::ua_cascade::RuntimeUaCascadeCoordinator;
use spinon_render::RuntimeRenderSnapshot;
use std::sync::Arc;
use std::time::Duration;

const GRID: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c14/grid-image-percent.html"
));
const REPLACEMENT: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/resources/c18-4-async-b-fast.png"
));

struct Session {
    worker: RuntimeUaCascadeCoordinator,
    doc: HostDocumentBridge,
}

impl Session {
    fn publish(&self) {
        self.worker
            .handle()
            .register_document_snapshot(Arc::new(self.doc.snapshot()))
            .unwrap();
    }

    fn change(&mut self, attrs: &[(i32, &str, &str)]) {
        let ops = attrs
            .iter()
            .map(
                |&(node, name, value)| DocumentBatchOperation::SetAttribute {
                    node,
                    name: name.to_owned(),
                    value: value.encode_utf16().collect(),
                },
            )
            .collect::<Vec<_>>();
        self.doc.commit(&ops).unwrap();
        self.publish();
    }

    fn first_image(&self) -> (i32, i32) {
        let snapshot = self.doc.snapshot();
        for id in 1..=self.doc.node_count() as i32 {
            let node = self.doc.handle(id).unwrap();
            if let spinon_core::HostNodeKind::Element(element) = snapshot.node(node).unwrap().kind()
                && element.local_name() == "img"
            {
                let Some(spinon_core::HostParent::Node(parent)) = snapshot.parent(node) else {
                    panic!("첫 이미지는 Grid의 자식이어야 합니다");
                };
                return (self.doc.external_id(parent).unwrap(), id);
            }
        }
        panic!("이미지가 없습니다")
    }
}

fn session() -> Session {
    let s = Session {
        worker: RuntimeUaCascadeCoordinator::new_runtime_gpu_root_html_default_render().unwrap(),
        doc: HostDocumentBridge::new_with_root_html(GRID).unwrap(),
    };
    s.publish();
    resize(&s, 360.);
    s
}

fn resize(s: &Session, width: f32) {
    s.worker
        .handle()
        .set_environment(width, 780., 1., spinon_style::CssMediaEnvironment::MOBILE)
        .unwrap();
}

fn scene(s: &Session) -> RuntimeRenderSnapshot {
    let result = s
        .worker
        .handle()
        .wait_for_layout_snapshot(Duration::from_secs(5));
    assert!(result.error.is_none(), "{:?}", result.error);
    let layout = result.completed.unwrap();
    assert!(
        !layout.cache_hit,
        "전체 결과를 다시 사용하면 PNG 디코드 경로를 검사할 수 없습니다"
    );
    let scene = layout.render_snapshot.clone().unwrap();
    for image in scene.images() {
        assert!(image.source().matches(scene.key()));
    }
    scene
}

fn first(s: &RuntimeRenderSnapshot) -> &[u8] {
    s.images()[0].rgba8()
}

#[test]
fn inline_png_cache_reuses_pixels_but_rebuilds_boxes_and_revisions() {
    let mut s = session();
    let start = scene(&s);
    let pixels = first(&start);
    assert_eq!(start.images().len(), 18);
    let distinct = start
        .images()
        .iter()
        .map(|i| i.rgba8().as_ptr())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(distinct.len(), 1);
    assert_eq!(
        start
            .images()
            .iter()
            .map(|i| i.node_id())
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        18
    );
    resize(&s, 392.);
    let resized = scene(&s);
    assert_ne!(
        resized.key().environment_revision(),
        start.key().environment_revision()
    );
    assert!(std::ptr::eq(first(&resized), pixels));
    let (grid, photo) = s.first_image();
    s.change(&[
        (grid, "style", "grid-template-columns:144px 80px 64px"),
        (photo, "width", "75%"),
    ]);
    let changed = scene(&s);
    assert_ne!(
        changed.key().document_revision(),
        start.key().document_revision()
    );
    for (scene, w, h) in [(&start, 60., 40.), (&changed, 108., 72.)] {
        let frame = scene
            .boxes()
            .iter()
            .find(|b| b.node_id() == scene.images()[0].node_id())
            .unwrap()
            .frame_css_px();
        assert_eq!([frame.width(), frame.height()], [w, h]);
        assert!(
            scene
                .images()
                .iter()
                .all(|i| std::ptr::eq(i.rgba8(), pixels))
        );
    }
    let other = scene(&session());
    assert_eq!(first(&other), pixels);
    assert!(!std::ptr::eq(first(&other), pixels));
}

#[test]
fn inline_png_cache_replaces_only_changed_sources_and_recovers_after_failure() {
    let mut s = session();
    let start = scene(&s);
    let encoded = REPLACEMENT
        .iter()
        .map(|b| format!("%{b:02X}"))
        .collect::<String>();
    let (_, photo) = s.first_image();
    let set = |s: &mut Session, src: &str| s.change(&[(photo, "src", src)]);
    set(&mut s, &format!("data:image/png,{encoded}"));
    let changed = scene(&s);
    let image = &changed.images()[0];
    assert_eq!((image.width(), image.height()), (1, 4));
    assert_eq!(
        first(&changed),
        spinon_image::PngDecoder
            .decode(REPLACEMENT)
            .unwrap()
            .rgba8()
    );
    assert!(std::ptr::eq(changed.images()[1].rgba8(), first(&start)));
    let frame = changed
        .boxes()
        .iter()
        .find(|b| b.node_id() == image.node_id())
        .unwrap()
        .frame_css_px();
    assert_eq!([frame.width(), frame.height()], [60., 240.]);
    set(&mut s, "data:image/png;base64,AAAA");
    let bad = s
        .worker
        .handle()
        .wait_for_layout_snapshot(Duration::from_secs(5));
    assert_eq!(bad.error.unwrap().code, "invalid_root_html_png");
    assert!(bad.completed.is_none());
    set(
        &mut s,
        GRID.split_once("src=\"")
            .unwrap()
            .1
            .split('"')
            .next()
            .unwrap(),
    );
    let recovered = scene(&s);
    assert_eq!(first(&recovered), first(&start));
    assert!(!std::ptr::eq(first(&recovered), first(&start)));
    assert!(
        recovered
            .images()
            .iter()
            .all(|i| std::ptr::eq(i.rgba8(), first(&recovered)))
    );
}

#[test]
fn inline_png_cache_releases_pixels_after_last_visible_image_leaves() {
    let mut s = session();
    let first_frame = scene(&s);
    let snapshot = s.doc.snapshot();
    let ids = (1..=s.doc.node_count() as i32)
        .filter(|&id| {
            let node = s.doc.handle(id).unwrap();
            matches!(
                snapshot.node(node).unwrap().kind(),
                spinon_core::HostNodeKind::Element(element) if element.local_name() == "img"
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(ids.len(), 20);
    s.change(
        &ids.iter()
            .map(|&id| (id, "style", "display:none"))
            .collect::<Vec<_>>(),
    );
    assert!(scene(&s).images().is_empty());
    s.change(&[(ids[0], "style", "display:block")]);
    let returned = scene(&s);
    assert_eq!(returned.images().len(), 1);
    assert_eq!(first(&first_frame), first(&returned));
    assert!(!std::ptr::eq(first(&first_frame), first(&returned)));
}

#[test]
fn inline_png_cache_does_not_promote_an_outdated_computation() {
    use crate::session::ua_cascade::calculation::compute_request_for_root_html_default_render;
    use std::sync::{Once, mpsc};
    let (notify, started) = mpsc::sync_channel(1);
    let (resume, wait) = mpsc::sync_channel(1);
    let first_result = Once::new();
    // 첫 디코드 직후 작업을 멈춘 뒤 더 최신 요청을 등록한다. 시간 지연에 의존하지 않는다.
    let worker = RuntimeUaCascadeCoordinator::start_worker(move |req, images| {
        let result = compute_request_for_root_html_default_render(req, images)?;
        first_result.call_once(|| {
            let frame = result
                .layout
                .as_ref()
                .unwrap()
                .render_snapshot
                .clone()
                .unwrap();
            notify.send(frame).unwrap();
            wait.recv_timeout(Duration::from_secs(5)).unwrap();
        });
        Ok(result)
    })
    .unwrap();
    let s = Session {
        worker,
        doc: HostDocumentBridge::new_with_root_html(GRID).unwrap(),
    };
    s.publish();
    resize(&s, 360.);
    let obsolete = started.recv_timeout(Duration::from_secs(5)).unwrap();
    resize(&s, 392.);
    assert!(s.worker.handle().layout_snapshot().completed.is_none());
    resume.send(()).unwrap();
    let current = scene(&s);
    assert_ne!(
        obsolete.key().environment_revision(),
        current.key().environment_revision()
    );
    assert_eq!(first(&obsolete), first(&current));
    assert!(!std::ptr::eq(first(&obsolete), first(&current)));
}

#[test]
fn unpainted_image_keeps_layout_size_and_source_without_a_draw_command() {
    let mut s = session();
    let start = Arc::new(scene(&s));
    let (_, photo) = s.first_image();
    let node = s.doc.handle(photo).unwrap();
    let handle = s.worker.handle();
    let reader = handle.dom_layout_reader();
    let current = Arc::new(std::sync::Mutex::new(Arc::clone(&start)));
    let submitted = Arc::clone(&current);
    assert!(handle.install_reader(Box::new(move || {
        Some(Arc::clone(&submitted.lock().unwrap()))
    })));
    let dimensions = |scene: &RuntimeRenderSnapshot| {
        let key = scene.key();
        reader.image_dimensions(
            node,
            key.document_revision().get(),
            key.render_tree_revision().get(),
        )
    };
    assert_eq!(
        dimensions(&start),
        Some(serde_json::json!([60, 40, 24, 16]))
    );
    let encoded = REPLACEMENT
        .iter()
        .map(|b| format!("%{b:02X}"))
        .collect::<String>();
    let different = format!("data:image/png,{encoded}");
    for (style, source, size) in [
        (
            "visibility:hidden;width:36px;height:24px",
            None,
            [36, 24, 24, 16],
        ),
        ("width:0;height:18px", None, [0, 18, 24, 16]),
        (
            "width:19px;height:0;padding:3px",
            Some(different.as_str()),
            [19, 0, 1, 4],
        ),
        ("display:none", None, [0, 0, 0, 0]),
    ] {
        let mut operations = vec![(photo, "style", style)];
        if let Some(src) = source {
            operations.push((photo, "src", src));
        }
        s.change(&operations);
        let next = Arc::new(scene(&s));
        assert!(next.images().iter().all(|i| i.node_id() != node.id()));
        assert!(dimensions(&start).is_none());
        assert!(dimensions(&next).is_none());
        *current.lock().unwrap() = Arc::clone(&next);
        assert_eq!(dimensions(&next), Some(serde_json::json!(size)), "{style}");
    }
}
