use super::*;
use flate2::read::GzDecoder;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader};

const OBSERVATIONS: &[u8] = include_bytes!(
    "../../../../../../../../spec/internal/evidence/c11-4-root-html-repeated-text-row-span-five-fit-mixed-auto-minimum-precomparison-2026-11-12/exact-binary-pass01/chrome157-five-fit-mixed-observation.ndjson.gz"
);
const FIXTURE: &[u8] = include_bytes!(
    "../../../../../../../../tests/fixtures/css/c11/root-html-grid-repeated-text-row-span-five-fit-mixed-auto-minimum-precomparison.html"
);
const FULL_ORACLE_SHA256: &str = "e774096b9eb656a51cafe3ccd5eff5cf12b5b7188a106afb89c7c626ac60c703";
const FIXTURE_SHA256: &str = "33ce9cdc4b25949d2ba0b4342b98146931e6265c22b7869d7673961a17b5c96e";
const SCENE_COUNT: usize = 414_720;
const TRACK_LIST_COUNT: usize = 2_160;
const SCENES_PER_TRACK_LIST: usize = 192;
const CHUNK_COUNT: usize = 12;
const TRACK_LISTS_PER_CHUNK: usize = TRACK_LIST_COUNT / CHUNK_COUNT;
const SCENES_PER_CHUNK: usize = SCENES_PER_TRACK_LIST * TRACK_LISTS_PER_CHUNK;

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn validate_reference_metadata(metadata: &Value) {
    assert_eq!(metadata["record"], "metadata");
    assert_eq!(
        metadata["schema"],
        "spinon.c11-4.repeated-text-row-span-five-fit-mixed-auto-min-precomparison/v1"
    );
    assert_eq!(metadata["sceneCount"].as_u64(), Some(SCENE_COUNT as u64));
    assert_eq!(
        metadata["uniqueTrackListCount"].as_u64(),
        Some(TRACK_LIST_COUNT as u64)
    );
    assert_eq!(metadata["devicePixelRatio"].as_f64(), Some(1.0));
    assert_eq!(metadata["viewportCssPx"], serde_json::json!([1280, 900]));
    assert_eq!(
        metadata["fixturePath"],
        "tests/fixtures/css/c11/root-html-grid-repeated-text-row-span-five-fit-mixed-auto-minimum-precomparison.html"
    );
    assert_eq!(
        metadata["fixtureBytes"].as_u64(),
        Some(FIXTURE.len() as u64)
    );
    assert_eq!(metadata["fixtureSha256"], FIXTURE_SHA256);
    assert_eq!(metadata["browserCli"], "agent-browser 0.31.1");
    assert_eq!(metadata["chromeFullVersion"], "157.0.8103.79");
    assert_eq!(metadata["chromeBundleVersion"], "8103.79");
    assert_eq!(
        metadata["chromiumRevision"],
        "6dc9bc3bdaea5c35ed6d41fceab2f7a3a2227c4f"
    );
    assert_eq!(
        metadata["chromeExecutable"],
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
    );
    assert_eq!(
        metadata["chromeExecutableSha256"],
        "23010a3aeff294b54c6e8dc9a88e61388ec4655e2c10216c8a4ae2c050bfcb1b"
    );
    assert_eq!(
        metadata["chromeFramework"],
        "/Applications/Google Chrome.app/Contents/Frameworks/Google Chrome Framework.framework/Versions/157.0.8103.79/Google Chrome Framework"
    );
    assert_eq!(
        metadata["chromeFrameworkSha256"],
        "bbcd4eb4ec601d41a891771462c75497b7ef6f4d5a9de5d77b5ae4292418bef2"
    );
    assert_eq!(
        metadata["chromeVersionPageSha256"],
        "5d5e916576aa4723fb263a70a1a6c4679866721ef99e1d39d09720d185928857"
    );
    assert_eq!(
        metadata["collectorPath"],
        "spec/internal/evidence/c11-4-root-html-repeated-text-row-span-five-fit-mixed-auto-minimum-precomparison-2026-11-12/exact-binary-pass01/capture-chrome.mjs"
    );
    assert_eq!(
        metadata["collectorSha256"],
        "adb2ae17b3adfaaf492a9a7c65587b14e89a8ec64cd5c796d9384ffb287bed15"
    );
    assert!(
        metadata["userAgent"]
            .as_str()
            .is_some_and(|agent| agent.contains("HeadlessChrome/157.0.0.0")),
        "the independent oracle was captured by Chrome 157"
    );
    assert_eq!(metadata["orderedCapAssignments"].as_u64(), Some(120));
    assert_eq!(metadata["fitPositionSets"].as_u64(), Some(6));
    assert_eq!(
        metadata["minimumAssignments"]["span2Six"].as_u64(),
        Some(32)
    );
    assert_eq!(
        metadata["minimumAssignments"]["span2Span3Six"].as_u64(),
        Some(16)
    );
    assert_eq!(sha256_hex(OBSERVATIONS), FULL_ORACLE_SHA256);
    assert_eq!(sha256_hex(FIXTURE), FIXTURE_SHA256);
}

