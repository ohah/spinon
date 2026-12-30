use super::{DocumentBatchOperation as Op, HostDocumentBridge};

fn key(b: &HostDocumentBridge) -> spinon_render::RuntimeRenderKey {
    let doc = b.snapshot();
    spinon_render::RuntimeRenderKey::new(
        doc.generation(),
        doc.document_revision(),
        doc.render_tree_revision(),
        spinon_core::StyleRevision::INITIAL,
        spinon_core::EnvironmentRevision::INITIAL,
    )
}
fn text(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}
fn attr(id: i32, name: &str, value: &str) -> Op {
    Op::SetAttribute {
        node: id,
        name: name.into(),
        value: text(value),
    }
}
fn fields() -> HostDocumentBridge {
    let mut b = HostDocumentBridge::new().unwrap();
    let mut ops = Vec::new();
    for id in [14, 41] {
        ops.push(Op::CreateElement {
            id,
            namespace: "http://www.w3.org/1999/xhtml".into(),
            name: "input".into(),
        });
        ops.push(attr(id, "value", "a💙bc"));
        ops.push(Op::Append {
            parent: 0,
            node: id,
        });
    }
    b.commit_renderer(&ops).unwrap();
    b
}
fn read(b: &HostDocumentBridge, id: i32) -> [i32; 3] {
    [0, 1, 2].map(|part| b.selection_component(id, part).unwrap().unwrap())
}
#[test]
fn moving_a_selection_preserves_scene_and_cannot_cross_a_stale_target() {
    let mut b = fields();
    let node = b.handle(14).unwrap().id();
    let first = key(&b);
    assert_eq!(read(&b, 14), [5, 5, 0]);
    assert_eq!(
        b.observe_selection(first, node, &text("a💙bc"), [3, 1], None),
        Some((14, true))
    );
    assert_eq!(
        b.observe_selection(first, node, &text("a💙bc"), [3, 1], None),
        Some((14, false))
    );
    assert_eq!(key(&b), first);
    assert_eq!(read(&b, 14), [1, 3, -1]);
    assert_eq!(read(&b, 41), [5, 5, 0]);
    assert!(
        b.observe_selection(first, node, &text("a💚bc"), [4, 4], None)
            .is_none()
    );
    assert!(
        b.observe_selection(first, node, &text("a💙bc"), [6, 0], None)
            .is_none()
    );
    assert!(
        b.commit_renderer(&[attr(14, "value", "x"), attr(57, "value", "y")])
            .is_err()
    );
    assert_eq!(read(&b, 14), [1, 3, -1]);
    b.commit_renderer(&[attr(14, "value", "a💙bc"), attr(14, "readonly", "")])
        .unwrap();
    assert_eq!(read(&b, 14), [1, 3, -1]);
    assert!(
        b.observe_selection(first, node, &text("a💙bc"), [0, 0], None)
            .is_none()
    );
    assert_eq!(
        b.observe_selection(key(&b), node, &text("a💙bc"), [2, 2], None),
        Some((14, true))
    );
    assert_eq!(read(&b, 14), [2, 2, 0]);
    b.commit_renderer(&[attr(14, "disabled", "")]).unwrap();
    assert!(
        b.observe_selection(key(&b), node, &text("a💙bc"), [0, 0], None)
            .is_none()
    );
    b.commit_renderer(&[attr(14, "type", "checkbox")]).unwrap();
    assert_eq!(b.selection_component(14, 0), Ok(None));
    assert!(b.selection_component(99, 0).is_err());
    assert!(b.selection_component(41, 3).is_err());
}

#[test]
fn notice_compares_editor_positions_with_the_committed_field_only() {
    let mut b = fields();
    let id = 14;
    let node = b.handle(id).unwrap().id();
    let scene = key(&b);
    let value = text("a💙bc");
    for (positions, changed) in [
        ([5, 5], false),
        ([1, 3], true),
        ([3, 1], true),
        ([3, 1], false),
        ([1, 1], true),
        ([1, 1], false),
    ] {
        assert_eq!(
            b.observe_selection(scene, node, &value, positions, None),
            Some((id, changed))
        );
        assert_eq!(key(&b), scene);
    }
    b.begin_editor_input(id, &text("x💙bc"), Some([1, 1]), false);
    assert!(!b.editor_moved(id));
    b.finish_text_selection();
    b.begin_editor_input(id, &text("xx💙bc"), Some([2, 2]), true);
    assert!(b.editor_moved(id));
    assert!(!b.editor_moved(41));
    b.finish_text_selection();
    assert!(!b.editor_moved(id));
    assert_eq!(read(&b, id), [1, 1, 0]);
    b.begin_editor_input(id, &value, None, false);
    assert!(!b.editor_moved(id));
    b.finish_text_selection();
}

