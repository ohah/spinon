use super::super::super::assert_frame;
use super::super::frame;
use super::super::three_fit_auto_minimum::{
    SceneResult, assert_phase_replay_capture_revision, assert_phase_replay_complete,
    assert_residual_allocation_matches_diagnostic, configure_six_fit_mixed_minimum_scene,
    eligible_for_auto_minimum, observe_current, phase_replay_capture_revision, phase_replay_json,
    residual_allocation_json, row_sizing_diagnostic_current, row_values,
    source_for_six_fit_mixed_minimum_track_list,
};
use super::{
    alignment_key, encoded_minimum_mask, grid_end_overflow, source_order_key, topology_item_ids,
};
use flate2::read::GzDecoder;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader};
use std::sync::OnceLock;

const OBSERVATIONS: &[u8] = include_bytes!(
    "../../../../../../../../spec/internal/evidence/c11-4-root-html-repeated-text-row-span-four-fit-mixed-auto-minimum-precomparison-2026-11-12/chrome157-four-fit-mixed-observation.ndjson.gz"
);
const SCENE_COUNT: usize = 138_240;
const TRACK_LIST_COUNT: usize = 720;
const SCENES_PER_TRACK_LIST: usize = 192;
const FULL_ORACLE_SHA256: &str = "312497ced752c543ba367b57995c49bf00fe51bb5bcdd22f5302af0d7fc22570";
const CHROME_BINARY_SHA256: &str =
    "23010a3aeff294b54c6e8dc9a88e61388ec4655e2c10216c8a4ae2c050bfcb1b";
const TRACK_LISTS_PER_CHUNK: usize = 60;
const SCENES_PER_CHUNK: usize = TRACK_LISTS_PER_CHUNK * SCENES_PER_TRACK_LIST;
const CHUNK_COUNT: usize = TRACK_LIST_COUNT / TRACK_LISTS_PER_CHUNK;

