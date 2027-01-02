use super::renderer::page_clear_color;
use super::{
    PresentationScenes, RootHtmlPageScaleMapping, apply_root_html_page_scale,
    scene_matches_layout_key,
};
#[cfg(feature = "c04-runtime-gpu-fixture-test")]
use super::{
    RUNTIME_CSS_C12_2_ABSOLUTE_BLOCK_FIXTURE_SOURCE, RUNTIME_CSS_C12_4_STACKING_FIXTURE_SOURCE,
    RuntimeGpuHost, c12_3_fixed_runtime_script, c12_3_fixed_supported_nodes,
};
use spinon_core::{EnvironmentRevision, HostDocument, StyleRevision};
use spinon_render::{CssSize, RuntimeRenderKey, RuntimeRenderSnapshot};
use spinon_runtime::RuntimeUaCascadeKey;
use std::sync::{Arc, Barrier, mpsc};
use std::thread;
use std::time::Duration;

fn empty_scene() -> RuntimeRenderSnapshot {
    let document = HostDocument::new().unwrap();
    let snapshot = document.snapshot();
    RuntimeRenderSnapshot::new(
        RuntimeRenderKey::new(
            snapshot.generation(),
            snapshot.document_revision(),
            snapshot.render_tree_revision(),
            StyleRevision::INITIAL,
            EnvironmentRevision::INITIAL,
        ),
        CssSize::new(301.0, 100.0).unwrap(),
        Vec::new(),
    )
    .unwrap()
}

#[cfg(feature = "c04-runtime-gpu-fixture-test")]
fn c124_fixture_node_id(
    snapshot: &spinon_core::HostDocumentSnapshot,
    id: &str,
) -> spinon_core::NodeId {
    use spinon_core::{AttributeName, HostNodeKind};

    let id_attribute = AttributeName::new(None, "id").unwrap();
    let mut pending = snapshot.root_children().collect::<Vec<_>>();
    while let Some(handle) = pending.pop() {
        let Some(node) = snapshot.node(handle) else {
            continue;
        };
        if let HostNodeKind::Element(element) = node.kind()
            && element
                .attribute(&id_attribute)
                .is_some_and(|value| value.to_string_lossy() == id)
        {
            return node.id();
        }
        if let Some(children) = snapshot.children(handle) {
            pending.extend(children);
        }
    }
    panic!("C12.4 fixture element {id} not found");
}

#[cfg(feature = "c04-runtime-gpu-fixture-test")]
fn c124_reported_frame(report: &str, node_id: spinon_core::NodeId) -> [f32; 4] {
    let (_, _, x, y, width, height) = parse_node_frames(report)
        .into_iter()
        .find(|frame| frame.1 == node_id.get())
        .unwrap_or_else(|| panic!("C12.4 frame for node {node_id} missing: {report}"));
    [x, y, width, height]
}

#[test]
fn render_scene_must_match_the_complete_runtime_key() {
    let document = HostDocument::new().unwrap();
    let snapshot = document.snapshot();
    let scene = RuntimeRenderSnapshot::new(
        RuntimeRenderKey::new(
            snapshot.generation(),
            snapshot.document_revision(),
            snapshot.render_tree_revision(),
            StyleRevision::INITIAL,
            EnvironmentRevision::INITIAL,
        ),
        CssSize::new(301.0, 100.0).unwrap(),
        Vec::new(),
    )
    .unwrap();
    let key = RuntimeUaCascadeKey {
        generation: snapshot.generation().get(),
        document_revision: snapshot.document_revision().get(),
        render_tree_revision: snapshot.render_tree_revision().get(),
        style_revision: StyleRevision::INITIAL,
        environment_revision: EnvironmentRevision::INITIAL.get(),
    };
    assert!(scene_matches_layout_key(&scene, key));
    assert!(!scene_matches_layout_key(
        &scene,
        RuntimeUaCascadeKey {
            environment_revision: 1,
            ..key
        }
    ));
}

#[test]
fn hidden_root_size_is_published_and_restored_with_its_own_scene() {
    let presentation = PresentationScenes::new();
    let sequence = presentation.invalidate().unwrap();
    let frame = spinon_render::CssRect::new(0., 0., 260., 130.).unwrap();
    assert!(empty_scene().root_frame_css_px().is_none());
    assert!(presentation.publish(sequence, empty_scene().with_root_frame_css_px(frame)));
    let replacement = presentation.invalidate().unwrap();
    assert!(!presentation.publish_with_interleaved_action_for_test(
        replacement,
        empty_scene(),
        || {
            presentation.invalidate().unwrap();
        }
    ));
    let (_, current) = presentation.lock_current();
    let previous = current.as_ref().unwrap();
    assert_eq!(previous.sequence, sequence);
    assert!(previous.snapshot.boxes().is_empty());
    assert_eq!(previous.snapshot.root_frame_css_px(), Some(frame));
}

/// 301×100인 화면에 놓은, 크기가 `extent`인 문서
pub(super) fn page_scene(extent: [f32; 2], is_scrollable: [bool; 2]) -> RuntimeRenderSnapshot {
    let page = spinon_render::RuntimePage::new(extent, is_scrollable, [].into()).unwrap();
    empty_scene().with_page(page)
}