#[test]
fn edit_callback_keeps_the_actual_caret_until_a_different_value_is_accepted() {
    let mut b = fields();
    b.begin_editor_input(14, &text("a7bc"), Some([2, 2]), false);
    assert_eq!(read(&b, 14), [2, 2, 0]);
    b.commit_renderer(&[attr(41, "value", "elsewhere")])
        .unwrap();
    assert_eq!(read(&b, 14), [2, 2, 0]);
    b.commit_renderer(&[attr(14, "value", "a7bc")]).unwrap();
    b.finish_text_selection();
    assert_eq!(read(&b, 14), [2, 2, 0]);
    b.begin_editor_input(14, &text("a27bc"), Some([2, 2]), false);
    b.commit_renderer(&[attr(14, "value", "한끝💙")]).unwrap();
    assert_eq!(read(&b, 14), [4, 4, 0]);
    b.finish_text_selection();
    b.begin_editor_input(14, &text("x"), Some([1, 1]), false);
    assert_eq!(read(&b, 14), [1, 1, 0]);
    b.finish_text_selection();
    assert_eq!(read(&b, 14), [4, 4, 0]);
    b.begin_editor_input(14, &text("한끝💙"), Some([1, 0]), false);
    b.finish_text_selection();
    assert_eq!(read(&b, 14), [0, 1, -1]);
    b.commit_renderer(&[attr(14, "value", ""), attr(14, "value", "한끝💙")])
        .unwrap();
    assert_eq!(read(&b, 14), [4, 4, 0]);
}

fn request(
    b: &mut HostDocumentBridge,
    id: i32,
    start: i32,
    end: i32,
) -> super::SpinonDocumentReceipt {
    let direction = text("backward");
    let op = super::SpinonDocumentOperation {
        kind: 9,
        node_id: id,
        parent_id: start,
        before_id: end,
        name: direction.as_ptr(),
        name_length: direction.len(),
        ..Default::default()
    };
    let mut receipt = super::SpinonDocumentReceipt::default();
    let mut error = [0; 256];
    // 요청과 방향 버퍼를 호출이 끝날 때까지 유지한다.
    let code = unsafe {
        super::commit_callback(
            std::ptr::from_mut(b).cast(),
            0,
            &op,
            1,
            &mut receipt,
            error.as_mut_ptr(),
            error.len(),
        )
    };
    assert_eq!(code, 0);
    receipt
}

fn submitted(b: &HostDocumentBridge, id: i32) -> Option<(u32, u32, bool)> {
    let field = b.document.node(b.handle(id)?).unwrap();
    let spinon_core::HostNodeKind::Element(element) = field.kind() else {
        return None;
    };
    let r = element.selection_request()?;
    Some((r.start, r.end, r.backward))
}

#[test]
fn editor_selection_commits_with_the_matching_value_and_survives_a_failed_batch() {
    let mut b = fields();
    let first = key(&b);
    let value = "a💙bc한끝";
    b.begin_editor_input(14, &text(value), Some([7, 7]), true);
    assert_eq!(b.input_value(14).unwrap(), (text(value).as_slice(), true));
    assert_eq!(
        b.input_value(41).unwrap(),
        (text("a💙bc").as_slice(), false)
    );
    assert_eq!(request(&mut b, 14, 0, 1).changed, 0);
    assert_eq!(request(&mut b, 14, 5, 99).changed, 0);
    assert_eq!(read(&b, 14), [5, 7, -1]);
    assert_eq!(key(&b), first);
    assert_eq!(submitted(&b, 14), None);
    b.commit_renderer(&[attr(41, "value", value)]).unwrap();
    assert!(
        b.commit_renderer(&[attr(14, "value", value), attr(88, "value", "z")])
            .is_err()
    );
    assert_eq!(submitted(&b, 14), None);
    assert_eq!(read(&b, 14), [5, 7, -1]);
    let old = b.document_revision();
    b.commit_renderer(&[attr(14, "value", value)]).unwrap();
    b.finish_text_selection();
    assert_eq!(b.document_revision(), old + 1);
    assert_eq!(submitted(&b, 14), Some((5, 7, true)));
    assert_eq!(submitted(&b, 41), None);
    assert_eq!(b.input_value(14).unwrap(), (text(value).as_slice(), false));
    assert_eq!(read(&b, 14), [5, 7, -1]);
}

