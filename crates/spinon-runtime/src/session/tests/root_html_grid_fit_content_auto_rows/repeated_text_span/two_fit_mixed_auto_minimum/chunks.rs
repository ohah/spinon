use super::*;
use std::collections::BTreeMap;

fn source_order_key(scene: &Value) -> String {
    let topology = scene["topology"].as_str().unwrap();
    let family = topology
        .strip_suffix("-forward")
        .or_else(|| topology.strip_suffix("-reverse"))
        .expect("topology records DOM order");
    format!(
        "{}|{}|{}|{}",
        scene["trackList"].as_str().unwrap(),
        scene["alignContent"].as_str().unwrap(),
        scene["minimumMask"].as_u64().unwrap(),
        family
    )
}

fn alignment_key(scene: &Value) -> String {
    format!(
        "{}|{}|{}",
        scene["trackList"].as_str().unwrap(),
        scene["topology"].as_str().unwrap(),
        scene["minimumMask"].as_u64().unwrap()
    )
}

pub(super) fn runtime_rows(
    session: &super::super::super::super::RuntimeSession,
    label: &str,
) -> Vec<f32> {
    let snapshot = session.layout_snapshot();
    let completed = snapshot
        .completed
        .as_ref()
        .expect("RuntimeSession publishes completed layout");
    let diagnostics = completed
        .grid_track_sizing_diagnostics
        .as_ref()
        .expect("fixture build exposes Grid track diagnostics");
    let row_pass = diagnostics.traces[0]
        .passes
        .iter()
        .filter(|pass| pass.axis == spinon_layout::LayoutGridTrackSizingAxis::Rows)
        .max_by_key(|pass| pass.sequence)
        .expect("runtime trace contains a row sizing pass");
    let stage = row_pass.stages.last().expect("row trace has final stage");
    let rows = stage
        .tracks
        .iter()
        .filter(|track| !track.is_gutter)
        .map(|track| track.base_size)
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), 7, "{label}: runtime used-row trace shape");
    assert!(
        rows.iter().all(|row| row.is_finite() && *row >= 0.0),
        "{label}: runtime trace rows are finite and non-negative: {rows:?}"
    );
    rows
}

fn assert_rows_equal(actual: &[f32], expected: &[f32], tolerance: f32, label: &str) {
    assert_eq!(actual.len(), expected.len(), "{label}: used-row count");
    for (index, (actual, expected)) in actual.iter().zip(expected).enumerate() {
        assert!(
            (actual - expected).abs() <= tolerance,
            "{label}: row {index} differs: runtime={actual:?}, Chrome={expected:?}, tolerance={tolerance:?}"
        );
    }
}

fn assert_frames_equal(
    actual: &BTreeMap<String, [f32; 4]>,
    expected: &BTreeMap<String, [f32; 4]>,
    label: &str,
) {
    assert_eq!(
        actual.keys().collect::<Vec<_>>(),
        expected.keys().collect::<Vec<_>>(),
        "{label}: semantic frame owners"
    );
    for (id, frame) in actual {
        super::super::super::assert_frame(*frame, expected[id], &format!("{label}: {id}"));
    }
}

fn assert_text_rects_equal(
    actual: &BTreeMap<String, Vec<[f32; 4]>>,
    expected: &BTreeMap<String, Vec<[f32; 4]>>,
    label: &str,
) {
    assert_eq!(
        actual.keys().collect::<Vec<_>>(),
        expected.keys().collect::<Vec<_>>(),
        "{label}: semantic text owners"
    );
    for (id, rects) in actual {
        let expected_rects = &expected[id];
        assert_eq!(
            rects.len(),
            expected_rects.len(),
            "{label}: {id} line count"
        );
        for (line_index, (rect, expected_rect)) in rects.iter().zip(expected_rects).enumerate() {
            for component in 0..4 {
                assert!(
                    (rect[component] - expected_rect[component]).abs() <= 0.01,
                    "{label}: {id} line {line_index} component {component} differs: {rect:?} != {expected_rect:?}"
                );
            }
        }
    }
}

