use super::matrix::records;
use super::*;

fn assert_single_phase_replay_attempt(
    phases: &[spinon_layout::LayoutGridTrackSizingPhaseReplayTrace],
    label: &str,
) {
    let expected = [
        (1, "minimum"),
        (1, "content-based-minimum"),
        (1, "max-content-minimum"),
        (1, "intrinsic-maximum"),
        (1, "max-content-maximum"),
        (2, "minimum"),
        (2, "content-based-minimum"),
        (2, "max-content-minimum"),
        (2, "intrinsic-maximum"),
        (2, "max-content-maximum"),
        (3, "minimum"),
        (3, "content-based-minimum"),
        (3, "max-content-minimum"),
        (3, "intrinsic-maximum"),
        (3, "max-content-maximum"),
    ];
    assert_eq!(
        phases.len(),
        expected.len(),
        "{label}: one complete growth-limit replay attempt"
    );
    for (phase, (expected_span, expected_name)) in phases.iter().zip(expected) {
        assert_eq!(phase.span, expected_span, "{label}: phase span order");
        assert_eq!(phase.phase, expected_name, "{label}: phase order");
        assert!(!phase.sync_growth_limits, "{label}: initial replay attempt");
        assert!(phase.phase_succeeded, "{label}: phase succeeded");
        assert!(phase.attempt_succeeded, "{label}: attempt succeeded");
        assert_eq!(phase.failure_reason, None, "{label}: no phase failure");
        assert_eq!(phase.failure_item, None, "{label}: no failed item");
    }
}