#[test]
fn a_page_keeps_its_scroll_position_across_updates() {
    let presentation = PresentationScenes::new();
    let publish = |scene| {
        let sequence = presentation.invalidate().unwrap();
        assert!(presentation.publish(sequence, scene));
    };
    let position = |delta| {
        let scroll = presentation.scroll_by(0, delta).unwrap();
        assert_eq!([scroll.target, scroll.start_x as u64], [0; 2]);
        [scroll.x, scroll.y, scroll.end_x, scroll.end_y]
    };
    assert!(presentation.scroll_by(0, [0, 9]).is_none());
    // 문서의 크기를 모르는 장면은 움직이지 않는다.
    publish(empty_scene());
    assert_eq!(position([5, 5]), [0; 4]);
    publish(page_scene([341., 900.], [true; 2]));
    assert_eq!(position([0, 0]), [0, 0, 40, 800]);
    assert_eq!(position([-7, 300]), [0, 300, 40, 800]);
    assert_eq!(position([i32::MAX, 90]), [40, 390, 40, 800]);
    // 그리는 장면에도 같은 자리가 적힌다.
    let current = || {
        let (_, current) = presentation.lock_current();
        current.as_ref().unwrap().snapshot.page_scroll_px()
    };
    assert_eq!(current(), [40, 390]);
    publish(page_scene([341., 700.], [true; 2]));
    assert_eq!(current(), [40, 390]);
    // 짧아진 문서는 새 끝에서 멈추고, 다시 길어져도 그 자리에 머문다.
    publish(page_scene([301., 250.], [true; 2]));
    assert_eq!(current(), [0, 150]);
    publish(page_scene([341., 900.], [true; 2]));
    assert_eq!(current(), [0, 150]);
    // 최신이 아니어서 버린 장면은 자리를 바꾸지 않는다.
    let stale = presentation.invalidate().unwrap();
    presentation.invalidate().unwrap();
    assert!(!presentation.publish(stale, page_scene([301., 100.], [true; 2])));
    assert_eq!(position([0, 1]), [0, 151, 40, 800]);
}

/// 문서에서 없어진 상자를 움직이려 하면 문서의 자리를 돌려주고 아무것도 옮기지 않는다.
#[test]
fn a_removed_scroll_box_falls_back_to_the_page() {
    let node = spinon_core::NodeId::new(7).unwrap();
    let scene = |height: f32| {
        let rect = |x, y, width, height| spinon_render::CssRect::new(x, y, width, height).unwrap();
        let item = spinon_render::RuntimeScrollBox::new(
            node,
            None,
            spinon_render::CssClip::unconstrained(),
            rect(0., 0., 90., 60.),
            [0., 0., 90., height],
            [true; 2],
        );
        let boxes = vec![spinon_render::RuntimeMover::Scroll(item.unwrap())];
        let boxes = spinon_render::RuntimeScrollBoxes::new(boxes, [].into(), [].into());
        let page = spinon_render::RuntimePage::new([301., 900.], [true; 2], [].into()).unwrap();
        empty_scene().with_page(page.with_scroll_boxes(boxes.unwrap()))
    };
    let presentation = PresentationScenes::new();
    let publish = |scene| {
        let sequence = presentation.invalidate().unwrap();
        assert!(presentation.publish(sequence, scene));
    };
    let position = |target, delta| {
        let scroll = presentation.scroll_by(target, delta).unwrap();
        (
            scroll.target,
            [scroll.x, scroll.y],
            [scroll.end_x, scroll.end_y],
        )
    };
    publish(scene(260.));
    assert_eq!(position(7, [5, 120]), (7, [0, 120], [0, 200]));
    assert_eq!(position(0, [0, 30]), (0, [0, 30], [0, 800]));
    // 다시 배치해도 상자의 자리를 지키고, 짧아지면 새 끝에서 멈춘다.
    publish(scene(400.));
    assert_eq!(position(7, [0, 0]), (7, [0, 120], [0, 340]));
    publish(scene(100.));
    assert_eq!(position(7, [0, 0]), (7, [0, 40], [0, 40]));
    publish(page_scene([301., 900.], [true; 2]));
    assert_eq!(position(7, [0, 50]), (0, [0, 30], [0, 800]));
    // 상자가 없는 점에서는 문서를 움직인다.
    let target = presentation.scroll_target_at([10., 10.], [0, 9]).unwrap();
    assert_eq!([target.target, target.y as u64], [0, 30]);
}

#[test]
fn users_cannot_scroll_axes_that_the_page_hides() {
    let presentation = PresentationScenes::new();
    let sequence = presentation.invalidate().unwrap();
    assert!(presentation.publish(sequence, page_scene([501., 900.], [false, true])));
    let scroll = presentation.scroll_by(0, [60, 70]).unwrap();
    assert_eq!([scroll.x, scroll.y], [0, 70]);
    assert_eq!([scroll.end_x, scroll.end_y], [0, 800]);
}

#[test]
fn new_presentation_sequence_keeps_last_scene_and_accepts_only_current_publish() {
    let presentation = PresentationScenes::new();
    let first = presentation.invalidate().unwrap();
    assert!(presentation.publish(first, empty_scene()));

    let (draw_sequence, current) = presentation.lock_current();
    assert_eq!(draw_sequence, first);
    assert!(current.is_some());
    drop(current);

    let second = presentation.invalidate().unwrap();
    assert!(!presentation.publish(first, empty_scene()));
    let (draw_sequence, current) = presentation.lock_current();
    assert_eq!(draw_sequence, second);
    assert_eq!(current.as_ref().unwrap().sequence, first);
    drop(current);

    let replacement = empty_scene();
    let replacement_key = replacement.key();
    assert!(presentation.publish(second, replacement));
    assert_eq!(presentation.sequence(), second);
    let (draw_sequence, current) = presentation.lock_current();
    assert_eq!(draw_sequence, second);
    assert_eq!(current.as_ref().unwrap().sequence, second);
    assert_eq!(current.as_ref().unwrap().snapshot.key(), replacement_key);
}