fn assert_runtime_spans_cover_rows(
    rows: &[f32],
    result: &super::super::super::three_fit_auto_minimum::SceneResult,
    record: &Value,
    label: &str,
) {
    for placement in record["scene"]["items"].as_array().unwrap() {
        let id = placement[0].as_str().unwrap();
        let start = usize::try_from(placement[1].as_u64().unwrap()).unwrap() - 1;
        let span = usize::try_from(placement[2].as_u64().unwrap()).unwrap();
        let span_height = rows[start..start + span].iter().sum::<f32>();
        let frame_height = result.item_frames[id][3];
        assert!(
            (span_height - frame_height).abs() <= 1.0 / 64.0,
            "{label}: RuntimeSession trace rows covered by {id} sum to {span_height:?}, item frame is {frame_height:?}"
        );
    }
}

fn run_matrix_chunk(start: usize, end: usize) {
    let batches = batches();
    assert!(start < end && end <= batches.len());
    assert_eq!(batches.len(), 480, "all two-fit cap orders are present");

    let mut sample_count = 0;
    let mut maximum_trace_delta = 0.0_f32;
    for (batch_index, (track_list, scenes)) in
        batches.iter().enumerate().skip(start).take(end - start)
    {
        assert_eq!(scenes.len(), 192, "{track_list}: complete mixed-mask batch");
        let source = super::super::source::source_for_two_fit_mixed_minimum_track_list(track_list);
        let (session, initial) = super::super::super::super::run(&source);
        assert_eq!(
            initial.state,
            crate::session::RuntimeLayoutState::Ready,
            "{track_list}: mixed-mask Root HTML initializes: {:?}; diagnostics={:?}; cascade={:?}",
            initial.error,
            initial.diagnostics,
            session.ua_cascade_snapshot().error
        );

        let mut source_order_groups = BTreeMap::<String, Vec<(String, usize)>>::new();
        let mut alignment_groups = BTreeMap::<String, Vec<(String, usize)>>::new();
        let mut results = Vec::with_capacity(scenes.len());
        let mut row_vectors = Vec::with_capacity(scenes.len());
        let mut text_rects_by_scene = Vec::with_capacity(scenes.len());
        for record in scenes {
            let scene = &record["scene"];
            let label = format!("two-fit mixed Chrome scene {}: {scene}", record["index"]);
            validate_record(record);
            assert_eq!(
                encoded_minimum_mask(scene),
                scene["minimumMask"].as_u64().unwrap() as usize
            );
            super::super::source::configure_two_fit_mixed_minimum_scene(&session, record);
            let runtime_record = with_auto_items_for_existing_observer(record);
            let result = super::super::super::three_fit_auto_minimum::observe_current(
                &session,
                &runtime_record,
                &label,
            );
            let text_rects = super::assert_css_text_line_geometry(&session, record, &label);
            let expected_rows = super::super::super::three_fit_auto_minimum::row_values(record);
            let actual_rows = runtime_rows(&session, &label);
            for (actual, expected) in actual_rows.iter().zip(&expected_rows) {
                maximum_trace_delta = maximum_trace_delta.max((actual - expected).abs());
            }
            assert_rows_equal(
                &actual_rows,
                &expected_rows,
                super::RAW_TRACE_TOLERANCE,
                &label,
            );
            assert_runtime_spans_cover_rows(&actual_rows, &result, record, &label);

            let result_index = results.len();
            results.push(result);
            row_vectors.push(actual_rows);
            text_rects_by_scene.push(text_rects);
            source_order_groups
                .entry(source_order_key(scene))
                .or_default()
                .push((scene["topology"].as_str().unwrap().to_owned(), result_index));
            alignment_groups
                .entry(alignment_key(scene))
                .or_default()
                .push((
                    scene["alignContent"].as_str().unwrap().to_owned(),
                    result_index,
                ));
            sample_count += 1;
        }

        assert_eq!(results.len(), 192);
        assert_eq!(source_order_groups.len(), 96);
        for (key, mut pair) in source_order_groups {
            pair.sort_by(|left, right| left.0.cmp(&right.0));
            assert_eq!(pair.len(), 2, "{key}: forward/reverse source-order pair");
            assert_ne!(pair[0].0, pair[1].0, "{key}: DOM order differs");
            assert_rows_equal(&row_vectors[pair[0].1], &row_vectors[pair[1].1], 0.01, &key);
            assert_frames_equal(
                &results[pair[0].1].item_frames,
                &results[pair[1].1].item_frames,
                &key,
            );
            assert_frames_equal(
                &results[pair[0].1].payload_frames,
                &results[pair[1].1].payload_frames,
                &format!("{key}: payload"),
            );
            assert_text_rects_equal(
                &text_rects_by_scene[pair[0].1],
                &text_rects_by_scene[pair[1].1],
                &format!("{key}: text line geometry"),
            );
        }

        assert_eq!(alignment_groups.len(), 96);
        for (key, mut pair) in alignment_groups {
            pair.sort_by(|left, right| left.0.cmp(&right.0));
            assert_eq!(pair.len(), 2, "{key}: start/stretch pair");
            assert_eq!(pair[0].0, "start");
            assert_eq!(pair[1].0, "stretch");
            let scene = scenes
                .iter()
                .find(|record| alignment_key(&record["scene"]) == key)
                .expect("alignment pair source exists");
            let track_members = scene["scene"]["trackMembers"].as_array().unwrap();
            for row_index in 1..row_vectors[pair[0].1].len() {
                if track_members[row_index - 1] != "auto" {
                    assert!(
                        (row_vectors[pair[0].1][row_index] - row_vectors[pair[1].1][row_index])
                            .abs()
                            <= 0.01,
                        "{key}: non-auto row {} changes across align-content",
                        row_index + 1
                    );
                }
            }
            let chrome_start = super::super::super::three_fit_auto_minimum::row_values(
                scenes
                    .iter()
                    .find(|record| {
                        alignment_key(&record["scene"]) == key
                            && record["scene"]["alignContent"] == "start"
                    })
                    .unwrap(),
            );
            let chrome_stretch = super::super::super::three_fit_auto_minimum::row_values(
                scenes
                    .iter()
                    .find(|record| {
                        alignment_key(&record["scene"]) == key
                            && record["scene"]["alignContent"] == "stretch"
                    })
                    .unwrap(),
            );
            let auto_row = track_members
                .iter()
                .position(|track| track == "auto")
                .expect("profile has one auto track")
                + 1;
            let runtime_delta = row_vectors[pair[1].1][auto_row] - row_vectors[pair[0].1][auto_row];
            let chrome_delta = chrome_stretch[auto_row] - chrome_start[auto_row];
            assert!(
                runtime_delta >= -0.01,
                "{key}: stretch does not shrink the auto row"
            );
            assert!(
                (runtime_delta - chrome_delta).abs() <= 1.0 / 32.0,
                "{key}: auto-row stretch delta runtime={runtime_delta:?}, Chrome={chrome_delta:?}"
            );
        }

        if (batch_index + 1) % 10 == 0 || batch_index + 1 == end {
            eprintln!(
                "two-fit mixed RuntimeSession track lists: {} / {end}; scenes={sample_count}; max raw trace delta={maximum_trace_delta:?} CSS px",
                batch_index + 1
            );
        }
    }
    assert_eq!(sample_count, (end - start) * 192);
}