fn max_visible_overflow(record: &Value) -> f32 {
    record["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|item| item.get("payloadFrame"))
        .filter(|payload| !payload.is_null())
        .map(|payload| {
            let rect = payload.as_array().unwrap();
            rect[1].as_f64().unwrap() as f32 + rect[3].as_f64().unwrap() as f32 - 220.0
        })
        .fold(0.0_f32, f32::max)
}

#[test]
fn parsed_root_html_two_fit_mixed_minimum_payload_origin_and_relative_line_geometry_match_chrome() {
    for index in [0, 34_348, 50_568, 86_112] {
        let record = records()
            .iter()
            .find(|record| record["index"] == index)
            .unwrap_or_else(|| panic!("Chrome oracle contains representative scene {index}"));
        let scene = &record["scene"];
        let label = format!("two-fit CSS text line geometry scene {index}");
        let source = super::source::source_for_two_fit_mixed_minimum_track_list(
            scene["trackList"].as_str().unwrap(),
        );
        let (session, initial) = super::super::super::run(&source);
        assert_eq!(
            initial.state,
            crate::session::RuntimeLayoutState::Ready,
            "{label}: valid source initializes: {:?}",
            initial.error
        );
        super::source::configure_two_fit_mixed_minimum_scene(&session, record);
        let actual = super::matrix::assert_css_text_line_geometry(&session, record, &label);
        assert_eq!(
            actual.len(),
            super::matrix::topology_item_ids(scene["topology"].as_str().unwrap()).len(),
            "{label}: every visible text item has CSS line rectangles"
        );
    }
}

#[test]
fn parsed_root_html_two_fit_mixed_minimum_preserves_visible_zero_cap_text_overflow() {
    let record = records()
        .iter()
        .find(|record| {
            record["scene"]["trackList"]
                == "min-content min-content max-content auto fit-content(0px) fit-content(0%)"
                && record["scene"]["alignContent"] == "stretch"
                && record["scene"]["topology"] == "span2Six-forward"
                && record["scene"]["minimumMask"] == 0
        })
        .expect("Chrome oracle contains the pinned 30px visible-overflow control");
    let scene = &record["scene"];
    assert_eq!(record["index"], 86_112);
    assert_eq!(scene["topology"], "span2Six-forward");
    assert_eq!(scene["fitCaps"], serde_json::json!(["0px", "0%"]));
    assert_eq!(scene["alignContent"], "stretch");
    assert_eq!(max_visible_overflow(record), 30.0);

    let source = super::source::source_for_two_fit_mixed_minimum_track_list(
        scene["trackList"].as_str().unwrap(),
    );
    let (session, initial) = super::super::super::run(&source);
    assert_eq!(
        initial.state,
        crate::session::RuntimeLayoutState::Ready,
        "visible-overflow source initializes: {:?}; cascade={:?}",
        initial.error,
        session.ua_cascade_snapshot().error
    );
    super::source::configure_two_fit_mixed_minimum_scene(&session, record);
    let runtime_record = super::matrix::with_auto_items_for_existing_observer(record);
    let result = super::super::three_fit_auto_minimum::observe_current(
        &session,
        &runtime_record,
        "two-fit zero-cap visible-overflow scene",
    );
    let rows = super::matrix::runtime_rows(&session, "two-fit zero-cap visible-overflow scene");
    let expected_rows = super::super::three_fit_auto_minimum::row_values(record);
    assert_rows_match_for_representative(&rows, &expected_rows);

    let scene_overflow = record["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|item| item.get("payloadFrame"))
        .filter(|payload| !payload.is_null())
        .map(|payload| {
            let rect = payload.as_array().unwrap();
            rect[1].as_f64().unwrap() as f32 + rect[3].as_f64().unwrap() as f32 - 220.0
        })
        .fold(0.0_f32, f32::max);
    let runtime_overflow = result
        .payload_frames
        .values()
        .map(|frame| frame[1] + frame[3] - 220.0)
        .fold(0.0_f32, f32::max);
    assert!(
        (runtime_overflow - scene_overflow).abs() <= 0.01,
        "RuntimeSession keeps the 30px visible text overflow: runtime={runtime_overflow:?}, Chrome={scene_overflow:?}"
    );
    assert!(
        result
            .item_frames
            .values()
            .all(|frame| frame[1] + frame[3] <= 220.01),
        "Grid item frames stay inside the definite Grid"
    );
    assert!(
        rows.iter().sum::<f32>() <= 220.01,
        "used-row trace does not overrun the definite Grid"
    );
}

#[test]
fn parsed_root_html_two_fit_mixed_minimum_replays_one_unit_span_rounding_scene() {
    let record = records()
        .iter()
        .find(|record| record["index"] == 50_568)
        .expect("Chrome oracle contains the one-unit mixed span rounding scene");
    let scene = &record["scene"];
    let source = super::source::source_for_two_fit_mixed_minimum_track_list(
        scene["trackList"].as_str().unwrap(),
    );
    let (session, initial) = super::super::super::run(&source);
    assert_eq!(initial.state, crate::session::RuntimeLayoutState::Ready);
    let runtime_record = super::matrix::with_auto_items_for_existing_observer(record);
    let label = "two-fit mixed one-unit span-rounding scene 50568";
    let capture_revision =
        super::super::three_fit_auto_minimum::phase_replay_capture_revision(&initial);
    let (result, diagnostic, phase_json) =
        spinon_layout::with_c11_phase_replay_capture(capture_revision, || {
            super::source::configure_two_fit_mixed_minimum_scene(&session, record);
            let layout = session.wait_for_layout_snapshot(std::time::Duration::from_secs(5));
            assert_eq!(layout.state, crate::session::RuntimeLayoutState::Ready);
            super::super::three_fit_auto_minimum::assert_phase_replay_capture_revision(
                &layout,
                capture_revision,
                label,
            );
            let diagnostic = super::super::three_fit_auto_minimum::row_sizing_diagnostic_current(
                &session, label,
            );
            assert_single_phase_replay_attempt(&diagnostic.phase_replay, label);
            assert_eq!(
                diagnostic.path, "phase-replay",
                "{label}: the scene stays on the successful replay path"
            );
            assert!(
                diagnostic.fallback_units.is_none(),
                "{label}: successful replay does not allocate fallback rows"
            );
            assert!(
                diagnostic.residual_allocation.is_none(),
                "{label}: successful replay does not invoke the residual allocator"
            );
            assert!(
                diagnostic.residual_restoration.is_none(),
                "{label}: successful replay does not restore fallback residuals"
            );
            let phase_json = super::super::three_fit_auto_minimum::phase_replay_json(
                50_568,
                diagnostic.revision,
                &diagnostic.phase_replay,
            );
            assert_eq!(phase_json["schema"], "spinon.c11-4.phase-replay/v1");
            assert_eq!(phase_json["sceneIndex"], 50_568);
            assert_eq!(
                phase_json["layoutInputRevision"]["environment"],
                capture_revision.environment().get()
            );
            assert_eq!(
                phase_json["layoutInputRevision"]["style"],
                capture_revision.style().get()
            );
            assert_eq!(
                phase_json["layoutInputRevision"]["intrinsicSize"],
                capture_revision.intrinsic_size().get()
            );
            if let spinon_layout::LayoutSourceRevision::HostDocument {
                generation,
                document,
                render_tree,
            } = capture_revision.source()
            {
                assert_eq!(
                    phase_json["layoutInputRevision"]["source"],
                    serde_json::json!({
                        "kind": "host-document",
                        "generation": generation.get(),
                        "document": document.get(),
                        "renderTree": render_tree.get(),
                    })
                );
            } else {
                panic!("{label}: runtime phase replay has a HostDocument revision");
            }
            assert_eq!(phase_json["phases"].as_array().map(Vec::len), Some(15));
            let result = super::super::three_fit_auto_minimum::observe_current(
                &session,
                &runtime_record,
                label,
            );
            (result, diagnostic, phase_json)
        });
    assert_eq!(
        diagnostic.revision, capture_revision,
        "{label}: captured diagnostic revision"
    );
    assert_eq!(
        result.runtime_environment_revision,
        capture_revision.environment().get(),
        "{label}: captured RuntimeSession environment"
    );
    assert_eq!(
        result.runtime_layout_revision, capture_revision,
        "{label}: RuntimeSession rows, frames, and diagnostics share one full revision"
    );
    assert_eq!(
        diagnostic.normalized_units, result.runtime_row_units,
        "{label}: owner-matched final rows share one completed snapshot"
    );
    let expected_rows = super::super::three_fit_auto_minimum::row_values(record);
    let expected_units = expected_rows
        .iter()
        .map(|row| (f64::from(*row) * 64.0).round() as i64)
        .collect::<Vec<_>>();
    assert_eq!(
        result.runtime_row_units, expected_units,
        "{label}: each RuntimeSession LayoutUnit row matches Chrome"
    );
    let rows = result
        .runtime_row_units
        .iter()
        .map(|units| *units as f32 / 64.0)
        .collect::<Vec<_>>();
    for placement in scene["items"].as_array().unwrap() {
        let id = placement[0].as_str().unwrap();
        let start = usize::try_from(placement[1].as_u64().unwrap()).unwrap() - 1;
        let span = usize::try_from(placement[2].as_u64().unwrap()).unwrap();
        let span_height = rows[start..start + span].iter().sum::<f32>();
        let frame_height = result.item_frames[id][3];
        assert!(
            (span_height - frame_height).abs() <= 1.0 / 64.0,
            "scene 50568 {id}: row trace sum={span_height:?}, item frame={frame_height:?}"
        );
    }
    eprintln!("{phase_json}");
}

#[test]
fn parsed_root_html_two_fit_mixed_minimum_bounds_raw_trace_vs_cssom_serialization() {
    let record = records()
        .iter()
        .find(|record| record["index"] == 1_321)
        .expect("Chrome oracle contains the computed-track serialization boundary scene");
    let source = super::source::source_for_two_fit_mixed_minimum_track_list(
        record["scene"]["trackList"].as_str().unwrap(),
    );
    let (session, initial) = super::super::super::run(&source);
    assert_eq!(initial.state, crate::session::RuntimeLayoutState::Ready);
    super::source::configure_two_fit_mixed_minimum_scene(&session, record);
    let runtime_record = super::matrix::with_auto_items_for_existing_observer(record);
    let _result = super::super::three_fit_auto_minimum::observe_current(
        &session,
        &runtime_record,
        "two-fit mixed raw trace vs CSSOM serialization scene 1321",
    );
    let rows = super::matrix::runtime_rows(&session, "scene 1321");
    let expected_rows = super::super::three_fit_auto_minimum::row_values(record);
    let actual = rows[4];
    let expected = expected_rows[4];
    let delta = (actual - expected).abs();
    assert!(
        delta > 1.0 / 64.0 && delta <= super::matrix::RAW_TRACE_TOLERANCE,
        "scene 1321 documents one snapped LayoutUnit plus CSSOM decimal serialization: runtime={actual:?}, Chrome CSSOM={expected:?}, delta={delta:?}"
    );
}

#[test]
fn parsed_root_html_two_fit_mixed_minimum_bounds_multi_row_layout_unit_trace_drift() {
    let record = records()
        .iter()
        .find(|record| record["index"] == 34_348)
        .expect("Chrome oracle contains the three-track rounding scene");
    let source = super::source::source_for_two_fit_mixed_minimum_track_list(
        record["scene"]["trackList"].as_str().unwrap(),
    );
    let (session, initial) = super::super::super::run(&source);
    assert_eq!(initial.state, crate::session::RuntimeLayoutState::Ready);
    super::source::configure_two_fit_mixed_minimum_scene(&session, record);
    let runtime_record = super::matrix::with_auto_items_for_existing_observer(record);
    let result = super::super::three_fit_auto_minimum::observe_current(
        &session,
        &runtime_record,
        "two-fit mixed scene 34348 trace rounding",
    );
    let rows = super::matrix::runtime_rows(&session, "scene 34348");
    let expected_rows = super::super::three_fit_auto_minimum::row_values(record);
    let auto_row_delta = (rows[4] - expected_rows[4]).abs();
    assert!(
        auto_row_delta > 1.0 / 64.0 && auto_row_delta <= super::matrix::RAW_TRACE_TOLERANCE,
        "scene 34348 raw auto-row trace records intrinsic-row LayoutUnit residue: RuntimeSession={rows:?}; Chrome CSSOM={expected_rows:?}; delta={auto_row_delta:?}"
    );
    let runtime_span = rows[4..7].iter().sum::<f32>();
    let chrome_span = expected_rows[4..7].iter().sum::<f32>();
    assert!(
        (runtime_span - chrome_span).abs() <= 1.0 / 64.0,
        "scene 34348 span total remains LayoutUnit-equivalent: RuntimeSession={runtime_span:?}; Chrome={chrome_span:?}"
    );
    for placement in record["scene"]["items"].as_array().unwrap() {
        let id = placement[0].as_str().unwrap();
        let start = usize::try_from(placement[1].as_u64().unwrap()).unwrap() - 1;
        let span = usize::try_from(placement[2].as_u64().unwrap()).unwrap();
        let trace_span = rows[start..start + span].iter().sum::<f32>();
        assert!(
            (trace_span - result.item_frames[id][3]).abs() <= 1.0 / 64.0,
            "scene 34348 {id} span matches the RuntimeSession frame: trace={trace_span:?}; frame={:?}",
            result.item_frames[id][3]
        );
    }
}

#[test]
fn parsed_root_html_two_fit_all_auto_minimum_ignores_hidden_variant_items() {
    let record = records()
        .iter()
        .find(|record| record["index"] == 52_687)
        .expect("Chrome oracle contains the all-auto hidden-variant regression scene");
    let scene = &record["scene"];
    assert_eq!(scene["minimumMask"], 15);
    assert_eq!(scene["topology"], "span2Span3Six-forward");

    let source = super::source::source_for_two_fit_mixed_minimum_track_list(
        scene["trackList"].as_str().unwrap(),
    );
    let (session, initial) = super::super::super::run(&source);
    assert_eq!(
        initial.state,
        crate::session::RuntimeLayoutState::Ready,
        "all-auto source initializes: {:?}; cascade={:?}",
        initial.error,
        session.ua_cascade_snapshot().error
    );
    super::source::configure_two_fit_mixed_minimum_scene(&session, record);
    let runtime_record = super::matrix::with_auto_items_for_existing_observer(record);
    let _ = super::super::three_fit_auto_minimum::observe_current(
        &session,
        &runtime_record,
        "two-fit all-auto hidden-variant regression scene 52687",
    );
    let _ = super::matrix::assert_css_text_line_geometry(
        &session,
        record,
        "two-fit all-auto hidden-variant regression scene 52687",
    );
}

fn assert_rows_match_for_representative(actual: &[f32], expected: &[f32]) {
    assert_eq!(actual.len(), expected.len());
    for (index, (actual, expected)) in actual.iter().zip(expected).enumerate() {
        assert!(
            (actual - expected).abs() <= 1.0 / 64.0,
            "representative row {index}: runtime={actual:?}, Chrome={expected:?}"
        );
    }
}
