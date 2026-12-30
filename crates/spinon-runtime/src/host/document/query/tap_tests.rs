use super::{HostDocumentBridge, QUERY_SELECTOR, tests::query};
use crate::host::DocumentBatchOperation as Op;
use std::time::{Duration, Instant};

fn active(b: &mut HostDocumentBridge, expected: &str) {
    let mut out = [0; 64];
    let (status, result) = query(
        b,
        QUERY_SELECTOR,
        0,
        1,
        &":active".encode_utf16().collect::<Vec<_>>(),
        &mut out,
    );
    assert_eq!(status, 0);
    assert_eq!(
        String::from_utf16_lossy(&out[..result.output_length]),
        expected
    );
}

#[test]
fn tap_tracks_the_hit_path_without_mutating_the_document() {
    let mut b = HostDocumentBridge::new().unwrap();
    let mut operations = vec![];
    for (id, parent, name) in [
        (1, 0, "div"),
        (2, 1, "button"),
        (3, 2, "span"),
        (4, 1, "button"),
    ] {
        operations.push(Op::CreateElement {
            id,
            namespace: "http://www.w3.org/1999/xhtml".into(),
            name: name.into(),
        });
        operations.push(Op::Append { parent, node: id });
    }
    operations.push(Op::SetAttribute {
        node: 4,
        name: "disabled".into(),
        value: vec![],
    });
    b.commit_renderer(&operations).unwrap();
    let doc = b.snapshot();
    let key = spinon_render::RuntimeRenderKey::new(
        doc.generation(),
        doc.document_revision(),
        doc.render_tree_revision(),
        spinon_core::StyleRevision::INITIAL,
        spinon_core::EnvironmentRevision::INITIAL,
    );
    let hit = b.handle(3).unwrap().id();
    let disabled = b.handle(4).unwrap().id();
    let now = Instant::now();
    active(&mut b, "");
    assert_eq!(b.presented_target(key, hit), Ok(Some(2)));
    b.begin_tap(hit, now);
    let first = b.tap_deadline().unwrap();
    active(&mut b, "1,2,3");
    assert_eq!(doc, b.document.snapshot());
    assert_eq!(b.presented_target(key, disabled), Ok(None));
    b.begin_tap(disabled, now + Duration::from_millis(20));
    assert_eq!(b.tap_deadline(), Some(first + Duration::from_millis(20)));
    active(&mut b, "1,4");
    b.release_tap();
    assert_eq!(doc, b.snapshot());
    active(&mut b, "");

    b.begin_tap(hit, now);
    assert!(
        b.commit_renderer(&[Op::Remove { parent: 4, node: 3 }])
            .is_err()
    );
    active(&mut b, "1,2,3");
    b.commit_renderer(&[Op::Append { parent: 4, node: 3 }])
        .unwrap();
    active(&mut b, "");
    assert!(b.tap_deadline().is_none());
    assert!(b.presented_target(key, hit).is_err());
    b.begin_tap(hit, now);
    active(&mut b, "1,4,3");
    b.commit_renderer(&[Op::Remove { parent: 1, node: 4 }])
        .unwrap();
    assert!(b.tap_deadline().is_none());
    b.commit_renderer(&[Op::Append { parent: 1, node: 4 }])
        .unwrap();
    active(&mut b, "");
}
