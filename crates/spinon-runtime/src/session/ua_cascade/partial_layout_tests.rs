use super::*;
use crate::host::{DocumentBatchOperation, HostDocumentBridge};
use spinon_layout::PartialLayoutStats;

const HTML: &str = r#"<!doctype html><html lang="ko"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><style>
body { margin:0 }
.row { display:flex; width:320px; height:160px }
.row > div { display:flex; width:100px; height:80px }
.row > div > div { width:30px; height:40px; background-color:red }
</style></head><body><div class="row"><div><div></div></div><div><div></div></div></div><p>abc</p></body></html>"#;

fn worker(
    cold: bool,
) -> (
    RuntimeUaCascadeCoordinator,
    mpsc::Receiver<PartialLayoutStats>,
) {
    let (send, receive) = mpsc::channel();
    let worker = RuntimeUaCascadeCoordinator::start_worker(move |request, resources| {
        if cold {
            resources.partial_layout = Default::default();
        }
        let result = compute_request_for_root_html_default_render(request, resources)?;
        send.send(resources.partial_layout.stats()).unwrap();
        Ok(result)
    })
    .unwrap();
    (worker, receive)
}

fn divs(doc: &HostDocumentBridge) -> Vec<i32> {
    let snapshot = doc.snapshot();
    (1..=doc.node_count() as i32)
        .filter(|&id| {
            let kind = snapshot.node(doc.handle(id).unwrap()).unwrap().kind();
            matches!(kind, spinon_core::HostNodeKind::Element(e) if e.local_name()=="div")
        })
        .collect()
}

fn change(doc: &mut HostDocumentBridge, node: i32, style: &str) {
    doc.commit(&[DocumentBatchOperation::SetAttribute {
        node,
        name: "style".into(),
        value: style.encode_utf16().collect(),
    }])
    .unwrap();
}

fn publish(
    worker: &RuntimeUaCascadeCoordinator,
    doc: &HostDocumentBridge,
    width: f32,
) -> Arc<RuntimeLayoutCompleted> {
    let handle = worker.handle();
    handle
        .set_environment(width, 480., 1., CssMediaEnvironment::MOBILE)
        .unwrap();
    handle
        .register_document_snapshot(Arc::new(doc.snapshot()))
        .unwrap();
    let result = handle.wait_for_layout_snapshot(Duration::from_secs(8));
    assert!(result.error.is_none(), "{:?}", result.error);
    let completed = result.completed.unwrap();
    assert!(!completed.cache_hit);
    assert_eq!(
        completed.key.document_revision,
        doc.snapshot().document_revision().get()
    );
    completed
}

#[test]
fn partial_layout_matches_fresh_worker_and_repaints_the_same_geometry() {
    let mut doc = HostDocumentBridge::new_with_root_html(HTML).unwrap();
    let ids = divs(&doc);
    assert_eq!(ids.len(), 5);
    let (warm, seen) = worker(false);
    let (cold, control) = worker(true);
    let compare = |doc: &HostDocumentBridge| {
        let layout = publish(&warm, doc, 320.);
        let fresh = publish(&cold, doc, 320.);
        let stats = seen.recv().unwrap();
        assert_eq!(control.recv().unwrap(), PartialLayoutStats::default());
        assert_eq!(layout.key, fresh.key);
        assert_eq!(layout.frames, fresh.frames);
        assert_eq!(layout.used_box_edges, fresh.used_box_edges);
        assert_eq!(layout.render_snapshot, fresh.render_snapshot);
        eprintln!("worker stats {stats:?}");
        (layout, stats)
    };
    let (before, first) = compare(&doc);
    assert_eq!(first, PartialLayoutStats::default());
    change(&mut doc, ids[4], "background-color:blue");
    let (paint, stats) = compare(&doc);
    assert_eq!(stats.reused_frames, 2);
    assert_eq!(before.frames, paint.frames);
    assert_ne!(
        before.render_snapshot.as_ref().unwrap().boxes(),
        paint.render_snapshot.as_ref().unwrap().boxes()
    );
    change(&mut doc, ids[4], "width:50px");
    let (_, stats) = compare(&doc);
    assert_eq!(stats.reused_frames, 1);
    change(&mut doc, ids[1], "width:146px");
    let (moved, stats) = compare(&doc);
    assert_eq!(stats.reused_frames, 0);
    assert!(stats.reused_layouts > 0);
    let right = doc.handle(ids[4]).unwrap().id().get();
    let x = |l: &RuntimeLayoutCompleted| l.frames.iter().find(|f| f.node_id == right).unwrap().x;
    assert_eq!((x(&before), x(&moved)), (100., 146.));
    change(&mut doc, ids[1], "position:relative;left:10px");
    assert_eq!(compare(&doc).1, PartialLayoutStats::default());
    change(&mut doc, ids[1], "width:100px");
    assert_eq!(compare(&doc).1, PartialLayoutStats::default());
}