fn read_metadata(lines: &mut impl Iterator<Item = std::io::Result<String>>) -> Value {
    let line = lines
        .next()
        .expect("full five-fit mixed Chrome metadata is present")
        .expect("full five-fit mixed Chrome metadata decompresses");
    let metadata = serde_json::from_str::<Value>(&line)
        .expect("full five-fit mixed Chrome metadata is valid JSON");
    validate_reference_metadata(&metadata);
    metadata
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

fn finish_track_list(
    track_list: String,
    records: Vec<Value>,
    scene_count: usize,
    track_list_index: usize,
    range: Option<(usize, usize)>,
    seen_track_lists: &mut BTreeSet<String>,
    selected: &mut Vec<(String, Vec<Value>)>,
) {
    assert_eq!(
        scene_count, SCENES_PER_TRACK_LIST,
        "{track_list}: full Chrome track-list scene count"
    );
    assert!(
        seen_track_lists.insert(track_list.clone()),
        "full Chrome track-list order contains unique lists"
    );
    if range.is_some_and(|(start, end)| (start..end).contains(&track_list_index)) {
        assert_eq!(records.len(), SCENES_PER_TRACK_LIST);
        selected.push((track_list, records));
    }
}

fn scan_full_oracle(range: Option<(usize, usize)>) -> Vec<(String, Vec<Value>)> {
    let decoder = GzDecoder::new(OBSERVATIONS);
    let mut lines = BufReader::new(decoder).lines();
    let metadata = read_metadata(&mut lines);
    let mut expected_index = 0usize;
    let mut track_list_index = 0usize;
    let mut current_track_list = None::<String>;
    let mut current_records = Vec::with_capacity(SCENES_PER_TRACK_LIST);
    let mut current_scene_count = 0usize;
    let mut seen_track_lists = BTreeSet::new();
    let mut selected = Vec::new();

    for line in lines {
        let line = line.expect("full five-fit mixed Chrome scene decompresses");
        let record = serde_json::from_str::<Value>(&line)
            .expect("full five-fit mixed Chrome scene is valid JSON");
        assert_eq!(record["record"], "scene");
        assert_eq!(
            record["index"].as_u64(),
            Some(expected_index as u64),
            "Chrome scene index is unique and contiguous"
        );
        expected_index += 1;
        let track_list = record["scene"]["trackList"]
            .as_str()
            .expect("Chrome scene records its track list")
            .to_owned();

        if current_track_list
            .as_ref()
            .is_some_and(|current| current != &track_list)
        {
            finish_track_list(
                current_track_list
                    .take()
                    .expect("completed track list has a name"),
                std::mem::take(&mut current_records),
                current_scene_count,
                track_list_index,
                range,
                &mut seen_track_lists,
                &mut selected,
            );
            track_list_index += 1;
            current_scene_count = 0;
        }
        current_track_list.get_or_insert(track_list);
        current_scene_count += 1;
        if range.is_some_and(|(start, end)| (start..end).contains(&track_list_index)) {
            current_records.push(record);
        }
    }

    if let Some(track_list) = current_track_list {
        finish_track_list(
            track_list,
            current_records,
            current_scene_count,
            track_list_index,
            range,
            &mut seen_track_lists,
            &mut selected,
        );
        track_list_index += 1;
    }

    assert_eq!(expected_index, SCENE_COUNT);
    assert_eq!(metadata["sceneCount"].as_u64(), Some(expected_index as u64));
    assert_eq!(track_list_index, TRACK_LIST_COUNT);
    assert_eq!(seen_track_lists.len(), TRACK_LIST_COUNT);
    if let Some((start, end)) = range {
        assert_eq!(end - start, TRACK_LISTS_PER_CHUNK);
        assert_eq!(selected.len(), TRACK_LISTS_PER_CHUNK);
        let selected_scene_count = selected
            .iter()
            .map(|(_, scenes)| scenes.len())
            .sum::<usize>();
        assert_eq!(selected_scene_count, SCENES_PER_CHUNK);
        for (offset, (_, scenes)) in selected.iter().enumerate() {
            let first_scene_index = (start + offset) * SCENES_PER_TRACK_LIST;
            for (scene_offset, record) in scenes.iter().enumerate() {
                assert_eq!(
                    record["index"].as_u64(),
                    Some((first_scene_index + scene_offset) as u64),
                    "selected track-list chunk has exact contiguous scene coverage"
                );
            }
        }
    }
    selected
}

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

fn mode_index(is_auto: bool) -> usize {
    usize::from(is_auto)
}

fn grid_end_overflow(frame: [f32; 4], grid_frame: [f32; 4]) -> bool {
    frame[1] + frame[3] > grid_frame[1] + grid_frame[3] + 0.01
}

fn run_matrix_chunk(chunk: usize) {
    assert!((1..=CHUNK_COUNT).contains(&chunk));
    let start = (chunk - 1) * TRACK_LISTS_PER_CHUNK;
    let end = start + TRACK_LISTS_PER_CHUNK;
    let batches = scan_full_oracle(Some((start, end)));
    assert_eq!(batches.len(), TRACK_LISTS_PER_CHUNK);

    let mut expected_floor_shortfalls = [0; 2];
    let mut actual_floor_shortfalls = [0; 2];
    let mut expected_grid_end_overflows = [0; 2];
    let mut actual_grid_end_overflows = [0; 2];
    for (batch_offset, (track_list, scenes)) in batches.iter().enumerate() {
        let batch_index = start + batch_offset;
        assert_eq!(scenes.len(), SCENES_PER_TRACK_LIST, "{track_list}");
        let (session, initial) = run(&source_for_six_fit_mixed_minimum_track_list(track_list));
        assert_eq!(
            initial.state,
            crate::session::RuntimeLayoutState::Ready,
            "{track_list}: mixed profile initializes: {:?}; diagnostics={:?}",
            initial.error,
            initial.diagnostics
        );

        let mut source_order_groups = BTreeMap::<String, Vec<(String, SceneResult)>>::new();
        let mut alignment_groups = BTreeMap::<String, Vec<(String, SceneResult)>>::new();
        for record in scenes {
            let scene = &record["scene"];
            let label = format!("five-fit mixed full scene {}: {scene}", record["index"]);
            assert_eq!(
                super::encoded_minimum_mask(scene),
                scene["minimumMask"].as_u64().unwrap() as usize
            );
            let requested_environment = configure_six_fit_mixed_minimum_scene(&session, record);
            let result = observe_current(&session, record, &label);
            assert_eq!(
                result.runtime_environment_revision,
                requested_environment.get(),
                "{label}: completed RuntimeSession uses the requested environment revision"
            );
            assert_runtime_row_units_match(record, &result, &label);

            let grid_frame = frame(&record["gridFrame"]);
            for item in record["items"].as_array().unwrap() {
                let id = item["id"].as_str().unwrap();
                if id == "empty" {
                    continue;
                }
                let is_auto = scene["autoItems"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|value| value.as_str() == Some(id));
                let mode = mode_index(is_auto);
                let expected_item = frame(&item["frame"]);
                let expected_payload = frame(&item["payloadFrame"]);
                let actual_item = result.item_frames[id];
                let actual_payload = result.payload_frames[id];
                let eligible = eligible_for_auto_minimum(record, id);
                let expected_shortfall = eligible && expected_payload[3] > expected_item[3] + 0.01;
                let actual_shortfall = eligible && actual_payload[3] > actual_item[3] + 0.01;
                expected_floor_shortfalls[mode] += usize::from(expected_shortfall);
                actual_floor_shortfalls[mode] += usize::from(actual_shortfall);

                let expected_overflow = grid_end_overflow(expected_payload, grid_frame);
                let actual_overflow = grid_end_overflow(actual_payload, grid_frame);
                assert_eq!(actual_overflow, expected_overflow, "{label}: {id} overflow");
                expected_grid_end_overflows[mode] += usize::from(expected_overflow);
                actual_grid_end_overflows[mode] += usize::from(actual_overflow);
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
        }

        let selected_masks = scenes
            .iter()
            .map(|record| {
                let scene = &record["scene"];
                let family = scene["topology"]
                    .as_str()
                    .unwrap()
                    .rsplit_once('-')
                    .unwrap()
                    .0;
                (family.to_owned(), super::encoded_minimum_mask(scene))
            })
            .collect::<BTreeSet<_>>();
        assert_eq!(source_order_groups.len(), selected_masks.len() * 2);
        for (key, mut pair) in source_order_groups {
            pair.sort_by(|left, right| left.0.cmp(&right.0));
            assert_eq!(pair.len(), 2, "{key}: source-order pair");
            assert_ne!(pair[0].0, pair[1].0, "{key}: DOM order differs");
            assert_eq!(
                pair[0].1.runtime_row_units.len(),
                pair[1].1.runtime_row_units.len(),
                "{key}: row count"
            );
            assert_eq!(
                pair[0].1.runtime_row_units, pair[1].1.runtime_row_units,
                "{key}: actual runtime row units are invariant under DOM order"
            );
            super::assert_frame_maps_equal(&pair[0].1.item_frames, &pair[1].1.item_frames, &key);
            super::assert_frame_maps_equal(
                &pair[0].1.payload_frames,
                &pair[1].1.payload_frames,
                &format!("{key}: payload"),
            );
        }

        assert_eq!(alignment_groups.len(), selected_masks.len() * 2);
        for (key, mut pair) in alignment_groups {
            pair.sort_by(|left, right| left.0.cmp(&right.0));
            assert_eq!(pair.len(), 2, "{key}: alignment pair");
            assert_eq!(pair[0].0, "start");
            assert_eq!(pair[1].0, "stretch");
            assert_eq!(
                pair[0].1.runtime_row_units.len(),
                pair[1].1.runtime_row_units.len(),
                "{key}: row count"
            );
            let track_list = key
                .split('|')
                .next()
                .expect("track list is in alignment key");
            let members = track_list.split_whitespace().collect::<Vec<_>>();
            let auto_tail_row = members
                .iter()
                .position(|member| *member == "auto")
                .map(|implicit_index| implicit_index + 1);
            let start_rows = &pair[0].1.runtime_row_units;
            let stretch_rows = &pair[1].1.runtime_row_units;
            if let Some(auto_tail_row) = auto_tail_row {
                let start_total = start_rows.iter().sum::<i64>();
                let stretch_total = stretch_rows.iter().sum::<i64>();
                let expected_total = start_total.max(220 * 64);
                assert!(
                    stretch_total.abs_diff(expected_total) <= 1,
                    "{key}: auto tail stretch fills remaining Grid block size in LayoutUnits"
                );
                for (index, (start, stretch)) in start_rows.iter().zip(stretch_rows).enumerate() {
                    if index == auto_tail_row {
                        assert!(stretch >= start, "{key}: stretch cannot shrink auto tail");
                    } else {
                        assert_eq!(stretch, start, "{key}: non-auto row {index}");
                    }
                }
            } else {
                assert_eq!(start_rows, stretch_rows, "{key}: intrinsic rows are fixed");
                super::assert_frame_maps_equal(
                    &pair[0].1.item_frames,
                    &pair[1].1.item_frames,
                    &key,
                );
                super::assert_frame_maps_equal(
                    &pair[0].1.payload_frames,
                    &pair[1].1.payload_frames,
                    &format!("{key}: payload"),
                );
            }
        }

        if (batch_offset + 1) % 30 == 0 || batch_offset + 1 == batches.len() {
            eprintln!(
                "five-fit mixed full track lists: {} / {end} (chunk {chunk}/{CHUNK_COUNT})",
                batch_index + 1
            );
        }
    }

    assert_eq!(actual_floor_shortfalls, expected_floor_shortfalls);
    assert_eq!(actual_grid_end_overflows, expected_grid_end_overflows);
    assert_eq!(
        actual_floor_shortfalls[1], 0,
        "automatic minimum preserves eligible payload floor"
    );
    eprintln!(
        "five-fit mixed full chunk {chunk}: {} scenes; floor shortfalls zero/auto={:?}; Grid-end overflows zero/auto={:?}",
        SCENES_PER_CHUNK, actual_floor_shortfalls, actual_grid_end_overflows
    );
}

#[test]
fn parsed_root_html_five_fit_mixed_minimum_matrix_full_metadata_covers_all_414720_scenes() {
    assert_eq!(sha256_hex(OBSERVATIONS), FULL_ORACLE_SHA256);
    assert_eq!(sha256_hex(FIXTURE), FIXTURE_SHA256);
    let selected = scan_full_oracle(None);
    assert!(selected.is_empty());
}

fn known_failure_records(indices: &[usize]) -> BTreeMap<usize, Value> {
    let targets = indices.iter().copied().collect::<BTreeSet<_>>();
    assert!(!targets.is_empty());
    let maximum = *targets.last().unwrap();
    let mut lines = BufReader::new(GzDecoder::new(OBSERVATIONS)).lines();
    let _metadata = read_metadata(&mut lines);
    let mut records = BTreeMap::new();
    for expected_index in 0..=maximum {
        let line = lines
            .next()
            .expect("selected full-oracle scene exists")
            .expect("selected full-oracle scene decompresses");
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
fn parsed_root_html_five_fit_mixed_pass12_prealignment_join_is_recorded() {
    let index = 207_425;
    let records = known_failure_records(&[index]);
    let record = &records[&index];
    let track_list = record["scene"]["trackList"].as_str().unwrap();
    let (session, initial) =
        super::super::super::run(&source_for_six_fit_mixed_minimum_track_list(track_list));
    assert_eq!(initial.state, crate::session::RuntimeLayoutState::Ready);
    let capture_revision = phase_replay_capture_revision(&initial);
    spinon_layout::with_c11_phase_replay_capture(capture_revision, || {
        let configured_environment = configure_six_fit_mixed_minimum_scene(&session, record);
        assert_eq!(
            configured_environment,
            capture_revision.environment(),
            "five-fit mixed full scene {index}: requested environment revision"
        );
        let layout = session.wait_for_layout_snapshot(std::time::Duration::from_secs(5));
        assert_eq!(layout.state, crate::session::RuntimeLayoutState::Ready);
        assert_phase_replay_capture_revision(
            &layout,
            capture_revision,
            &format!("five-fit mixed full scene {index}"),
        );
    });
    let label = format!("five-fit mixed full scene {index}");
    let diagnostic = row_sizing_diagnostic_current(&session, &label);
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
    let phase_replay = phase_replay_json(index, diagnostic.revision, &diagnostic.phase_replay);
    eprintln!(
        "{label}: phase_replay_json={}",
        serde_json::to_string(&phase_replay).unwrap()
    );
    let residual_allocation = residual_allocation_json(index, &diagnostic);
    eprintln!(
        "{label}: residual_allocation_json={}",
        serde_json::to_string(&residual_allocation).unwrap()
    );
    assert_eq!(diagnostic.normalized_units.len(), 7, "{label}: seven rows");
    assert_eq!(
        diagnostic.normalized_units, expected_units,
        "{label}: pinned Chrome 157 row vector in 1/64px units"
    );
}

#[test]
fn parsed_root_html_five_fit_mixed_residual_tie_sibling_scenes_match_chrome() {
    let indices = [207_425, 207_432, 209_153];
    let records = known_failure_records(&indices);
    let mut active_track_list = None;
    let mut active_session = None;

    for index in indices {
        let record = &records[&index];
        let track_list = record["scene"]["trackList"].as_str().unwrap();
        if active_track_list.as_deref() != Some(track_list) {
            let (session, initial) =
                super::super::super::run(&source_for_six_fit_mixed_minimum_track_list(track_list));
            assert_eq!(
                initial.state,
                crate::session::RuntimeLayoutState::Ready,
                "five-fit mixed residual-tie track list {track_list}: initializes"
            );
            active_track_list = Some(track_list.to_owned());
            active_session = Some(session);
        }

        let label = format!("five-fit mixed residual-tie scene {index}");
        let session = active_session
            .as_ref()
            .expect("scene track list has a session");
        configure_six_fit_mixed_minimum_scene(session, record);
        let result = observe_current(session, record, &label);
        assert_runtime_row_units_match(record, &result, &label);
    }
}

#[test]
fn parsed_root_html_five_fit_auto_minimum_selects_last_row_tie_mode_only_when_covered() {
    let indices = [8, 16];
    let records = known_failure_records(&indices);
    let mut active_track_list = None;
    let mut active_session = None;

    for (index, expected_mode, expected_auto_item, expected_last_row_coverage) in [
        (8, "NearestAutoMinimumFitCapFirst", "D", false),
        (16, "NearestAutoMinimumLaterTie", "E", true),
    ] {
        let record = &records[&index];
        assert_eq!(record["scene"]["topology"], "span2Six-forward");
        let auto_items = record["scene"]["autoItems"].as_array().unwrap();
        assert_eq!(auto_items.len(), 1);
        let auto_item = auto_items[0].as_str().unwrap();
        assert_eq!(auto_item, expected_auto_item);
        let placements = record["scene"]["items"].as_array().unwrap();
        let placement = placements
            .iter()
            .find(|placement| placement[0].as_str() == Some(auto_item))
            .expect("the automatic-minimum item has a placement record");
        let row_start_line = placement[1]
            .as_u64()
            .expect("the pinned row start is a positive line")
            as usize;
        let row_span = placement[2]
            .as_u64()
            .expect("the pinned row span is positive") as usize;
        let final_row_index = placements
            .iter()
            .map(|placement| {
                let start_line = placement[1].as_u64().unwrap() as usize;
                let span = placement[2].as_u64().unwrap() as usize;
                start_line - 1 + span - 1
            })
            .max()
            .expect("the pinned scene has visible items");
        let auto_item_last_row_coverage = row_start_line - 1 + row_span - 1 >= final_row_index;
        assert_eq!(
            auto_item_last_row_coverage, expected_last_row_coverage,
            "scene {index}: {auto_item} placement determines final-row coverage"
        );
        let track_list = record["scene"]["trackList"].as_str().unwrap();
        if active_track_list.as_deref() != Some(track_list) {
            let (session, initial) =
                super::super::super::run(&source_for_six_fit_mixed_minimum_track_list(track_list));
            assert_eq!(
                initial.state,
                crate::session::RuntimeLayoutState::Ready,
                "last-row selector track list {track_list}: initializes"
            );
            active_track_list = Some(track_list.to_owned());
            active_session = Some(session);
        }

        let label = format!("five-fit last-row selector scene {index}");
        let session = active_session
            .as_ref()
            .expect("scene track list has a session");
        let requested_environment = configure_six_fit_mixed_minimum_scene(session, record);
        let result = observe_current(session, record, &label);
        assert_eq!(
            result.runtime_environment_revision,
            requested_environment.get(),
            "{label}: completed layout uses the requested environment"
        );
        assert_runtime_row_units_match(record, &result, &label);
        let diagnostic = row_sizing_diagnostic_current(session, &label);
        assert_eq!(
            diagnostic.residual_rounding, expected_mode,
            "{label}: automatic minimum placement selects the expected residual mode"
        );
    }
}

macro_rules! full_matrix_chunk {
    ($name:ident, $chunk:expr) => {
        #[test]
        fn $name() {
            run_matrix_chunk($chunk);
        }
    };
}

full_matrix_chunk!(
    parsed_root_html_five_fit_mixed_minimum_matrix_full_chunk_01_matches_chrome,
    1
);
full_matrix_chunk!(
    parsed_root_html_five_fit_mixed_minimum_matrix_full_chunk_02_matches_chrome,
    2
);
full_matrix_chunk!(
    parsed_root_html_five_fit_mixed_minimum_matrix_full_chunk_03_matches_chrome,
    3
);
full_matrix_chunk!(
    parsed_root_html_five_fit_mixed_minimum_matrix_full_chunk_04_matches_chrome,
    4
);
full_matrix_chunk!(
    parsed_root_html_five_fit_mixed_minimum_matrix_full_chunk_05_matches_chrome,
    5
);
full_matrix_chunk!(
    parsed_root_html_five_fit_mixed_minimum_matrix_full_chunk_06_matches_chrome,
    6
);
full_matrix_chunk!(
    parsed_root_html_five_fit_mixed_minimum_matrix_full_chunk_07_matches_chrome,
    7
);
full_matrix_chunk!(
    parsed_root_html_five_fit_mixed_minimum_matrix_full_chunk_08_matches_chrome,
    8
);
full_matrix_chunk!(
    parsed_root_html_five_fit_mixed_minimum_matrix_full_chunk_09_matches_chrome,
    9
);
full_matrix_chunk!(
    parsed_root_html_five_fit_mixed_minimum_matrix_full_chunk_10_matches_chrome,
    10
);
full_matrix_chunk!(
    parsed_root_html_five_fit_mixed_minimum_matrix_full_chunk_11_matches_chrome,
    11
);
full_matrix_chunk!(
    parsed_root_html_five_fit_mixed_minimum_matrix_full_chunk_12_matches_chrome,
    12
);
