use super::*;
use crate::session::ua_cascade::dom_layout::ancestor_clip;
use spinon_render::{CssAxisClip, CssClip};

#[test]
fn dom_layout_requires_the_same_document_and_environment() {
    let (doc, root, _) = make_layout_snapshot(
        "display:block;box-sizing:border-box;width:90px;height:56px;background-color:#123456",
        &[],
        false,
        None,
    );
    let coordinator = RuntimeUaCascadeCoordinator::new_runtime_gpu().unwrap();
    let handle = coordinator.handle();
    let reader = handle.dom_layout_reader();
    let read = |revision| reader.read(root, revision, doc.render_tree_revision().get(), false);
    let family = |revision| reader.read(root, revision, doc.render_tree_revision().get(), true);
    let revision = doc.document_revision().get();
    handle.register_document_snapshot(Arc::clone(&doc)).unwrap();
    environment(&handle, CssMediaEnvironment::MOBILE);
    let layout = wait_for_layout_state(&handle, RuntimeLayoutState::Ready)
        .completed
        .unwrap();
    let scene = Arc::new(layout.render_snapshot.clone().unwrap());
    assert!(read(revision).is_none());
    assert!(handle.install_reader(Box::new(move || Some(Arc::clone(&scene)))));
    assert!(!handle.install_reader(Box::new(|| None)));
    assert_eq!(
        read(revision).unwrap()["rect"],
        serde_json::json!([0., 0., 90., 56.])
    );
    let result = read(revision).unwrap();
    assert_eq!(result["stamp"].as_str().unwrap().split('.').count(), 7);
    assert!(result.get("clip").is_none());
    assert_eq!(result["viewport"].as_array().unwrap().len(), 2);
    assert_eq!(result["content"], serde_json::json!([0., 0., 90., 56.]));
    // 이 배치 전용 프로필은 사방의 사용값만 남긴다.
    assert!(result["overflow-x"].is_null());
    for name in ["margin", "padding", "border-width"] {
        assert_eq!(result[name], serde_json::json!([0., 0., 0., 0.]));
    }
    assert!(result.to_string().encode_utf16().count() < 2048);
    assert!(read(revision + 1).is_none());
    assert!(family(revision + 1).is_none());
    assert!(
        reader
            .read(root, revision, doc.render_tree_revision().get() + 1, false)
            .is_none()
    );
    // 프레임 신호는 JS와 계산 스레드를 함께 깨운다. 잠금이 겹치면 조회가 실패하지 않고 풀릴 때까지 기다린다.
    std::thread::scope(|scope| {
        let (locked, ready) = mpsc::channel();
        let shared = &handle.shared;
        scope.spawn(move || {
            let _state = lock(&shared.state);
            locked.send(()).unwrap();
            thread::sleep(Duration::from_millis(20));
        });
        ready.recv().unwrap();
        assert!(read(revision).is_some());
    });
    assert!(family(revision).is_some());
    environment(&handle, CssMediaEnvironment::DESKTOP);
    assert!(family(revision).is_none());
    assert!(read(revision).is_none());
    wait_for_layout_state(&handle, RuntimeLayoutState::Ready);
    assert!(read(revision).is_none());
    coordinator.shutdown().unwrap();
}

