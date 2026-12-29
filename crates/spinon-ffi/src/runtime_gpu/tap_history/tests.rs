use super::*;
use spinon_core::{
    AttributeName, DocumentChangeBatch, DocumentOperation as Op, EnvironmentRevision, HostDocument,
    HostNodeHandle, HostParent, OwnerId, StyleRevision,
};
use spinon_render::{CssRect, CssSize, RuntimePaint, RuntimeRenderKey};

struct Page {
    doc: HostDocument,
    button: HostNodeHandle,
    second: HostNodeHandle,
    title: HostNodeHandle,
}

fn update(doc: &mut HostDocument, ops: impl IntoIterator<Item = Op>) {
    let mut batch = DocumentChangeBatch::new(OwnerId::new(1).unwrap(), doc.document_revision());
    for op in ops {
        batch.push(op);
    }
    doc.commit(batch).unwrap();
}

impl Page {
    fn new() -> Self {
        let mut doc = HostDocument::new().unwrap();
        let button = doc.reserve_node_handle().unwrap();
        let second = doc.reserve_node_handle().unwrap();
        let title = doc.reserve_node_handle().unwrap();
        for node in [button, second] {
            update(
                &mut doc,
                [
                    Op::CreateElement {
                        node,
                        namespace: "http://www.w3.org/1999/xhtml".into(),
                        local_name: "button".into(),
                    },
                    Op::InsertBefore {
                        node,
                        parent: HostParent::Root,
                        before: None,
                    },
                ],
            );
        }
        update(
            &mut doc,
            [
                Op::CreateText {
                    node: title,
                    data: "계속".into(),
                },
                Op::InsertBefore {
                    node: title,
                    parent: HostParent::Node(button),
                    before: None,
                },
            ],
        );
        Self {
            doc,
            button,
            second,
            title,
        }
    }

    fn frame(&self, book: &mut TapHistory, n: u64, x: f32, cover: bool) {
        let doc = self.doc.snapshot();
        let key = RuntimeRenderKey::new(
            doc.generation(),
            doc.document_revision(),
            doc.render_tree_revision(),
            StyleRevision::INITIAL,
            EnvironmentRevision::INITIAL,
        );
        let make = |node, left, order| {
            RuntimeRenderBox::new(
                node,
                CssRect::new(left, 0., 80., 50.).unwrap(),
                RuntimePaint::None,
                order,
            )
        };
        let scene = RuntimeRenderSnapshot::new(
            key,
            CssSize::new(300., 200.).unwrap(),
            vec![
                make(self.button.id(), x, 0),
                make(self.second.id(), if cover { 0. } else { 110. }, 1),
            ],
        )
        .unwrap();
        book.remember(n, 100 + n, Arc::new(doc), Arc::new(scene));
    }

    fn attr(&mut self, node: HostNodeHandle, key: &str, value: &str) {
        update(
            &mut self.doc,
            [Op::SetAttribute {
                node,
                name: AttributeName::new(None, key).unwrap(),
                value: value.into(),
            }],
        );
    }
}

const P: [f32; 2] = [40., 20.];

#[test]
fn unrelated_update_keeps_target_but_same_place_replacement_and_transient_cover_do_not() {
    let mut page = Page::new();
    let mut book = TapHistory::default();
    page.frame(&mut book, 1, 0., false);
    page.attr(page.second, "aria-label", "다른 곳");
    page.frame(&mut book, 2, 0., false);
    assert!(book.matches(1, 2, 102, P));
    assert!(!book.matches(1, 2, 101, P));
    assert!(!book.matches(1, 1, 102, P));
    assert!(!book.matches(1, 2, 102, [90., 20.]));
    assert!(!book.matches(1, 2, 102, [f32::NAN, 20.]));
    page.frame(&mut book, 3, 0., true);
    assert!(!book.matches(2, 3, 103, P));
    page.frame(&mut book, 4, 0., false);
    assert!(!book.matches(2, 4, 104, P));
    page.frame(&mut book, 5, 1., false);
    assert!(!book.matches(4, 5, 105, P));
    page.frame(&mut book, 6, 1., false);
    assert!(book.matches(5, 6, 106, P));
    let other = Page::new();
    other.frame(&mut book, 7, 1., false);
    assert!(!book.matches(6, 7, 107, P));
}

#[test]
fn disabled_special_and_renamed_buttons_never_opt_in_by_position() {
    for (key, value) in [
        ("disabled", ""),
        ("data-spinon-back", "true"),
        ("id", "spinon-camera-permission"),
        ("id", "spinon-haptic-selection"),
        ("id", "spinon-file-picker"),
    ] {
        let mut page = Page::new();
        let mut book = TapHistory::default();
        page.attr(page.button, key, value);
        page.frame(&mut book, 1, 0., false);
        page.frame(&mut book, 2, 0., false);
        assert!(!book.matches(1, 2, 102, P));
    }
    let mut page = Page::new();
    let mut book = TapHistory::default();
    page.frame(&mut book, 1, 0., false);
    update(
        &mut page.doc,
        [Op::SetTextData {
            node: page.title,
            data: "삭제".into(),
        }],
    );
    page.frame(&mut book, 2, 0., false);
    assert!(!book.matches(1, 2, 102, P));
}