#[test]
fn transformed_abandoned_and_repeated_editor_values_keep_independent_requests() {
    let mut b = fields();
    b.begin_editor_input(14, &text("X"), None, false);
    assert_eq!(b.input_value(14).unwrap().0, text("X"));
    request(&mut b, 14, 0, 1);
    b.finish_text_selection();
    assert_eq!(read(&b, 14), [5, 5, 0]);
    assert_eq!(b.input_value(14).unwrap().0, text("a💙bc"));
    b.commit_renderer(&[attr(14, "value", "X")]).unwrap();
    assert_eq!(submitted(&b, 14), None);
    b.begin_editor_input(14, &text("xy"), Some([2, 2]), false);
    request(&mut b, 14, 0, 2);
    b.commit_renderer(&[attr(14, "value", "xyz")]).unwrap();
    b.finish_text_selection();
    assert_eq!(read(&b, 14), [3, 3, 0]);
    assert_eq!(submitted(&b, 14), None);
    b.begin_editor_input(14, &text("xyz"), Some([1, 1]), false);
    assert_eq!(request(&mut b, 14, 1, 2).changed, 1);
    b.finish_text_selection();
    assert_eq!(submitted(&b, 14), Some((1, 2, true)));
    assert_eq!(read(&b, 14), [1, 2, -1]);
}

fn editor(focused: bool, document_order: bool) -> Option<crate::EditorSelectionContext> {
    Some(crate::EditorSelectionContext {
        focused,
        document_order,
    })
}

#[test]
fn reports_keep_only_directions_the_editor_cannot_distinguish() {
    let mut b = fields();
    let node = b.handle(14).unwrap().id();
    let value = text("a💙bc");
    let scene = key(&b);
    for direction in ["forward", "backward", "none"] {
        let expected = match direction {
            "forward" => 1,
            "backward" => -1,
            _ => 0,
        };
        b.selections.requested(14, 1, 3, direction);
        for ordered in [true, false] {
            let pair = if !ordered && expected < 0 {
                [3, 1]
            } else {
                [1, 3]
            };
            for focus in [false, true, true] {
                assert_eq!(
                    b.observe_selection(scene, node, &value, pair, editor(focus, ordered)),
                    Some((14, false))
                );
                assert_eq!(read(&b, 14), [1, 3, expected]);
            }
        }
    }
    b.selections.requested(14, 1, 3, "forward");
    for (pair, expected) in [
        ([3, 1], [1, 3, -1]),
        ([1, 3], [1, 3, 0]),
        ([2, 4], [2, 4, 0]),
    ] {
        assert_eq!(
            b.observe_selection(scene, node, &value, pair, editor(true, false)),
            Some((14, true))
        );
        assert_eq!(read(&b, 14), expected);
    }
    b.selections.requested(14, 1, 3, "backward");
    assert_eq!(
        b.observe_selection(scene, node, &value, [2, 4], editor(true, true)),
        Some((14, true))
    );
    assert_eq!(read(&b, 14), [2, 4, 0]);
    assert_eq!(key(&b), scene);
    b.selections.requested(14, 1, 3, "forward");
    assert_eq!(
        b.observe_selection(scene, node, &value, [1, 3], None),
        Some((14, true))
    );
    assert_eq!(read(&b, 14), [1, 3, 0]);
}

#[test]
fn collapsed_direction_tracks_focus_and_rejects_stale_or_invalid_observations() {
    let mut b = fields();
    let node = b.handle(14).unwrap().id();
    let other = b.handle(41).unwrap().id();
    let value = text("a💙bc");
    let scene = key(&b);
    for id in [14, 41] {
        b.selections.requested(id, 2, 2, "backward");
    }
    for (focused, changed) in [
        (false, false),
        (true, true),
        (true, false),
        (false, true),
        (true, true),
    ] {
        assert_eq!(
            b.observe_selection(scene, node, &value, [2, 2], editor(focused, true)),
            Some((14, changed))
        );
        assert_eq!(read(&b, 14), [2, 2, if focused { 1 } else { -1 }]);
        assert_eq!(read(&b, 41), [2, 2, -1]);
    }
    for (s, pos) in [("a💙bc", [3, 1]), ("a💙bc", [2, 6]), ("a💚bc", [2, 2])] {
        assert_eq!(
            b.observe_selection(scene, node, &text(s), pos, editor(false, true)),
            None
        );
        assert_eq!(read(&b, 14), [2, 2, 1]);
    }
    assert_eq!(
        b.observe_selection(scene, other, &value, [2, 2], editor(true, false)),
        Some((41, true))
    );
    assert_eq!(read(&b, 14), [2, 2, -1]);
    assert_eq!(
        b.observe_selection(scene, node, &value, [2, 2], editor(false, false)),
        Some((14, false))
    );
    assert_eq!(read(&b, 41), [2, 2, 1]);
    b.commit_renderer(&[attr(41, "readonly", "")]).unwrap();
    assert_eq!(
        b.observe_selection(scene, other, &value, [2, 2], editor(false, false)),
        None
    );
    assert_eq!(read(&b, 41), [2, 2, 1]);
    b.commit_renderer(&[attr(41, "disabled", "")]).unwrap();
    assert_eq!(read(&b, 41), [2, 2, -1]);
    assert_eq!(
        b.observe_selection(key(&b), other, &value, [2, 2], editor(true, false)),
        None
    );
}