#[test]
fn dom_layout_retains_transparent_channels_and_physical_edges() {
    let bridge = crate::host::HostDocumentBridge::new_with_root_html(
        r#"<!doctype html><html lang="ko"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><style>
body {margin:0; font-family:"Arial", Times New Roman, "serif", serif;}
div {display:block; width:80px; height:46px; background:rgba(255,0,0,0); padding:1px 2px 3px 4px;
margin:5px 6px; border:2px solid blue; opacity:0.75; overflow:hidden;}
</style></head><body><div></div></body></html>"#,
    ).unwrap();
    let doc = &bridge.snapshot();
    let node = (1..=bridge.node_count() as i32).find_map(|id| {
        let h = bridge.handle(id)?;
        matches!(doc.node(h)?.kind(), spinon_core::HostNodeKind::Element(e) if e.local_name()=="div").then_some(h)
    }).unwrap();
    let coordinator =
        RuntimeUaCascadeCoordinator::new_runtime_gpu_root_html_default_render().unwrap();
    let handle = coordinator.handle();
    environment(&handle, CssMediaEnvironment::MOBILE);
    handle
        .register_document_snapshot(Arc::new(bridge.snapshot()))
        .unwrap();
    let state = handle.wait_for_layout_snapshot(std::time::Duration::from_secs(8));
    assert!(state.error.is_none(), "{:?}", state.error);
    let scene = Arc::new(state.completed.unwrap().render_snapshot.clone().unwrap());
    assert!(handle.install_reader(Box::new(move || Some(Arc::clone(&scene)))));
    let reader = handle.dom_layout_reader();
    let read = |family| {
        reader
            .read(
                node,
                doc.document_revision().get(),
                doc.render_tree_revision().get(),
                family,
            )
            .unwrap()
    };
    let result = read(false);
    assert_eq!(result["font-family"], true);
    assert_eq!(
        read(true),
        serde_json::json!({"font-family": r#"Arial, "Times New Roman", "serif", serif"#})
    );
    assert_eq!(
        result["background-color"],
        serde_json::json!([1., 0., 0., 0.])
    );
    assert_eq!(result["opacity"], "0.75");
    assert_eq!(result["visibility"], "visible");
    assert_eq!(result["overflow-x"], "hidden");
    assert_eq!(result["overflow-y"], "hidden");
    assert_eq!(result["padding"], serde_json::json!([1., 2., 3., 4.]));
    assert_eq!(result["margin"], serde_json::json!([5., 6., 5., 6.]));
    assert_eq!(result["border-width"], serde_json::json!([2., 2., 2., 2.]));
    assert_eq!(result["content"], serde_json::json!([4., 1., 80., 46.]));
    coordinator.shutdown().unwrap();
}

#[test]
fn scrollports_keep_edge_contact_distinct_from_separation() {
    let x = |a, b| CssClip::unconstrained().with_x(CssAxisClip::new(a, b).unwrap());
    let y = |a, b| CssClip::unconstrained().with_y(CssAxisClip::new(a, b).unwrap());
    // 뷰포트 밖 범위와 반대 축의 제한 없음이 관찰자별 교차 계산까지 보존된다.
    assert_eq!(
        ancestor_clip(2., [(x(-12., 400.), [4, 0])].into_iter()),
        Some([Some(-14.), None, Some(398.), None])
    );
    let limits = [
        (x(8., 152.), [7, 99]),
        (y(4., 300.), [0, 16]),
        (y(240., 350.), [0, 0]),
    ];
    let edges = ancestor_clip(2., limits.into_iter());
    assert_eq!(edges, Some([4.5, 240., 148.5, 292.].map(Some)));
    assert_eq!(edges, ancestor_clip(2., limits.into_iter().rev()));
    assert_eq!(ancestor_clip(1., std::iter::empty()), None);
    for end in [15., 16., 17.] {
        let clips = [(x(0., end), [0, 0]), (x(16., 60.), [0, 0])];
        assert_eq!(
            ancestor_clip(1., clips.into_iter()),
            Some([Some(16.), None, Some(f64::from(end)), None])
        );
    }
}

#[test]
fn dom_layout_reports_outer_display_without_inventing_inline_geometry() {
    let mut samples = Vec::new();
    for parent in ["block", "flex", "grid"] {
        let html = format!(
            r#"<!doctype html><html lang="ko"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><style>
body {{margin:0}}
div {{display:{parent};width:240px;font-size:20px}}
span {{width:32px;height:32px}}
.a {{display:inline-block}} .b {{display:inline-flex}} .c {{display:inline-grid}}
p {{display:flow-root}} .item {{display:list-item;list-style-type:none}}
</style></head><body><div><span class="a">A</span><span class="b">B</span><span class="c">C</span></div><p></p><p class="item"></p></body></html>"#
        );
        let bridge = crate::host::HostDocumentBridge::new_with_root_html(&html).unwrap();
        let doc = bridge.snapshot();
        let coordinator =
            RuntimeUaCascadeCoordinator::new_runtime_gpu_root_html_default_render().unwrap();
        let handle = coordinator.handle();
        environment(&handle, CssMediaEnvironment::MOBILE);
        handle
            .register_document_snapshot(Arc::new(bridge.snapshot()))
            .unwrap();
        let state = handle.wait_for_layout_snapshot(std::time::Duration::from_secs(8));
        assert!(state.error.is_none(), "{:?}", state.error);
        let scene = Arc::new(state.completed.unwrap().render_snapshot.clone().unwrap());
        assert!(handle.install_reader(Box::new(move || Some(Arc::clone(&scene)))));
        let nodes=(1..=bridge.node_count() as i32).filter_map(|id| {
            let h=bridge.handle(id)?;
            matches!(doc.node(h)?.kind(),spinon_core::HostNodeKind::Element(e) if matches!(e.local_name(),"span"|"p")).then_some(h)
        });
        let mut values = Vec::new();
        for node in nodes {
            let row = handle
                .dom_layout_reader()
                .read(
                    node,
                    doc.document_revision().get(),
                    doc.render_tree_revision().get(),
                    false,
                )
                .unwrap();
            if parent == "block" && values.len() < 3 {
                for name in ["rect", "width", "height", "content", "border-width"] {
                    assert!(row.get(name).is_none(), "{name}");
                }
            }
            values.push(row["display"].as_str().unwrap_or("missing").to_string());
        }
        coordinator.shutdown().unwrap();
        samples.push(values);
    }
    assert_eq!(
        samples,
        [
            [
                "inline-block",
                "inline-flex",
                "inline-grid",
                "flow-root",
                "list-item"
            ],
            ["block", "flex", "grid", "flow-root", "list-item"],
            ["block", "flex", "grid", "flow-root", "list-item"],
        ]
    );
}
