use super::*;
use spinon_core::HostNodeKind;

const PAGE: &str = r#"<!doctype html><html lang="ko"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><style>
body {margin:0}
input {display:block;width:60px;height:30px}
.marker {width:10px;height:10px}
#left:focus ~ .marker {width:52px}
#right:focus-visible ~ .marker {width:81px}
.group:focus-within .marker {height:26px}
</style></head><body><div class="group"><input id="left"><input id="right" readonly><div class="marker"></div></div></body></html>"#;

#[test]
fn focus_updates_ancestor_and_sibling_without_reusing_the_previous_style_or_layout() {
    let doc = HostDocumentBridge::new_with_parsed_root_html(
        crate::root_html::ParsedRootHtml::parse(PAGE).unwrap(),
        true,
    )
    .unwrap();
    let base = doc.snapshot();
    let inputs = (1..=doc.node_count() as i32)
        .filter_map(|i| doc.handle(i))
        .filter(|&h| matches!(base.node(h).unwrap().kind(), HostNodeKind::Element(e) if e.local_name()=="input"))
        .collect::<Vec<_>>();
    let marker = doc.handle(divs(&doc)[1]).unwrap().id().get();
    let (warm, _seen) = worker(false);
    let handle = warm.handle();
    let initial = publish(&warm, &doc, 320.);
    let mut previous = initial.render_snapshot.as_ref().unwrap().key();
    for (target, width, height) in [
        (Some(0), 52., 26.),
        (Some(1), 81., 26.),
        (Some(0), 52., 26.),
        (None, 10., 10.),
    ] {
        let next = match target {
            Some(index) => base.clone().with_editor_focus(inputs[index], None),
            None => base.clone(),
        };
        handle.register_snapshot(Arc::new(next), true).unwrap();
        assert!(handle.document_for_scene(previous).is_none());
        let result = handle.wait_for_layout_snapshot(Duration::from_secs(10));
        assert!(result.error.is_none(), "{:?}", result.error);
        let layout = result.completed.unwrap();
        assert!(!layout.cache_hit);
        assert_eq!(layout.key.document_revision, initial.key.document_revision);
        assert_eq!(
            layout.key.render_tree_revision,
            initial.key.render_tree_revision
        );
        assert_eq!(
            layout.key.style_revision.get(),
            previous.style_revision().get() + 1
        );
        let frame = layout
            .frames
            .iter()
            .find(|frame| frame.node_id == marker)
            .unwrap();
        assert_eq!((frame.width, frame.height), (width, height));
        previous = layout.render_snapshot.as_ref().unwrap().key();
        assert!(handle.document_for_scene(previous).is_some());
    }
    assert_eq!(base, doc.snapshot());
}