#[test]
fn partial_layout_drops_a_computation_superseded_before_publication() {
    let mut doc = HostDocumentBridge::new_with_root_html(HTML).unwrap();
    let ids = divs(&doc);
    let (notify, started) = mpsc::channel();
    let (resume, wait) = mpsc::channel();
    let first = std::cell::Cell::new(true);
    let worker = RuntimeUaCascadeCoordinator::start_worker(move |request, resources| {
        let result = compute_request_for_root_html_default_render(request, resources)?;
        notify.send(resources.partial_layout.stats()).unwrap();
        if first.replace(false) {
            wait.recv_timeout(Duration::from_secs(8)).unwrap();
        }
        Ok(result)
    })
    .unwrap();
    let handle = worker.handle();
    handle
        .set_environment(320., 480., 1., CssMediaEnvironment::MOBILE)
        .unwrap();
    handle
        .register_document_snapshot(Arc::new(doc.snapshot()))
        .unwrap();
    let next = || started.recv_timeout(Duration::from_secs(8)).unwrap();
    assert_eq!(next(), PartialLayoutStats::default());
    change(&mut doc, ids[2], "width:42px");
    handle
        .register_document_snapshot(Arc::new(doc.snapshot()))
        .unwrap();
    resume.send(()).unwrap();
    assert_eq!(next(), PartialLayoutStats::default());
    let ready = handle.wait_for_layout_snapshot(Duration::from_secs(8));
    assert_eq!(
        ready.completed.unwrap().key.document_revision,
        doc.snapshot().document_revision().get()
    );
    change(&mut doc, ids[2], "width:48px");
    publish(&worker, &doc, 320.);
    assert_eq!(next().reused_frames, 1);
}

#[test]
fn measured_flex_items_use_the_current_content_box_after_sibling_edits() {
    const INPUT: &str = r#"<!doctype html><html lang="ko"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><style>
body {margin:0}
.row {display:flex; width:256px; height:160px; gap:8px}
.rail {flex:0 0 40px; height:40px}
.tile {display:block; container:tile / size; flex:1 1 0px; height:80%; box-sizing:border-box; padding:8px; border:8px solid}
.unit {width:100cqw; height:25cqb}
.wide {width:220px; height:8px}
.badge {width:35px; height:12px}
@container tile (width >= 160px) {.badge {width:72px}}
</style></head><body><div class="row"><div class="rail"></div><div class="tile"><div class="unit"></div><div class="wide"></div><div class="badge"></div></div></div></body></html>"#;
    let mut doc = HostDocumentBridge::new_with_root_html(INPUT).unwrap();
    let ids = divs(&doc);
    let (warm, _seen) = worker(false);
    for (rail, width, badge) in [
        ("", 176., 72.),
        ("flex-basis:80px", 136., 35.),
        ("display:none", 224., 72.),
        ("flex-basis:216px", 0., 35.),
        ("flex-basis:40.5px", 175.5, 72.),
        ("flex-basis:40px", 176., 72.),
    ] {
        if !rail.is_empty() {
            change(&mut doc, ids[1], rail);
        }
        let layout = publish(&warm, &doc, 320.);
        let (cold, _control) = worker(true);
        let fresh = publish(&cold, &doc, 320.);
        assert_eq!(layout.frames, fresh.frames);
        assert_eq!(layout.used_box_edges, fresh.used_box_edges);
        let frame = |i: usize| {
            let id = doc.handle(ids[i]).unwrap().id().get();
            layout.frames.iter().find(|f| f.node_id == id).unwrap()
        };
        assert_eq!((frame(2).width, frame(2).height), (width + 32., 128.));
        assert_eq!((frame(3).width, frame(3).height), (width, 24.));
        assert_eq!(frame(4).width, 220.);
        assert_eq!(frame(5).width, badge);
    }
}