#[test]
fn focus_survives_edits_but_ends_on_removal_and_collection() {
    let mut b = fields();
    let node = b.handle(14).unwrap().id();
    let focus = editor(true, false);
    assert_eq!(
        b.observe_selection(key(&b), node, &text("a💙bc"), [5, 5], focus),
        Some((14, false))
    );
    b.begin_editor_input(14, &text("xy"), Some([1, 1]), false);
    request(&mut b, 14, 7, 9);
    assert_eq!(read(&b, 14), [2, 2, 1]);
    b.commit_renderer(&[attr(14, "value", "xy")]).unwrap();
    b.finish_text_selection();
    assert_eq!(read(&b, 14), [2, 2, 1]);
    b.commit_renderer(&[attr(14, "value", "zz")]).unwrap();
    assert_eq!(read(&b, 14), [2, 2, 0]);
    request(&mut b, 14, 1, 1);
    assert_eq!(read(&b, 14), [1, 1, 1]);
    b.commit_renderer(&[Op::Remove {
        parent: 0,
        node: 14,
    }])
    .unwrap();
    assert_eq!(read(&b, 14), [1, 1, -1]);
    b.commit_renderer(&[Op::Append {
        parent: 0,
        node: 14,
    }])
    .unwrap();
    assert_eq!(
        b.observe_selection(key(&b), node, &text("zz"), [1, 1], focus),
        Some((14, true))
    );
    b.selections.forget(14);
    b.selections.requested(14, 1, 1, "backward");
    assert_eq!(read(&b, 14), [1, 1, -1]);
}

#[test]
fn active_input_query_follows_validated_focus_even_without_selection_motion() {
    use super::query::{SpinonDocumentQuery, SpinonDocumentQueryResult, query_callback};
    let mut b = fields();
    let scene = key(&b);
    let first = b.handle(14).unwrap().id();
    let second = b.handle(41).unwrap().id();
    let value = text("a💙bc");
    let active = |b: &mut HostDocumentBridge, node_id, index| {
        let q = SpinonDocumentQuery {
            kind: 18,
            node_id,
            index,
            ..Default::default()
        };
        let mut r = SpinonDocumentQueryResult::default();
        let status = unsafe {
            query_callback(
                std::ptr::from_mut(b).cast(),
                &q,
                &mut r,
                std::ptr::null_mut(),
                0,
            )
        };
        (status, r.exists, r.value)
    };
    assert_eq!(active(&mut b, 0, 0), (0, 0, 0));
    let focused = editor(true, false);
    let blurred = editor(false, false);
    for (node, context, target, expected) in [
        (first, focused, 14, 14),
        (first, focused, 14, 14),
        (second, focused, 41, 41),
        (first, blurred, 14, 41),
        (second, blurred, 41, 0),
        (first, focused, 14, 14),
    ] {
        assert_eq!(
            b.observe_selection(scene, node, &value, [5, 5], context),
            Some((target, false))
        );
        assert_eq!(
            active(&mut b, 0, 0),
            (0, i32::from(expected != 0), expected)
        );
        assert_eq!(key(&b), scene);
    }
    assert_eq!(active(&mut b, 14, 0).0, -2);
    assert_eq!(active(&mut b, 0, 1).0, -2);
    assert!(
        b.observe_selection(scene, second, &text("other"), [5, 5], focused)
            .is_none()
    );
    assert_eq!(active(&mut b, 0, 0), (0, 1, 14));
    assert!(
        b.commit_renderer(&[attr(14, "disabled", ""), attr(99, "value", "lost")])
            .is_err()
    );
    assert_eq!(active(&mut b, 0, 0), (0, 1, 14));
    b.commit_renderer(&[attr(14, "disabled", "")]).unwrap();
    assert_eq!(active(&mut b, 0, 0), (0, 0, 0));
    assert!(
        b.observe_selection(scene, second, &value, [5, 5], focused)
            .is_none()
    );
    assert_eq!(active(&mut b, 0, 0), (0, 0, 0));
}