#[test]
fn invalidation_between_publish_checks_restores_the_last_good_scene() {
    let presentation = Arc::new(PresentationScenes::new());
    let first_sequence = presentation.invalidate().unwrap();
    assert!(presentation.publish(first_sequence, empty_scene()));

    let first_snapshot = {
        let (_, current) = presentation.lock_current();
        Arc::clone(&current.as_ref().unwrap().snapshot)
    };
    let second_sequence = presentation.invalidate().unwrap();
    let barrier = Arc::new(Barrier::new(2));
    let publisher = {
        let presentation = Arc::clone(&presentation);
        let barrier = Arc::clone(&barrier);
        thread::spawn(move || {
            presentation.publish_with_interleaved_action_for_test(
                second_sequence,
                empty_scene(),
                || {
                    barrier.wait();
                    barrier.wait();
                },
            )
        })
    };
    let invalidator = {
        let presentation = Arc::clone(&presentation);
        let barrier = Arc::clone(&barrier);
        thread::spawn(move || {
            barrier.wait();
            let sequence = presentation.invalidate().unwrap();
            barrier.wait();
            sequence
        })
    };

    assert!(!publisher.join().unwrap());
    assert_eq!(invalidator.join().unwrap(), second_sequence + 1);
    assert_eq!(presentation.sequence(), second_sequence + 1);

    let (draw_sequence, current) = presentation.lock_current();
    assert_eq!(draw_sequence, second_sequence + 1);
    let current = current.as_ref().unwrap();
    assert_eq!(current.sequence, first_sequence);
    assert!(Arc::ptr_eq(&current.snapshot, &first_snapshot));
}

#[test]
fn surface_present_commit_holds_the_invalidation_gate_and_rejects_stale_draws() {
    let presentation = PresentationScenes::new();
    let current_sequence = presentation.invalidate().unwrap();
    let mut present_calls = 0;
    assert!(presentation.present_if_current(current_sequence, || {
        assert!(presentation.present_commit_gate_is_held_for_test());
        present_calls += 1;
    }));
    assert_eq!(present_calls, 1);

    let next_sequence = presentation.invalidate().unwrap();
    let mut stale_present_calls = 0;
    assert!(!presentation.present_if_current(current_sequence, || {
        stale_present_calls += 1;
    }));
    assert_eq!(stale_present_calls, 0);
    assert!(presentation.present_if_current(next_sequence, || {
        assert!(presentation.present_commit_gate_is_held_for_test());
        present_calls += 1;
    }));
    assert_eq!(present_calls, 2);
}

#[test]
fn invalidation_waits_for_an_in_flight_surface_present_commit() {
    let presentation = Arc::new(PresentationScenes::new());
    let current_sequence = presentation.invalidate().unwrap();
    let (present_entered_tx, present_entered_rx) = mpsc::channel();
    let (release_present_tx, release_present_rx) = mpsc::channel();
    let (gate_contended_tx, gate_contended_rx) = mpsc::channel();
    let (invalidation_done_tx, invalidation_done_rx) = mpsc::channel();
    let present_thread = {
        let presentation = Arc::clone(&presentation);
        thread::spawn(move || {
            let accepted = presentation.present_if_current(current_sequence, || {
                present_entered_tx.send(()).unwrap();
                release_present_rx.recv().unwrap();
            });
            assert!(accepted);
        })
    };

    present_entered_rx
        .recv_timeout(Duration::from_secs(1))
        .expect("present callback should acquire the commit gate");
    let invalidation_thread = {
        let presentation = Arc::clone(&presentation);
        thread::spawn(move || {
            assert!(presentation.present_commit_gate_is_held_for_test());
            gate_contended_tx.send(()).unwrap();
            let sequence = presentation.invalidate().unwrap();
            invalidation_done_tx.send(sequence).unwrap();
        })
    };

    gate_contended_rx
        .recv_timeout(Duration::from_secs(1))
        .expect("invalidation thread should observe the present commit gate as held");
    assert!(matches!(
        invalidation_done_rx.recv_timeout(Duration::from_millis(25)),
        Err(mpsc::RecvTimeoutError::Timeout)
    ));
    assert_eq!(presentation.sequence(), current_sequence);

    release_present_tx.send(()).unwrap();
    present_thread.join().unwrap();
    assert_eq!(
        invalidation_done_rx
            .recv_timeout(Duration::from_secs(1))
            .expect("invalidation should complete after present releases the gate"),
        current_sequence + 1
    );
    invalidation_thread.join().unwrap();
}

#[test]
fn root_html_page_scale_mapping_applies_dpr_and_initial_scale_once() {
    for (device_scale_factor, page_scale, physical_scale) in
        [(3.0, 0.5, 1.5), (3.0, 2.0, 6.0), (2.625, 1.0, 2.625)]
    {
        let mapping = RootHtmlPageScaleMapping {
            environment_revision: EnvironmentRevision::INITIAL,
            device_scale_factor,
            page_scale,
        };
        let (scene, report) =
            apply_root_html_page_scale(empty_scene(), true, Some(mapping)).unwrap();
        let transform = scene.page_scale_transform().unwrap();
        assert_eq!(transform.device_scale_factor(), device_scale_factor);
        assert_eq!(transform.page_scale(), page_scale);
        assert_eq!(transform.physical_scale(), physical_scale);
        assert!(report.contains("page_scale_mapping=true"));
    }
}

/// 헤더의 번호는 포인터 모양의 차례와 같다.
#[test]
fn cursors_have_the_numbers_of_the_header() {
    let header = include_str!("../../include/spinon_ffi.h");
    let numbers = header.lines().filter_map(|line| {
        let (name, number) = line
            .trim()
            .strip_prefix("SPINON_CURSOR_")?
            .split_once(" = ")?;
        let number: u32 = number.trim_end_matches(',').parse().unwrap();
        Some((name.to_lowercase().replace('_', "-"), number))
    });
    let names = spinon_render::RuntimeCursor::names().iter();
    let expected = names
        .zip(0..)
        .map(|(name, number)| ((*name).to_owned(), number));
    assert_eq!(numbers.collect::<Vec<_>>(), expected.collect::<Vec<_>>());
}

