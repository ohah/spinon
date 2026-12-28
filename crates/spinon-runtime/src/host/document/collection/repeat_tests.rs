use super::super::{
    DocumentBatchOperation as Op, HostDocumentBridge, collection_tests::call_collection_callback,
};

fn bridge() -> HostDocumentBridge {
    let mut doc = HostDocumentBridge::new().unwrap();
    doc.commit(&[
        Op::CreateElement {
            id: 1,
            namespace: String::new(),
            name: "div".to_owned(),
        },
        Op::CreateText {
            id: 2,
            data: vec![2],
        },
        Op::CreateText {
            id: 3,
            data: vec![3],
        },
        Op::Append { parent: 1, node: 2 },
        Op::Append { parent: 1, node: 3 },
    ])
    .unwrap();
    doc
}

fn sweep(doc: &mut HostDocumentBridge, ids: &[i32]) -> Vec<i32> {
    let mut result = vec![-1; doc.node_count() as usize];
    let (status, n, reason) = call_collection_callback(doc, ids, &mut result);
    assert_eq!(status, 0, "{reason}");
    assert!(result[n..].iter().all(|v| *v == -1));
    result.truncate(n);
    result
}

#[test]
fn only_an_identical_verified_root_slice_can_skip_a_full_traversal() {
    let mut doc = bridge();
    let mut input = [2, 3];
    assert!(!doc.unchanged_roots(&input));
    assert!(sweep(&mut doc, &input).is_empty());
    assert!(doc.unchanged_roots(&input));
    input.swap(0, 1);
    assert!(!doc.unchanged_roots(&input));
    assert!(doc.unchanged_roots(&[2, 3]));
    assert!(sweep(&mut doc, &input).is_empty());
    assert!(doc.verified_scan.is_none());
    assert!(sweep(&mut doc, &[2]).is_empty());
    assert!(!doc.unchanged_roots(&[3]));
    assert!(sweep(&mut doc, &[3]).is_empty());
    let revision = doc.document_revision();
    assert_eq!(sweep(&mut doc, &[]), [1, 2, 3]);
    assert_eq!(revision, doc.document_revision());
    assert!(doc.verified_scan.is_none());
    assert!(sweep(&mut doc, &[]).is_empty());
    assert!(doc.unchanged_roots(&[]));
}

#[test]
fn cached_results_do_not_bypass_output_capacity_or_bad_roots() {
    let mut doc = bridge();
    for bad in [&[0, 3][..], &[3, 3], &[-1, 2], &[2, 4]] {
        sweep(&mut doc, &[2, 3]);
        assert!(doc.unchanged_roots(&[2, 3]));
        let mut output = [-1; 3];
        let (status, size, _) = call_collection_callback(&mut doc, &[2, 3], &mut output[..2]);
        assert_eq!((status, size), (1, 3));
        let (status, size, _) = call_collection_callback(&mut doc, bad, &mut output);
        assert_eq!((status, size), (-2, 0));
        assert_eq!(output, [-1; 3]);
        assert_eq!(doc.node_count(), 3);
        assert!(doc.verified_scan.is_none());
    }
}

#[test]
fn owner_generation_revisions_and_rejected_changes_break_reuse() {
    let mut doc = bridge();
    sweep(&mut doc, &[2]);
    let mut other = bridge();
    other.verified_scan = doc.verified_scan.take();
    assert!(!other.unchanged_roots(&[2]));
    sweep(&mut other, &[2]);
    std::mem::swap(&mut other.owner, &mut other.renderer);
    assert!(!other.unchanged_roots(&[2]));
    sweep(&mut doc, &[2]);
    let revision = doc.document_revision();
    assert!(doc.commit(&[Op::Append { parent: 2, node: 1 }]).is_err());
    assert_eq!(doc.document_revision(), revision);
    assert!(doc.verified_scan.is_none());
    sweep(&mut doc, &[2]);
    doc.commit(&[Op::SetText {
        node: 2,
        data: vec![4],
    }])
    .unwrap();
    assert!(!doc.unchanged_roots(&[2]));
    sweep(&mut doc, &[2]);
    doc.commit(&[Op::Remove { parent: 1, node: 2 }]).unwrap();
    assert_eq!(sweep(&mut doc, &[2]), [1, 3]);
    assert!(doc.verified_scan.is_none());
    assert_eq!(doc.string_units(), 1);
}

#[test]
fn reuse_matches_full_sweep_across_1024_root_and_document_changes() {
    let (mut fast, mut full) = (bridge(), bridge());
    let mut hits = 0;
    for round in 0..1024 {
        let mut roots = vec![if round % 3 == 0 { 3 } else { 2 }];
        let mut batch = vec![];
        if round % 4 == 0 {
            batch.push(Op::SetText {
                node: 3,
                data: vec![round as u16; 2],
            });
        }
        if round % 8 == 1 {
            batch.push(Op::Append { parent: 0, node: 1 });
        }
        if round % 8 == 2 {
            batch.push(Op::Remove { parent: 0, node: 1 });
        }
        if round % 8 == 5 {
            batch.push(Op::CreateText {
                id: 4 + round,
                data: vec![7],
            });
            roots.push(4 + round);
        }
        if !batch.is_empty() {
            fast.commit(&batch).unwrap();
            full.commit(&batch).unwrap();
        }
        for _ in 0..2 {
            hits += usize::from(fast.unchanged_roots(&roots));
            full.verified_scan = None;
            let baseline = sweep(&mut full, &roots);
            assert_eq!(sweep(&mut fast, &roots), baseline);
            assert_eq!(fast.document_revision(), full.document_revision());
            assert_eq!(fast.render_tree_revision(), full.render_tree_revision());
            assert_eq!(fast.string_units(), full.string_units());
            assert!(fast.handles.keys().eq(full.handles.keys()));
            let value = |doc: &HostDocumentBridge| {
                doc.document.text_content(doc.handle(1).unwrap()).unwrap()
            };
            assert_eq!(value(&fast), value(&full));
        }
    }
    assert!(hits >= 896);
    assert_eq!(sweep(&mut fast, &[]), [1, 2, 3]);
    assert_eq!(sweep(&mut full, &[]), [1, 2, 3]);
}