macro_rules! matrix_chunk {
    ($name:ident, $start:expr, $end:expr) => {
        #[test]
        fn $name() {
            run_matrix_chunk($start, $end);
        }
    };
}

matrix_chunk!(
    parsed_root_html_two_fit_mixed_minimum_chunk_01_matches_chrome,
    0,
    60
);
matrix_chunk!(
    parsed_root_html_two_fit_mixed_minimum_chunk_02_matches_chrome,
    60,
    120
);
matrix_chunk!(
    parsed_root_html_two_fit_mixed_minimum_chunk_03_matches_chrome,
    120,
    180
);
matrix_chunk!(
    parsed_root_html_two_fit_mixed_minimum_chunk_04_matches_chrome,
    180,
    240
);
matrix_chunk!(
    parsed_root_html_two_fit_mixed_minimum_chunk_05_matches_chrome,
    240,
    300
);
matrix_chunk!(
    parsed_root_html_two_fit_mixed_minimum_chunk_06_matches_chrome,
    300,
    360
);
matrix_chunk!(
    parsed_root_html_two_fit_mixed_minimum_chunk_07_matches_chrome,
    360,
    420
);
matrix_chunk!(
    parsed_root_html_two_fit_mixed_minimum_chunk_08_matches_chrome,
    420,
    480
);