/// 점은 기기의 픽셀로 받는다.
#[test]
fn cursors_are_found_with_device_pixels() {
    let node = spinon_core::NodeId::new(7).unwrap();
    let rect = spinon_render::CssRect::new(0., 0., 301., 40.).unwrap();
    let paint = spinon_render::RuntimePaint::Opaque(spinon_render::OpaqueCssSrgb::new(18, 52, 86));
    let item = spinon_render::RuntimeRenderBox::new(node, rect, paint, 0);
    let mut pointer = spinon_render::RuntimePointer::default();
    let help = spinon_render::RuntimeCursor::from_name("help").unwrap();
    pointer.cursors.insert(node, help);
    let page = spinon_render::RuntimePage::new([301., 100.], [true; 2], [].into()).unwrap();
    let (key, size) = (empty_scene().key(), CssSize::new(301., 100.).unwrap());
    let scene = RuntimeRenderSnapshot::new(key, size, vec![item]).unwrap();
    let scene = scene.with_page(page.with_pointer(pointer));
    let presentation = PresentationScenes::new();
    let cursor_at = |y| presentation.cursor_at([600., y]).name();
    assert_eq!(cursor_at(20.), "auto");
    let sequence = presentation.invalidate().unwrap();
    let scene = scene.with_page_scale_transform(2., 1.).unwrap();
    assert!(presentation.publish(sequence, scene));
    assert_eq!([79., 81.].map(cursor_at), ["help", "auto"]);
}

#[test]
fn page_is_cleared_with_the_color_of_the_drawn_scene() {
    let (dark, light) = ([18, 18, 18, 255], [255, 255, 255, 255]);
    let scene = empty_scene().with_page_background(light);
    assert_eq!(page_clear_color(Some(&scene), Some(dark)), light);
    assert_eq!(page_clear_color(Some(&empty_scene()), Some(dark)), dark);
    assert_eq!(page_clear_color(None, Some(dark)), dark);
    assert_eq!(page_clear_color(None, None), [0, 0, 0, 255]);
}

#[test]
fn root_html_page_scale_rejects_missing_or_stale_environment_mapping() {
    assert!(apply_root_html_page_scale(empty_scene(), true, None).is_err());

    let mapping = RootHtmlPageScaleMapping {
        environment_revision: EnvironmentRevision::INITIAL.checked_next().unwrap(),
        device_scale_factor: 3.0,
        page_scale: 2.0,
    };
    let error = apply_root_html_page_scale(empty_scene(), true, Some(mapping)).unwrap_err();
    assert_eq!(error.0, super::ERR_STALE);
    assert!(error.1.contains("revision 불일치"));
}

#[test]
fn root_html_page_scale_does_not_change_legacy_scenes_or_apply_twice() {
    let legacy = empty_scene();
    let ignored_mapping = RootHtmlPageScaleMapping {
        environment_revision: EnvironmentRevision::INITIAL,
        device_scale_factor: f32::MAX,
        page_scale: 10.0,
    };
    let (legacy, report) =
        apply_root_html_page_scale(legacy, false, Some(ignored_mapping)).unwrap();
    assert!(legacy.page_scale_transform().is_none());
    assert!(report.is_empty());

    let already_scaled = empty_scene().with_page_scale_transform(3.0, 2.0).unwrap();
    let mapping = RootHtmlPageScaleMapping {
        environment_revision: EnvironmentRevision::INITIAL,
        device_scale_factor: 3.0,
        page_scale: 2.0,
    };
    let error = apply_root_html_page_scale(already_scaled, true, Some(mapping)).unwrap_err();
    assert_eq!(error.0, super::ERR_LAYOUT);
    assert!(error.1.contains("중복 적용"));
}

#[test]
fn root_html_page_scale_rejects_overflowing_physical_scale() {
    let mapping = RootHtmlPageScaleMapping {
        environment_revision: EnvironmentRevision::INITIAL,
        device_scale_factor: f32::MAX,
        page_scale: 10.0,
    };
    let error = apply_root_html_page_scale(empty_scene(), true, Some(mapping)).unwrap_err();
    assert_eq!(error.0, super::ERR_LAYOUT);
    assert!(error.1.contains("mapping 생성 실패"));
}

#[test]
fn root_html_page_scale_rejects_physical_scale_underflow_to_zero() {
    let mapping = RootHtmlPageScaleMapping {
        environment_revision: EnvironmentRevision::INITIAL,
        device_scale_factor: f32::MIN_POSITIVE,
        page_scale: f32::MIN_POSITIVE,
    };
    let error = apply_root_html_page_scale(empty_scene(), true, Some(mapping)).unwrap_err();
    assert_eq!(error.0, super::ERR_LAYOUT);
    assert!(error.1.contains("mapping 생성 실패"));
}