#[test]
fn measured_flex_items_do_not_activate_a_zero_query_before_the_first_measurement() {
    const INPUT: &str = r#"<!doctype html><html lang="ko"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><style>
body {margin:0}
.row {display:flex; width:240px; height:160px}
.tile {display:block;container:card / inline-size;flex:auto}
.nested {display:flex; width:50cqi}
.inner {display:block;container-type:inline-size;flex:1}
.unit {width:50cqw; height:10cqh}
@container card (width:0px) {.unit {filter:blur(1px)}}
@container card (width >= 200px) {.nested {width:75cqw}}
</style></head><body><div class="row"><div class="tile"><div class="nested"><div class="inner"><div class="unit"></div></div></div></div></div></body></html>"#;
    let mut doc = HostDocumentBridge::new_with_root_html(INPUT).unwrap();
    let ids = divs(&doc);
    let (warm, _seen) = worker(false);
    for (width, expected) in [(240, 90.), (160, 40.), (240, 90.)] {
        change(&mut doc, ids[0], &format!("width:{width}px"));
        let layout = publish(&warm, &doc, 320.);
        let id = doc.handle(ids[4]).unwrap().id().get();
        let frame = layout.frames.iter().find(|f| f.node_id == id).unwrap();
        assert_eq!((frame.width, frame.height), (expected, 48.));
    }
}

#[test]
fn measured_column_items_use_the_allocated_height_and_restore_after_sibling_edits() {
    const INPUT: &str = r#"<!doctype html><html lang="ko"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><style>
body {margin:0}
.box {display:flex; width:160px; height:256px; gap:8px}
.rail {flex:0 0 40px; width:40px}
.tile {display:block; container:tile / size; flex:1 1 0px; width:80%; box-sizing:border-box; padding:8px; border:8px solid}
.one {width:25cqw; height:100cqh}
.two {width:25cqi; height:50cqb}
.tall {width:8px; height:220px}
.badge {width:35px; height:12px}
@container tile (height >= 160px) {.badge {width:72px}}
</style></head><body><div class="box"><div class="rail"></div><div class="tile"><div class="one"></div><div class="two"></div><div class="tall"></div><div class="badge"></div></div></div></body></html>"#;
    for (direction, sizing) in [
        ("column", "flex-basis:0px"),
        ("column-reverse", "flex-basis:0px"),
        ("column", "flex-basis:auto"),
        ("column", "height:148px;flex-basis:auto"),
    ] {
        let mut doc = HostDocumentBridge::new_with_root_html(INPUT).unwrap();
        let ids = divs(&doc);
        change(&mut doc, ids[0], &format!("flex-direction:{direction}"));
        change(&mut doc, ids[2], sizing);
        let (warm, _seen) = worker(false);
        for (rail, height, badge) in [
            ("", 176., 72.),
            ("flex-basis:80px", 136., 35.),
            ("display:none", 224., 72.),
            ("flex-basis:216px", 0., 35.),
            ("flex-basis:40.5px", 175.5, 72.),
            ("flex-basis:40px", 176., 72.),
        ] {
            if !rail.is_empty() {
                change(&mut doc, ids[1], rail);
            }
            let layout = publish(&warm, &doc, 320.);
            let (cold, _control) = worker(true);
            let fresh = publish(&cold, &doc, 320.);
            assert_eq!(layout.frames, fresh.frames);
            assert_eq!(layout.used_box_edges, fresh.used_box_edges);
            let frame = |i: usize| {
                let id = doc.handle(ids[i]).unwrap().id().get();
                layout.frames.iter().find(|f| f.node_id == id).unwrap()
            };
            assert_eq!(
                (frame(2).width, frame(2).height),
                (128., height + 32.),
                "{direction} {sizing} {rail}"
            );
            let top = if direction == "column-reverse" {
                0.
            } else {
                224. - height
            };
            assert_eq!((frame(2).x, frame(2).y), (0., top));
            assert_eq!((frame(3).x, frame(3).y), (16., top + 16.));
            assert_eq!((frame(3).width, frame(3).height), (24., height));
            assert_eq!((frame(4).x, frame(4).y), (16., top + 16. + height));
            assert_eq!((frame(4).width, frame(4).height), (24., height * 0.5));
            assert_eq!(frame(5).height, 220.);
            assert_eq!(frame(6).width, badge);
        }
    }
}

#[test]
fn measured_column_inline_size_preserves_intrinsic_height() {
    const INPUT: &str = r#"<!doctype html><html lang="ko"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><style>
body {margin:0}
.box {display:flex; flex-direction:column; width:160px; height:256px}
.tile {display:block; container-type:inline-size; width:80%; flex:0 0 auto}
.unit {width:50cqw; height:80px}
</style></head><body><div class="box"><div class="tile"><div class="unit"></div></div></div></body></html>"#;
    let doc = HostDocumentBridge::new_with_root_html(INPUT).unwrap();
    let ids = divs(&doc);
    let (warm, _seen) = worker(false);
    let layout = publish(&warm, &doc, 320.);
    for (i, width) in [(1, 128.), (2, 64.)] {
        let id = doc.handle(ids[i]).unwrap().id().get();
        let frame = layout.frames.iter().find(|f| f.node_id == id).unwrap();
        assert_eq!((frame.width, frame.height), (width, 80.));
    }
}
