use super::*;
use crate::session::ua_cascade::dom_layout::viewport_clip;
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
    let read = |revision| reader.read(root, revision, doc.render_tree_revision().get());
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
    assert!(read(revision + 1).is_none());
    assert!(
        reader
            .read(root, revision, doc.render_tree_revision().get() + 1)
            .is_none()
    );
    {
        let _state = lock(&handle.shared.state);
        assert!(read(revision).is_none());
    }
    environment(&handle, CssMediaEnvironment::DESKTOP);
    assert!(read(revision).is_none());
    wait_for_layout_state(&handle, RuntimeLayoutState::Ready);
    assert!(read(revision).is_none());
    coordinator.shutdown().unwrap();
}

#[test]
fn scrollports_keep_edge_contact_distinct_from_separation() {
    let x = |a, b| CssClip::unconstrained().with_x(CssAxisClip::new(a, b).unwrap());
    let y = |a, b| CssClip::unconstrained().with_y(CssAxisClip::new(a, b).unwrap());
    let viewport = [320., 480.];
    let limits = [
        (x(8., 152.), [7, 99]),
        (y(4., 300.), [0, 16]),
        (y(240., 350.), [0, 0]),
    ];
    let edges = viewport_clip(viewport, 2., limits.into_iter());
    assert_eq!(edges, Some([4.5, 240., 148.5, 292.]));
    assert_eq!(edges, viewport_clip(viewport, 2., limits.into_iter().rev()));
    assert_eq!(viewport_clip(viewport, 1., std::iter::empty()), None);
    for end in [15., 16., 17.] {
        let clips = [(x(0., end), [0, 0]), (x(16., 60.), [0, 0])];
        assert_eq!(
            viewport_clip(viewport, 1., clips.into_iter()),
            Some([16., 0., f64::from(end), 480.])
        );
    }
}