#[cfg(feature = "c04-runtime-gpu-fixture-test")]
#[test]
#[ignore = "호스트 V8 바인딩이 초기화되지 않는 환경에서는 Android·iOS fixture 실행으로 검증합니다"]
fn c12_2_absolute_runtime_frames_match_the_pinned_chromium_geometry() {
    let inventory: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/css/c12/position-absolute-block-inventory.json"
    ))
    .unwrap();
    let reference: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/css/references/c12-2-position-absolute-block-v1.json"
    ))
    .unwrap();
    let expected_nodes = inventory["nodes"].as_array().unwrap();
    let reference_nodes = reference["observations"][0]["nodes"].as_array().unwrap();
    assert_eq!(expected_nodes.len(), 82);
    assert_eq!(reference_nodes.len(), expected_nodes.len());
    for (expected, observed) in expected_nodes.iter().zip(reference_nodes) {
        assert_eq!(expected["id"], observed["id"]);
    }

    let (host, _) = RuntimeGpuHost::new_c12_2_absolute_block_fixture().unwrap();
    host.set_environment(360.0, 800.0, 1.0, false, 10_000)
        .unwrap();
    let report = host
        .eval(RUNTIME_CSS_C12_2_ABSOLUTE_BLOCK_FIXTURE_SOURCE, 10_000)
        .unwrap();
    let actual_nodes = parse_node_frames(&report);
    assert_eq!(actual_nodes.len(), expected_nodes.len() + 1, "{report}");
    let style_element = actual_nodes[1];
    assert_eq!(
        (
            style_element.2,
            style_element.3,
            style_element.4,
            style_element.5
        ),
        (0.0, 0.0, 0.0, 0.0)
    );
    let actual_nodes = actual_nodes
        .iter()
        .enumerate()
        .filter_map(|(index, frame)| (index != 1).then_some(*frame))
        .collect::<Vec<_>>();
    assert_eq!(actual_nodes.len(), expected_nodes.len(), "{report}");

    let tolerance = reference["comparison"]["maximumAbsoluteRectErrorCssPx"]
        .as_f64()
        .unwrap() as f32;
    for (((expected, observed), actual), index) in expected_nodes
        .iter()
        .zip(reference_nodes)
        .zip(actual_nodes)
        .zip(0..)
    {
        let node_id = expected["id"].as_str().unwrap();
        assert_eq!(
            actual.0,
            if index > 0 { index + 1 } else { index },
            "node {index} ({node_id}) runtime source-order index"
        );
        let rect = &observed["rect"];
        for (field, value) in [
            ("x", actual.2),
            ("y", actual.3),
            ("width", actual.4),
            ("height", actual.5),
        ] {
            let target = rect[field].as_f64().unwrap() as f32;
            assert!(
                (value - target).abs() <= tolerance,
                "node {index} ({node_id}) {field}: runtime={value} Chromium={target}; {report}"
            );
        }
    }
}

#[cfg(feature = "c04-runtime-gpu-fixture-test")]
#[test]
fn c12_3_runtime_fixture_is_a_parent_closed_inventory_subset() {
    let nodes = c12_3_fixed_supported_nodes().unwrap();
    let ids = nodes
        .iter()
        .map(|node| node["id"].as_str().unwrap())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(nodes.len(), 28);
    assert_eq!(nodes[0]["id"], "c12-root");
    assert!(ids.contains("viewport-aspect-ratio"));
    for node in nodes.iter().skip(1) {
        assert!(ids.contains(node["parentId"].as_str().unwrap()));
        assert!(matches!(
            node["caseId"].as_str().unwrap(),
            "viewport-insets"
                | "unpositioned-ancestor"
                | "positioned-ancestors"
                | "fixed-nesting"
                | "hidden-subtree"
        ));
    }
    let source = c12_3_fixed_runtime_script().unwrap();
    assert!(source.contains("globalThis.__spinonC123FixtureNodes="));
    assert!(source.contains("spinonC123NodeRefs"));
    assert!(!source.contains("offset-path"));
    assert!(!source.contains("content-visibility"));
    assert!(!source.contains("will-change:"));
}

#[cfg(feature = "c04-runtime-gpu-fixture-test")]
#[test]
#[ignore = "C12.3 V8 runtime frame comparison runs on the Android device and iOS Simulator"]
fn c12_3_fixed_runtime_frames_match_chromium_across_dpr_and_resize() {
    let inventory: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/css/c12/position-fixed-inventory.json"
    ))
    .unwrap();
    let reference: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/css/references/c12-3-position-fixed-v1.json"
    ))
    .unwrap();
    let expected_nodes = c12_3_fixed_supported_nodes().unwrap();
    let (host, _) = RuntimeGpuHost::new_c12_3_fixed_fixture().unwrap();
    let script = c12_3_fixed_runtime_script().unwrap();

    let matrix = [
        (360.0, 800.0, 1.0, "matrix-360x800-dpr-1"),
        (360.0, 800.0, 2.0, "matrix-360x800-dpr-2"),
        (360.0, 800.0, 2.625, "matrix-360x800-dpr-2.625"),
        (360.0, 800.0, 3.0, "matrix-360x800-dpr-3"),
        (390.0, 844.0, 1.0, "matrix-390x844-dpr-1"),
        (390.0, 844.0, 2.0, "matrix-390x844-dpr-2"),
        (390.0, 844.0, 2.625, "matrix-390x844-dpr-2.625"),
        (390.0, 844.0, 3.0, "matrix-390x844-dpr-3"),
    ];
    let mut environment_revision = EnvironmentRevision::INITIAL.get();
    for (index, (width, height, scale, observation_id)) in matrix.into_iter().enumerate() {
        let environment = host
            .set_environment(width, height, scale, false, 10_000)
            .unwrap();
        if index != 0 {
            environment_revision += 1;
        }
        assert_eq!(
            reported_environment_revision(&environment),
            environment_revision,
            "{environment}"
        );
        let report = if index == 0 {
            host.eval(&script, 10_000).unwrap()
        } else {
            environment
        };
        assert_eq!(
            reported_environment_revision(&report),
            environment_revision,
            "{report}"
        );
        assert_c12_3_report_matches(&report, &expected_nodes, &reference, observation_id);
    }

    let resize_sequence = [
        (360.0, 800.0, 1.0, "resize-start"),
        (390.0, 844.0, 1.0, "resize-outbound"),
        (390.0, 844.0, 1.0, "resize-noop"),
        (360.0, 800.0, 1.0, "resize-return"),
    ];
    for (index, (width, height, scale, observation_id)) in resize_sequence.into_iter().enumerate() {
        let report = host
            .set_environment(width, height, scale, false, 10_000)
            .unwrap();
        if index != 2 {
            environment_revision += 1;
        }
        assert_eq!(
            reported_environment_revision(&report),
            environment_revision,
            "{report}"
        );
        assert_c12_3_report_matches(&report, &expected_nodes, &reference, observation_id);
    }

    assert_eq!(
        inventory["comparison"]["maximumAbsoluteRectErrorCssPx"],
        reference["comparison"]["maximumAbsoluteRectErrorCssPx"]
    );
}