struct TrackListBatch {
    track_list: String,
    scenes: Vec<Value>,
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn metadata_is_reference(metadata: &Value) {
    assert_eq!(metadata["record"], "metadata");
    assert_eq!(
        metadata["schema"],
        "spinon.c11-4.repeated-text-row-span-four-fit-mixed-auto-min-precomparison/v1"
    );
    assert_eq!(metadata["sceneCount"].as_u64(), Some(SCENE_COUNT as u64));
    assert_eq!(
        metadata["uniqueTrackListCount"].as_u64(),
        Some(TRACK_LIST_COUNT as u64)
    );
    assert_eq!(metadata["devicePixelRatio"].as_u64(), Some(1));
    assert_eq!(metadata["viewportCssPx"], serde_json::json!([1280, 900]));
    assert_eq!(metadata["browserCli"], "agent-browser 0.31.1");
    assert!(
        metadata["userAgent"]
            .as_str()
            .is_some_and(|agent| agent.contains("HeadlessChrome/157.0.0.0")),
        "the independent oracle was captured by Chrome 157"
    );
    assert_eq!(metadata["chromeBinary"]["sha256"], CHROME_BINARY_SHA256);
    assert_eq!(
        metadata["fixturePath"],
        "tests/fixtures/css/c11/root-html-grid-repeated-text-row-span-four-fit-mixed-auto-minimum-precomparison.html"
    );
    assert_eq!(metadata["fixtureBytes"].as_u64(), Some(10_574));
    assert_eq!(
        metadata["fixtureSha256"],
        "66593c91c6861a227afec578f4d9b3cde2d27d87e396462c6ca63a7b374f0e6b"
    );
    assert_eq!(
        metadata["collector"]["sha256"],
        "f5f592ce970820b8ff39ea0458677944461d6122d6db087e960064b831806c82"
    );
    assert_eq!(sha256_hex(OBSERVATIONS), FULL_ORACLE_SHA256);
}

fn finish_batch(
    current_track_list: &mut Option<String>,
    scenes: &mut Vec<Value>,
    batches: &mut Vec<TrackListBatch>,
    seen_track_lists: &mut BTreeSet<String>,
) {
    let Some(track_list) = current_track_list.take() else {
        assert!(scenes.is_empty());
        return;
    };
    assert_eq!(
        scenes.len(),
        SCENES_PER_TRACK_LIST,
        "{track_list}: complete Chrome scene batch"
    );
    assert!(
        seen_track_lists.insert(track_list.clone()),
        "each full-oracle track list occurs in one contiguous batch"
    );
    assert!(
        scenes
            .iter()
            .all(|record| { record["scene"]["trackList"].as_str() == Some(track_list.as_str()) })
    );
    batches.push(TrackListBatch {
        track_list,
        scenes: std::mem::take(scenes),
    });
}

fn full_batches() -> &'static [TrackListBatch] {
    static BATCHES: OnceLock<Vec<TrackListBatch>> = OnceLock::new();
    BATCHES.get_or_init(|| {
        let mut reader = BufReader::new(GzDecoder::new(OBSERVATIONS));
        let mut line = String::new();
        assert!(
            reader
                .read_line(&mut line)
                .expect("four-fit mixed full-oracle metadata decompresses")
                > 0
        );
        let metadata = serde_json::from_str::<Value>(&line)
            .expect("four-fit mixed full-oracle metadata is JSON");
        metadata_is_reference(&metadata);

        let mut batches = Vec::with_capacity(TRACK_LIST_COUNT);
        let mut seen_track_lists = BTreeSet::new();
        let mut current_track_list = None::<String>;
        let mut scenes = Vec::with_capacity(SCENES_PER_TRACK_LIST);
        let mut expected_index = 0usize;
        loop {
            line.clear();
            if reader
                .read_line(&mut line)
                .expect("four-fit mixed full-oracle scenes decompress")
                == 0
            {
                break;
            }
            let record = serde_json::from_str::<Value>(&line)
                .expect("four-fit mixed full-oracle scene is JSON");
            assert_eq!(record["record"], "scene");
            assert_eq!(
                record["index"].as_u64(),
                Some(expected_index as u64),
                "full-oracle index coverage is contiguous and unique"
            );
            assert_eq!(record["devicePixelRatio"].as_u64(), Some(1));
            let track_list = record["scene"]["trackList"]
                .as_str()
                .expect("scene records its track list")
                .to_owned();
            if current_track_list
                .as_ref()
                .is_some_and(|current| current != &track_list)
            {
                finish_batch(
                    &mut current_track_list,
                    &mut scenes,
                    &mut batches,
                    &mut seen_track_lists,
                );
            }
            current_track_list.get_or_insert(track_list);
            scenes.push(record);
            expected_index += 1;
        }
        finish_batch(
            &mut current_track_list,
            &mut scenes,
            &mut batches,
            &mut seen_track_lists,
        );
        assert_eq!(expected_index, SCENE_COUNT);
        assert_eq!(batches.len(), TRACK_LIST_COUNT);
        assert_eq!(seen_track_lists.len(), TRACK_LIST_COUNT);
        for (batch_index, batch) in batches.iter().enumerate() {
            assert_eq!(batch.scenes.len(), SCENES_PER_TRACK_LIST);
            let first_index = batch_index * SCENES_PER_TRACK_LIST;
            for (offset, record) in batch.scenes.iter().enumerate() {
                assert_eq!(
                    record["index"].as_u64(),
                    Some((first_index + offset) as u64),
                    "{}: ordered scenes cover their track-list batch exactly",
                    batch.track_list
                );
            }
        }
        batches
    })
}

fn assert_runtime_row_units_match(record: &Value, result: &SceneResult, label: &str) {
    let expected_units = row_values(record)
        .iter()
        .map(|row| (f64::from(*row) * 64.0).round() as i64)
        .collect::<Vec<_>>();
    assert_eq!(
        result.runtime_row_units, expected_units,
        "{label}: RuntimeSession LayoutUnit row vector matches Chrome 157"
    );
}

fn assert_frame_maps_equal(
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
        assert_frame(*frame, expected[id], &format!("{label}: {id}"));
    }
}

fn mode_index(auto: bool) -> usize {
    if auto { 1 } else { 0 }
}

