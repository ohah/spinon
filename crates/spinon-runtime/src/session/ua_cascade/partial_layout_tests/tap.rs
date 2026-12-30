use super::*;

#[test]
fn tap_replaces_layout_and_restores_it_without_a_document_edit() {
    let page = HTML.replace(
        "</style>",
        ".row:active > div:active + div {width:130px}</style>",
    );
    let mut doc = HostDocumentBridge::new_with_parsed_root_html(
        crate::root_html::ParsedRootHtml::parse(&page).unwrap(),
        true,
    )
    .unwrap();
    let ids = divs(&doc);
    let hit = doc.handle(ids[2]).unwrap().id();
    let marker = doc.handle(ids[3]).unwrap().id().get();
    let (warm, _seen) = worker(false);
    let handle = warm.handle();
    let initial = publish(&warm, &doc, 320.);
    let mut previous = initial.render_snapshot.as_ref().unwrap().key();
    for (active, width) in [(true, 130.), (false, 100.)] {
        if active {
            doc.begin_tap(hit, std::time::Instant::now());
        } else {
            doc.release_tap();
        }
        handle
            .register_snapshot(Arc::new(doc.snapshot()), true)
            .unwrap();
        assert!(handle.document_for_scene(previous).is_none());
        let result = handle.wait_for_layout_snapshot(Duration::from_secs(10));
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
        assert_eq!(frame.width, width);
        previous = layout.render_snapshot.as_ref().unwrap().key();
    }
}