#[cfg(feature = "c04-runtime-gpu-fixture-test")]
fn reported_environment_revision(report: &str) -> u64 {
    report
        .split_once("environment_revision=")
        .and_then(|(_, suffix)| suffix.split_whitespace().next())
        .unwrap()
        .parse()
        .unwrap()
}

#[cfg(feature = "c04-runtime-gpu-fixture-test")]
fn assert_c12_3_report_matches(
    report: &str,
    expected_nodes: &[serde_json::Value],
    reference: &serde_json::Value,
    observation_id: &str,
) {
    let observation = reference["observations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|observation| observation["id"].as_str() == Some(observation_id))
        .unwrap();
    let expected_ids = expected_nodes
        .iter()
        .map(|node| node["id"].as_str().unwrap())
        .collect::<std::collections::BTreeSet<_>>();
    let reference_nodes = observation["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|node| expected_ids.contains(node["id"].as_str().unwrap()))
        .map(|node| (node["id"].as_str().unwrap(), node))
        .collect::<std::collections::BTreeMap<_, _>>();
    let actual_nodes = parse_node_frames(report);
    assert_eq!(actual_nodes.len(), expected_nodes.len(), "{report}");
    assert_eq!(
        reference_nodes.len(),
        expected_nodes.len(),
        "{observation_id}"
    );
    let actual_by_node_id = actual_nodes
        .iter()
        .map(|frame| (frame.1, frame))
        .collect::<std::collections::BTreeMap<_, _>>();
    assert_eq!(actual_by_node_id.len(), expected_nodes.len(), "{report}");
    let mut frame_indexes = actual_nodes.iter().map(|frame| frame.0).collect::<Vec<_>>();
    frame_indexes.sort_unstable();
    assert_eq!(frame_indexes, (0..expected_nodes.len()).collect::<Vec<_>>());

    let tolerance = reference["comparison"]["maximumAbsoluteRectErrorCssPx"]
        .as_f64()
        .unwrap() as f32;
    for (index, expected) in expected_nodes.iter().enumerate() {
        let node_id = expected["id"].as_str().unwrap();
        let observed = reference_nodes.get(node_id).unwrap();
        let runtime_node_id = index as u64 + 1;
        let (_, _, x, y, width, height) = actual_by_node_id
            .get(&runtime_node_id)
            .unwrap_or_else(|| panic!("runtime NodeId {runtime_node_id} 누락: {report}"));
        assert_eq!(expected["id"], observed["id"]);
        assert_eq!(expected["parentId"], observed["parentId"]);
        assert_eq!(expected["expectedOwner"], observed["owner"]);
        assert_eq!(
            expected["expectedPosition"],
            observed["properties"]["position"]
        );
        let has_layout_box = expected["hasLayoutBox"].as_bool().unwrap_or(true);
        if !has_layout_box {
            assert_eq!((*x, *y, *width, *height), (0.0, 0.0, 0.0, 0.0));
        }
        let rect = &observed["rect"];
        for (field, value) in [("x", *x), ("y", *y), ("width", *width), ("height", *height)] {
            let target = rect[field].as_f64().unwrap() as f32;
            assert!(
                (value - target).abs() <= tolerance,
                "node {node_id} {field}: runtime={value} Chromium={target} observation={observation_id}; {report}"
            );
        }
    }
}

#[cfg(feature = "c04-runtime-gpu-fixture-test")]
fn parse_node_frames(report: &str) -> Vec<(usize, u64, f32, f32, f32, f32)> {
    let Some(frames) = report
        .split_once(" node_frames_css_px=[")
        .and_then(|(_, value)| value.split_once(']'))
        .map(|(frames, _)| frames)
    else {
        panic!("runtime frame 보고가 없습니다: {report}");
    };
    frames
        .split(';')
        .map(|frame| {
            let (index, values) = frame.split_once(':').unwrap();
            let fields = values
                .split(',')
                .map(|field| field.split_once('=').unwrap())
                .collect::<Vec<_>>();
            assert_eq!(fields.len(), 5);
            assert_eq!(fields[0].0, "node");
            (
                index.parse().unwrap(),
                fields[0].1.parse().unwrap(),
                fields[1].1.parse().unwrap(),
                fields[2].1.parse().unwrap(),
                fields[3].1.parse().unwrap(),
                fields[4].1.parse().unwrap(),
            )
        })
        .collect()
}

#[test]
fn invalidation_winning_a_publish_race_rejects_the_stale_scene() {
    let presentation = Arc::new(PresentationScenes::new());
    let stale_sequence = presentation.invalidate().unwrap();
    let barrier = Arc::new(Barrier::new(2));
    let publisher = {
        let presentation = Arc::clone(&presentation);
        let barrier = Arc::clone(&barrier);
        thread::spawn(move || {
            barrier.wait();
            presentation.publish(stale_sequence, empty_scene())
        })
    };

    presentation.invalidate().unwrap();
    barrier.wait();
    assert!(!publisher.join().unwrap());
    let (_, current) = presentation.lock_current();
    assert!(current.is_none());
}

#[cfg(feature = "c04-runtime-gpu-fixture-test")]
#[test]
#[ignore = "Rust test host cannot initialize the V8 isolate; execute the equivalent same-session flow on Android/iOS runtime matrices"]
fn c124_hidden_leaf_hit_test_and_same_host_last_good_recovery() {
    let (host, _) = RuntimeGpuHost::new_c12_4_stacking_fixture().unwrap();
    const TIMEOUT_MS: u64 = 10_000;
    host.set_environment(320.0, 240.0, 1.0, false, TIMEOUT_MS)
        .unwrap();
    let initial_report = host
        .eval(RUNTIME_CSS_C12_4_STACKING_FIXTURE_SOURCE, TIMEOUT_MS)
        .unwrap();
    let initial_document = host
        .session
        .snapshot_document_for_runtime_fixture()
        .unwrap();
    let hidden_node = c124_fixture_node_id(&initial_document, "c124-auto-child-two");
    let visible_node = c124_fixture_node_id(&initial_document, "c124-auto-sibling-one");
    let initial_frame = c124_reported_frame(&initial_report, hidden_node);
    {
        let (_, current) = host.presentation.lock_current();
        let scene = &current.as_ref().expect("initial scene").snapshot;
        assert_eq!(
            scene
                .hit_test_css_point(60.0, 60.0)
                .expect("initial overlap target")
                .node_id(),
            hidden_node
        );
    }

    let hidden_report = host
        .eval(
            "globalThis.spinonC124NodeRefs['c124-auto-child-two'].setAttribute('style', globalThis.spinonC124NodeRefs['c124-auto-child-two'].getAttribute('style') + ';visibility:hidden'); 'hidden';",
            TIMEOUT_MS,
        )
        .unwrap();
    assert_eq!(
        c124_reported_frame(&hidden_report, hidden_node),
        initial_frame
    );
    let (hidden_sequence, hidden_scene) = {
        let (sequence, current) = host.presentation.lock_current();
        let published = current.as_ref().expect("hidden scene published");
        assert_eq!(published.sequence, sequence);
        assert!(
            published
                .snapshot
                .boxes()
                .iter()
                .all(|render_box| render_box.node_id() != hidden_node)
        );
        assert_eq!(
            published
                .snapshot
                .hit_test_css_point(60.0, 60.0)
                .expect("visible sibling remains the overlap target")
                .node_id(),
            visible_node
        );
        (sequence, Arc::clone(&published.snapshot))
    };

    let rejected = host.eval(
        "(() => { const hidden = globalThis.spinonC124NodeRefs['c124-auto-child-two']; const badChild = document.createElement('div'); badChild.setAttribute('id', 'c124-invalid-hidden-child'); badChild.setAttribute('style', 'visibility:collapse'); hidden.appendChild(badChild); return 'invalid'; })()",
        TIMEOUT_MS,
    );
    let (_, current) = host.presentation.lock_current();
    assert!(
        rejected.is_err(),
        "숨긴 부모 아래에서 collapse 변경을 거부해야 합니다"
    );
    let retained = current
        .as_ref()
        .expect("last-good hidden scene remains published after rejection");
    assert_eq!(retained.sequence, hidden_sequence);
    assert!(Arc::ptr_eq(&retained.snapshot, &hidden_scene));
    drop(current);

    host.eval(
        "(() => { const hidden = globalThis.spinonC124NodeRefs['c124-auto-child-two']; hidden.removeChild(hidden.firstChild); return 'recovered'; })()",
        TIMEOUT_MS,
    )
    .unwrap();
    let (recovered_sequence, recovered_scene) = {
        let (sequence, current) = host.presentation.lock_current();
        let published = current.as_ref().expect("valid revision is recovered");
        assert!(sequence > hidden_sequence);
        assert_eq!(published.sequence, sequence);
        assert!(!Arc::ptr_eq(&published.snapshot, &hidden_scene));
        (sequence, Arc::clone(&published.snapshot))
    };
    assert!(recovered_sequence > hidden_sequence);
    assert_eq!(
        recovered_scene
            .hit_test_css_point(60.0, 60.0)
            .expect("hidden leaf remains excluded after recovery")
            .node_id(),
        visible_node
    );

    let visible_report = host
        .eval(
            "globalThis.spinonC124NodeRefs['c124-auto-child-two'].setAttribute('style', 'position:absolute;left:0;top:0;width:100px;height:70px;--c124-level:2;z-index:var(--c124-level);background-color:#38bdf8;visibility:visible'); 'visible';",
            TIMEOUT_MS,
        )
        .unwrap();
    let visible_frame = c124_reported_frame(&visible_report, hidden_node);
    assert_eq!(visible_frame, initial_frame);
    let (_, current) = host.presentation.lock_current();
    let visible_scene = &current.as_ref().expect("visible scene published").snapshot;
    let visible_box = visible_scene
        .boxes()
        .iter()
        .find(|render_box| render_box.node_id() == hidden_node)
        .expect("visible leaf is restored to the render snapshot");
    let frame = visible_box.frame_css_px();
    assert_eq!(
        [frame.x(), frame.y(), frame.width(), frame.height()],
        visible_frame
    );
    assert_eq!(
        visible_scene
            .hit_test_css_point(60.0, 60.0)
            .expect("visible leaf wins the same-geometry overlap")
            .node_id(),
        hidden_node
    );
}

#[cfg(target_os = "macos")]
#[test]
fn runtime_scene_readback_matches_the_fixed_chromium_color_samples() {
    use spinon_core::{HostDocument, NodeId, StyleRevision};
    use spinon_render::{
        CssRect, CssSize, OpaqueCssSrgb, RuntimePaint, RuntimeRenderBox, RuntimeRenderKey,
        RuntimeRenderSnapshot,
    };
    let document = HostDocument::new().unwrap();
    let document_snapshot = document.snapshot();
    let scene = RuntimeRenderSnapshot::new(
        RuntimeRenderKey::new(
            document_snapshot.generation(),
            document_snapshot.document_revision(),
            document_snapshot.render_tree_revision(),
            StyleRevision::INITIAL,
            spinon_core::EnvironmentRevision::INITIAL,
        ),
        CssSize::new(301.0, 100.0).unwrap(),
        vec![
            RuntimeRenderBox::new(
                NodeId::new(1).unwrap(),
                CssRect::new(0.0, 0.0, 301.0, 100.0).unwrap(),
                RuntimePaint::Opaque(OpaqueCssSrgb::new(18, 52, 86)),
                0,
            ),
            RuntimeRenderBox::new(
                NodeId::new(2).unwrap(),
                CssRect::new(0.0, 0.0, 51.0, 31.0).unwrap(),
                RuntimePaint::Opaque(OpaqueCssSrgb::new(51, 102, 255)),
                1,
            ),
        ],
    )
    .unwrap();
    let samples = spinon_render_wgpu::readback_runtime_scene_samples(
        &scene,
        301,
        100,
        &[(25, 15), (150, 50), (82, 15)],
    )
    .expect("실제 WGPU offscreen readback");
    assert_eq!(
        samples,
        [[51, 102, 255, 255], [18, 52, 86, 255], [18, 52, 86, 255],]
    );

    let empty_scene = RuntimeRenderSnapshot::new(
        RuntimeRenderKey::new(
            document_snapshot.generation(),
            document_snapshot.document_revision(),
            document_snapshot.render_tree_revision(),
            StyleRevision::INITIAL,
            spinon_core::EnvironmentRevision::INITIAL,
        ),
        CssSize::new(301.0, 100.0).unwrap(),
        Vec::new(),
    )
    .unwrap();
    let clear_sample =
        spinon_render_wgpu::readback_runtime_scene_samples(&empty_scene, 2, 2, &[(0, 0)])
            .expect("빈 runtime root의 WGPU clear readback");
    assert_eq!(clear_sample, [[0, 0, 0, 255]]);
}

mod turned_scroll;

#[test]
fn tap_requires_one_current_presented_frame_and_rejects_unpainted_scroll() {
    let scenes = PresentationScenes::new();
    let tap = || scenes.take_tap([1., 2.]);
    assert!(tap().is_err());
    let publish = || {
        let sequence = scenes.invalidate().unwrap();
        assert!(scenes.publish(sequence, page_scene([341., 900.], [true; 2])));
        assert!(tap().is_err());
        scenes.lock_current().1.as_mut().unwrap().presented = true;
        sequence
    };
    let first = publish();
    assert_eq!(tap().unwrap().0, first + 1);
    assert!(tap().is_err());
    publish();
    scenes.invalidate().unwrap();
    assert!(tap().is_err());
    publish();
    scenes.scroll_by(0, [0, 12]).unwrap();
    assert!(tap().is_err());
    publish();
    scenes.scroll_by(0, [0, 0]).unwrap();
    assert!(tap().is_ok());
}

#[test]
fn edits_and_taps_share_a_single_presented_frame() {
    let scenes = PresentationScenes::new();
    let node = spinon_core::NodeId::new(7).unwrap();
    let other = spinon_core::NodeId::new(8).unwrap();
    let key = empty_scene().key();
    let publish = || {
        let size = CssSize::new(301., 100.).unwrap();
        let rect = spinon_render::CssRect::new(0., 0., 90., 40.).unwrap();
        let item =
            spinon_render::RuntimeRenderBox::new(node, rect, spinon_render::RuntimePaint::None, 0);
        let page = spinon_render::RuntimePage::new([301., 900.], [true; 2], [].into()).unwrap();
        let scene = RuntimeRenderSnapshot::new(key, size, vec![item])
            .unwrap()
            .with_page(page);
        let seq = scenes.invalidate().unwrap();
        assert!(scenes.publish(seq, scene));
        assert!(scenes.take_edit(node).is_none());
        scenes.lock_current().1.as_mut().unwrap().presented = true;
        seq
    };
    assert!(scenes.take_edit(node).is_none());
    let seq = publish();
    assert!(scenes.take_edit(other).is_none());
    assert_eq!(scenes.take_edit(node), Some((seq + 1, key)));
    assert!(scenes.take_edit(node).is_none());
    assert!(scenes.take_tap([1., 1.]).is_err());
    let seq = publish();
    assert!(scenes.take_control(node, Some(seq + 1)).is_none());
    assert!(scenes.take_control(other, Some(seq)).is_none());
    assert_eq!(scenes.take_control(node, Some(seq)), Some((seq + 1, key)));
    assert!(scenes.take_control(node, Some(seq)).is_none());
    assert!(scenes.take_edit(node).is_none());
    assert!(scenes.take_tap([1., 1.]).is_err());
    publish();
    scenes.take_tap([1., 1.]).unwrap();
    assert!(scenes.take_edit(node).is_none());
    publish();
    scenes.scroll_by(0, [0, 10]).unwrap();
    assert!(scenes.take_edit(node).is_none());
}

#[test]
fn dom_layout_reads_the_last_submitted_scene_while_the_next_one_is_drawn() {
    let scenes = Arc::new(PresentationScenes::new());
    let weak = Arc::downgrade(&scenes);
    let read = || weak.upgrade()?.current_for_dom();
    let submit = || {
        let (_, mut guard) = scenes.lock_current();
        let current = guard.as_mut().unwrap();
        current.presented = true;
        scenes.set_shown(Some(&current.snapshot));
    };
    assert!(read().is_none());
    let seq = scenes.invalidate().unwrap();
    assert!(scenes.publish(seq, page_scene([341., 900.], [true; 2])));
    // 한 번도 제출하지 않은 장면은 읽지 않는다.
    assert!(read().is_none());
    submit();
    let original = read().unwrap();
    {
        // 그리는 동안에는 장면이 잠겨 있다.
        let _drawing = scenes.lock_current();
        assert!(Arc::ptr_eq(&read().unwrap(), &original));
    }
    scenes.scroll_by(0, [0, 30]).unwrap();
    // 페이지 스크롤은 문서 키를 유지한다. 옮긴 자리는 다시 그린 뒤에 읽는다.
    assert_eq!(read().unwrap().page_scroll_px(), [0, 0]);
    submit();
    assert_eq!(read().unwrap().page_scroll_px(), [0, 30]);
    assert_eq!(original.page_scroll_px(), [0, 0]);
    let seq = scenes.invalidate().unwrap();
    assert!(read().is_some());
    assert!(scenes.publish(seq, page_scene([341., 400.], [true; 2])));
    assert_eq!(read().unwrap().page_scroll_px(), [0, 30]);
    scenes.set_shown(None);
    assert!(read().is_none());
    drop(scenes);
    assert!(weak.upgrade().is_none());
}