fn known_failure_records(indices: &[usize]) -> BTreeMap<usize, Value> {
    let targets = indices.iter().copied().collect::<BTreeSet<_>>();
    assert!(!targets.is_empty());
    let maximum = *targets.last().unwrap();
    let mut reader = BufReader::new(GzDecoder::new(OBSERVATIONS));
    let mut line = String::new();
    assert!(reader.read_line(&mut line).unwrap() > 0);
    let metadata = serde_json::from_str::<Value>(&line).unwrap();
    metadata_is_reference(&metadata);
    let mut records = BTreeMap::new();
    for expected_index in 0..=maximum {
        line.clear();
        assert!(reader.read_line(&mut line).unwrap() > 0);
        let record = serde_json::from_str::<Value>(&line).unwrap();
        assert_eq!(record["index"].as_u64(), Some(expected_index as u64));
        if targets.contains(&expected_index) {
            records.insert(expected_index, record);
        }
    }
    assert_eq!(records.len(), targets.len(), "all requested scenes exist");
    records
}

#[test]
fn parsed_root_html_four_fit_mixed_pass12_prealignment_join_is_recorded() {
    let indices = [36_929, 46_145, 64_577, 73_793, 101_441, 103_745];
    let records = known_failure_records(&indices);
    for index in indices {
        let record = &records[&index];
        let track_list = record["scene"]["trackList"].as_str().unwrap();
        let (session, initial) =
            super::super::super::run(&source_for_six_fit_mixed_minimum_track_list(track_list));
        assert_eq!(initial.state, crate::session::RuntimeLayoutState::Ready);
        let capture_phase_trace = matches!(index, 36_929 | 46_145);
        if capture_phase_trace {
            let capture_revision = phase_replay_capture_revision(&initial);
            spinon_layout::with_c11_phase_replay_capture(capture_revision, || {
                let configured_environment =
                    configure_six_fit_mixed_minimum_scene(&session, record);
                assert_eq!(
                    configured_environment,
                    capture_revision.environment(),
                    "four-fit mixed full scene {index}: requested environment revision"
                );
                let layout = session.wait_for_layout_snapshot(std::time::Duration::from_secs(5));
                assert_eq!(layout.state, crate::session::RuntimeLayoutState::Ready);
                assert_phase_replay_capture_revision(
                    &layout,
                    capture_revision,
                    &format!("four-fit mixed full scene {index}"),
                );
            });
        } else {
            configure_six_fit_mixed_minimum_scene(&session, record);
        }
        let label = format!("four-fit mixed full scene {index}");
        let diagnostic = row_sizing_diagnostic_current(&session, &label);
        if capture_phase_trace {
            let capture_revision = phase_replay_capture_revision(&initial);
            assert_eq!(
                diagnostic.revision.source(),
                capture_revision.source(),
                "{label}: captured source revision"
            );
            assert_eq!(
                diagnostic.revision.style(),
                capture_revision.style(),
                "{label}: captured style revision"
            );
            assert_eq!(
                diagnostic.revision.environment(),
                capture_revision.environment(),
                "{label}: captured environment revision"
            );
            assert_phase_replay_complete(&diagnostic, &label);
            assert_eq!(
                diagnostic.revision.intrinsic_size(),
                capture_revision.intrinsic_size(),
                "{label}: captured intrinsic-size revision"
            );
            assert_residual_allocation_matches_diagnostic(&diagnostic, &label);
        }
        let expected = row_values(record);
        let expected_units = expected
            .iter()
            .map(|row| (f64::from(*row) * 64.0).round() as i64)
            .collect::<Vec<_>>();
        eprintln!(
            "{label}: track_list={track_list:?}, expected_units={expected_units:?}, mode={}, target={}, path={}, replay={:?}, fallback={:?}, pre_stretch={:?}, normalized_units={:?}, stages={:?}",
            diagnostic.residual_rounding,
            diagnostic.target_total_units,
            diagnostic.path,
            diagnostic.replay_units,
            diagnostic.fallback_units,
            diagnostic.pre_stretch_units,
            diagnostic.normalized_units,
            diagnostic.stages
        );
        if capture_phase_trace {
            let phase_replay =
                phase_replay_json(index, diagnostic.revision, &diagnostic.phase_replay);
            eprintln!(
                "{label}: phase_replay_json={}",
                serde_json::to_string(&phase_replay).unwrap()
            );
            let residual_allocation = residual_allocation_json(index, &diagnostic);
            eprintln!(
                "{label}: residual_allocation_json={}",
                serde_json::to_string(&residual_allocation).unwrap()
            );
        }
        assert_eq!(diagnostic.normalized_units.len(), 7, "{label}: seven rows");
    }
}