#[test]
fn eviction_missing_revision_and_host_drop_release_retained_snapshots() {
    let page = Page::new();
    let mut book = TapHistory::default();
    page.frame(&mut book, 1, 0., false);
    let first = Arc::downgrade(&book.0[0].doc);
    for i in 2..=16 {
        page.frame(&mut book, i, 0., false);
    }
    assert!(book.matches(1, 16, 116, P));
    page.frame(&mut book, 17, 0., false);
    assert!(first.upgrade().is_none());
    assert!(!book.matches(1, 17, 117, P));
    assert!(book.matches(2, 17, 117, P));
    assert_eq!(book.0.len(), 16);
    let old = Arc::downgrade(&book.0[15].scene);
    page.frame(&mut book, 19, 0., false);
    assert!(!book.matches(17, 19, 119, P));
    assert!(old.upgrade().is_none());
    let last = Arc::downgrade(&book.0[0].scene);
    drop(book);
    assert!(last.upgrade().is_none());
}

#[test]
fn newly_submitted_frame_must_preserve_original_button_after_actor_refusal() {
    let page = Page::new();
    let mut book = TapHistory::default();
    page.frame(&mut book, 1, 0., false);
    page.frame(&mut book, 2, 0., false);
    for (x, cover, ok) in [(0., false, true), (0., true, false), (2., false, false)] {
        let mut next = TapHistory::default();
        page.frame(&mut next, 3, x, cover);
        let frame = next.0.pop_back().unwrap();
        let check = |revisions, seq| {
            book.still_matches(revisions, seq, P, frame.doc.clone(), frame.scene.clone())
        };
        assert_eq!(check([2, 2], 103), ok);
        assert_eq!(check([1, 2], 103), ok);
        assert!(!check([1, 1], 103));
        assert!(!check([1, 2], 102));
    }
}

#[test]
fn a_stationary_button_survives_changes_in_other_content_only() {
    for covered in [None, Some(35), Some(37), Some(38)] {
        let mut page = Page::new();
        let mut book = TapHistory::default();
        for revision in 34..=39 {
            page.attr(page.second, "aria-label", &revision.to_string());
            page.frame(&mut book, revision, 0., covered == Some(revision));
        }
        assert_eq!(book.matches(34, 39, 139, P), covered.is_none());
        let mut next = TapHistory::default();
        page.frame(&mut next, 40, 0., false);
        let frame = next.0.pop_back().unwrap();
        assert_eq!(
            book.still_matches([34, 39], 140, P, frame.doc, frame.scene),
            covered.is_none()
        );
    }
}

#[test]
fn the_node_budget_keeps_only_the_contiguous_tail() {
    let mut page = Page::new();
    let mut book = TapHistory::default();
    page.frame(&mut book, 1, 0., false);
    let first = Arc::downgrade(&book.0[0].doc);
    while page.doc.snapshot().node_count() < MAX_NODES {
        let node = page.doc.reserve_node_handle().unwrap();
        update(
            &mut page.doc,
            [
                Op::CreateElement {
                    node,
                    namespace: "http://www.w3.org/1999/xhtml".into(),
                    local_name: "div".into(),
                },
                Op::InsertBefore {
                    node,
                    parent: HostParent::Root,
                    before: None,
                },
            ],
        );
    }
    for rev in 2..=4 {
        page.frame(&mut book, rev, 0., false);
    }
    assert!(first.upgrade().is_some());
    page.frame(&mut book, 5, 0., false);
    assert!(first.upgrade().is_none());
    assert_eq!(book.0.len(), 4);
    assert_eq!(book.0.front().unwrap().revision, 2);
    let node = page.doc.reserve_node_handle().unwrap();
    update(
        &mut page.doc,
        [
            Op::CreateElement {
                node,
                namespace: "http://www.w3.org/1999/xhtml".into(),
                local_name: "div".into(),
            },
            Op::InsertBefore {
                node,
                parent: HostParent::Root,
                before: None,
            },
        ],
    );
    page.frame(&mut book, 6, 0., false);
    assert!(book.0.is_empty());
}

#[test]
fn more_boxes_than_nodes_obey_their_own_budget() {
    let mut book = TapHistory::default();
    let page = Page::new();
    page.frame(&mut book, 1, 0., false);
    let key = book.0.front().unwrap().scene.key();
    let first = Arc::downgrade(&book.0.front().unwrap().scene);
    let make = |count: usize| {
        let boxes = (1..=count)
            .map(|n| {
                RuntimeRenderBox::new(
                    NodeId::new(n.try_into().unwrap()).unwrap(),
                    CssRect::new(0., 0., 10., 10.).unwrap(),
                    RuntimePaint::None,
                    (n - 1).try_into().unwrap(),
                )
            })
            .collect();
        Arc::new(RuntimeRenderSnapshot::new(key, CssSize::new(300., 200.).unwrap(), boxes).unwrap())
    };
    for rev in 2..=5 {
        book.remember(
            rev,
            100 + rev,
            Arc::new(page.doc.snapshot()),
            make(MAX_NODES),
        );
    }
    assert!(first.upgrade().is_none());
    assert_eq!(book.0.len(), 4);
    assert_eq!(
        book.0.iter().map(|f| f.scene.boxes().len()).sum::<usize>(),
        HISTORY_BUDGET
    );
    book.remember(6, 106, Arc::new(page.doc.snapshot()), make(MAX_NODES + 1));
    assert!(book.0.is_empty());
}
