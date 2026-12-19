use super::*;

#[test]
fn c124_empty_document_produces_empty_frames_and_render_snapshot() {
    let snapshot = Arc::new(HostDocument::new().unwrap().snapshot());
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
    assert!(calculation.roots.is_empty());

    let layout = calculation.layout.unwrap();
    assert!(layout.frames.is_empty());
    let render_snapshot = layout
        .render_snapshot
        .expect("paint-enabled empty documents publish an empty render snapshot");
    assert!(render_snapshot.boxes().is_empty());
    assert!(render_snapshot.paint_commands().is_empty());
}