fn verify_chunk(chunk_index: usize) {
    assert!(chunk_index < CHUNK_COUNT);
    let batches = full_batches();
    assert_eq!(batches.len(), TRACK_LIST_COUNT);
    let start = chunk_index * TRACK_LISTS_PER_CHUNK;
    let end = start + TRACK_LISTS_PER_CHUNK;
    let chunk = &batches[start..end];
    assert_eq!(chunk.len(), TRACK_LISTS_PER_CHUNK);
    let expected_first_scene = start * SCENES_PER_TRACK_LIST;
    let expected_end_scene = end * SCENES_PER_TRACK_LIST;
    assert_eq!(
        chunk.first().unwrap().scenes[0]["index"].as_u64(),
        Some(expected_first_scene as u64)
    );
    assert_eq!(
        chunk.last().unwrap().scenes.last().unwrap()["index"].as_u64(),
        Some((expected_end_scene - 1) as u64)
    );

    let mut expected_floor_shortfalls = [0; 2];
    let mut actual_floor_shortfalls = [0; 2];
    let mut expected_grid_end_overflows = [0; 2];
    let mut actual_grid_end_overflows = [0; 2];
    let mut scene_count = 0usize;

    for (chunk_batch_index, batch) in chunk.iter().enumerate() {
        assert_eq!(batch.scenes.len(), SCENES_PER_TRACK_LIST);
        let (session, initial) = super::super::super::run(
            &source_for_six_fit_mixed_minimum_track_list(&batch.track_list),
        );
        assert_eq!(
            initial.state,
            crate::session::RuntimeLayoutState::Ready,
            "{}: four-fit mixed source initializes: {:?}; diagnostics={:?}",
            batch.track_list,
            initial.error,
            initial.diagnostics
        );
        let mut source_order_groups = BTreeMap::<String, Vec<(String, SceneResult)>>::new();
        let mut alignment_groups = BTreeMap::<String, Vec<(String, SceneResult)>>::new();

        for record in &batch.scenes {
            let scene = &record["scene"];
            assert_eq!(
                encoded_minimum_mask(scene),
                scene["minimumMask"].as_u64().unwrap() as usize
            );
            assert!(!topology_item_ids(scene["topology"].as_str().unwrap()).is_empty());
            let index = record["index"].as_u64().unwrap();
            let label = format!("four-fit mixed full scene {index}: {scene}");
            configure_six_fit_mixed_minimum_scene(&session, record);
            let result = observe_current(&session, record, &label);
            assert_runtime_row_units_match(record, &result, &label);

            let grid_frame = frame(&record["gridFrame"]);
            for item in record["items"].as_array().unwrap() {
                let id = item["id"].as_str().unwrap();
                if id == "empty" {
                    continue;
                }
                let auto = scene["autoItems"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|value| value.as_str() == Some(id));
                let mode = mode_index(auto);
                let expected_item = frame(&item["frame"]);
                let expected_payload = frame(&item["payloadFrame"]);
                let eligible = eligible_for_auto_minimum(record, id);
                let expected_floor = eligible && expected_payload[3] > expected_item[3] + 0.01;
                let actual_floor =
                    eligible && result.payload_frames[id][3] > result.item_frames[id][3] + 0.01;
                assert_eq!(actual_floor, expected_floor, "{label}: {id} payload floor");
                expected_floor_shortfalls[mode] += expected_floor as usize;
                actual_floor_shortfalls[mode] += actual_floor as usize;

                let expected_overflow = grid_end_overflow(expected_payload, grid_frame);
                let actual_overflow = grid_end_overflow(result.payload_frames[id], grid_frame);
                assert_eq!(
                    actual_overflow, expected_overflow,
                    "{label}: {id} Grid-end overflow"
                );
                expected_grid_end_overflows[mode] += expected_overflow as usize;
                actual_grid_end_overflows[mode] += actual_overflow as usize;
            }

            source_order_groups
                .entry(source_order_key(scene))
                .or_default()
                .push((
                    scene["topology"].as_str().unwrap().to_owned(),
                    result.clone(),
                ));
            alignment_groups
                .entry(alignment_key(scene))
                .or_default()
                .push((scene["alignContent"].as_str().unwrap().to_owned(), result));
            scene_count += 1;
        }

        assert_eq!(
            source_order_groups.len(),
            96,
            "{}: paired DOM orders",
            batch.track_list
        );
        for (key, mut pair) in source_order_groups {
            pair.sort_by(|left, right| left.0.cmp(&right.0));
            assert_eq!(pair.len(), 2, "{key}: forward/reverse pair");
            assert_ne!(pair[0].0, pair[1].0);
            assert_eq!(
                pair[0].1.runtime_row_units, pair[1].1.runtime_row_units,
                "{key}: RuntimeSession rows are invariant across DOM order"
            );
            assert_frame_maps_equal(&pair[0].1.item_frames, &pair[1].1.item_frames, &key);
            assert_frame_maps_equal(
                &pair[0].1.payload_frames,
                &pair[1].1.payload_frames,
                &format!("{key}: payload"),
            );
        }

        assert_eq!(
            alignment_groups.len(),
            96,
            "{}: paired alignments",
            batch.track_list
        );
        for (key, mut pair) in alignment_groups {
            pair.sort_by(|left, right| left.0.cmp(&right.0));
            assert_eq!(pair.len(), 2, "{key}: start/stretch pair");
            assert_eq!(pair[0].0, "start");
            assert_eq!(pair[1].0, "stretch");
            let auto_row = key
                .split('|')
                .next()
                .unwrap()
                .split_whitespace()
                .position(|member| member == "auto")
                .expect("one auto tail is present")
                + 1;
            for (row_index, (start, stretch)) in pair[0]
                .1
                .runtime_row_units
                .iter()
                .zip(&pair[1].1.runtime_row_units)
                .enumerate()
            {
                if row_index == auto_row {
                    assert!(stretch >= start, "{key}: auto row may grow");
                } else {
                    assert_eq!(stretch, start, "{key}: other tracks stay fixed");
                }
            }
        }

        eprintln!(
            "four-fit mixed full chunk {} track lists: {} / {}",
            chunk_index + 1,
            chunk_batch_index + 1,
            TRACK_LISTS_PER_CHUNK
        );
    }

    assert_eq!(scene_count, SCENES_PER_CHUNK);
    assert_eq!(actual_floor_shortfalls, expected_floor_shortfalls);
    assert_eq!(actual_grid_end_overflows, expected_grid_end_overflows);
    assert_eq!(
        actual_floor_shortfalls[1], 0,
        "auto preserves eligible payload floor"
    );
    eprintln!(
        "four-fit mixed full chunk {} ({} scenes): floor shortfalls zero/auto={actual_floor_shortfalls:?}; Grid-end overflows zero/auto={actual_grid_end_overflows:?}",
        chunk_index + 1,
        scene_count
    );
}

#[test]
fn parsed_root_html_four_fit_mixed_minimum_matrix_metadata_covers_full_oracle() {
    let batches = full_batches();
    assert_eq!(batches.len(), TRACK_LIST_COUNT);
    let mut covered_track_lists = BTreeSet::new();
    let mut covered_scenes = 0usize;
    for chunk_index in 0..CHUNK_COUNT {
        let start = chunk_index * TRACK_LISTS_PER_CHUNK;
        let end = start + TRACK_LISTS_PER_CHUNK;
        let chunk = &batches[start..end];
        assert_eq!(chunk.len(), TRACK_LISTS_PER_CHUNK);
        for batch in chunk {
            assert!(covered_track_lists.insert(batch.track_list.as_str()));
            assert_eq!(batch.scenes.len(), SCENES_PER_TRACK_LIST);
            covered_scenes += batch.scenes.len();
        }
    }
    assert_eq!(covered_track_lists.len(), TRACK_LIST_COUNT);
    assert_eq!(covered_scenes, SCENE_COUNT);
}

#[test]
fn parsed_root_html_four_fit_mixed_scene_36929_runtime_rows_match_chrome() {
    let batches = full_batches();
    let (batch, record) = batches
        .iter()
        .find_map(|batch| {
            batch
                .scenes
                .iter()
                .find(|record| record["index"].as_u64() == Some(36_929))
                .map(|record| (batch, record))
        })
        .expect("known four-fit residual scene 36929 is in the oracle");
    let (session, initial) = super::super::super::run(
        &source_for_six_fit_mixed_minimum_track_list(&batch.track_list),
    );
    assert_eq!(
        initial.state,
        crate::session::RuntimeLayoutState::Ready,
        "scene 36929 initializes: {:?}; diagnostics={:?}",
        initial.error,
        initial.diagnostics
    );
    let capture_revision = phase_replay_capture_revision(&initial);
    spinon_layout::with_c11_phase_replay_capture(capture_revision, || {
        let configured_environment = configure_six_fit_mixed_minimum_scene(&session, record);
        assert_eq!(
            configured_environment,
            capture_revision.environment(),
            "scene 36929: requested environment revision"
        );
        let layout = session.wait_for_layout_snapshot(std::time::Duration::from_secs(5));
        assert_eq!(
            layout.state,
            crate::session::RuntimeLayoutState::Ready,
            "scene 36929 completes: {:?}; diagnostics={:?}",
            layout.error,
            layout.diagnostics
        );
        assert_phase_replay_capture_revision(&layout, capture_revision, "scene 36929");
    });
    let diagnostic = row_sizing_diagnostic_current(&session, "scene 36929");
    assert_phase_replay_complete(&diagnostic, "scene 36929");
    assert_residual_allocation_matches_diagnostic(&diagnostic, "scene 36929");
    assert_eq!(diagnostic.target_total_units, 9_600);
    assert_eq!(
        diagnostic
            .residual_allocation
            .as_ref()
            .expect("scene 36929 records its residual allocation")
            .selected_rows,
        [5],
        "scene 36929: Chrome 157 row vector assigns the residual to the auto row"
    );
    let runtime_row_units = diagnostic.normalized_units.clone();
    let expected_units = row_values(record)
        .iter()
        .map(|row| (f64::from(*row) * 64.0).round() as i64)
        .collect::<Vec<_>>();
    assert_eq!(
        runtime_row_units, expected_units,
        "scene 36929: RuntimeSession LayoutUnit rows match Chrome 157"
    );
}

#[test]
fn parsed_root_html_four_fit_mixed_minimum_matrix_full_chunk_01_matches_chrome() {
    verify_chunk(0);
}

#[test]
fn parsed_root_html_four_fit_mixed_minimum_matrix_full_chunk_02_matches_chrome() {
    verify_chunk(1);
}

#[test]
fn parsed_root_html_four_fit_mixed_minimum_matrix_full_chunk_03_matches_chrome() {
    verify_chunk(2);
}

#[test]
fn parsed_root_html_four_fit_mixed_minimum_matrix_full_chunk_04_matches_chrome() {
    verify_chunk(3);
}

#[test]
fn parsed_root_html_four_fit_mixed_minimum_matrix_full_chunk_05_matches_chrome() {
    verify_chunk(4);
}

#[test]
fn parsed_root_html_four_fit_mixed_minimum_matrix_full_chunk_06_matches_chrome() {
    verify_chunk(5);
}

#[test]
fn parsed_root_html_four_fit_mixed_minimum_matrix_full_chunk_07_matches_chrome() {
    verify_chunk(6);
}

#[test]
fn parsed_root_html_four_fit_mixed_minimum_matrix_full_chunk_08_matches_chrome() {
    verify_chunk(7);
}

#[test]
fn parsed_root_html_four_fit_mixed_minimum_matrix_full_chunk_09_matches_chrome() {
    verify_chunk(8);
}

#[test]
fn parsed_root_html_four_fit_mixed_minimum_matrix_full_chunk_10_matches_chrome() {
    verify_chunk(9);
}

#[test]
fn parsed_root_html_four_fit_mixed_minimum_matrix_full_chunk_11_matches_chrome() {
    verify_chunk(10);
}

#[test]
fn parsed_root_html_four_fit_mixed_minimum_matrix_full_chunk_12_matches_chrome() {
    verify_chunk(11);
}
