#![cfg(all(test, feature = "c11-4-gridset-cft-candidate-pair-fixture-test"))]

use super::super::three_fit_auto_minimum::{
    assert_phase_replay_capture_revision, configure_six_fit_mixed_minimum_scene, observe_current,
    phase_replay_capture_revision, row_values, source_for_six_fit_mixed_minimum_track_list,
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::io::{self, Write};
use std::sync::OnceLock;
use std::time::Duration;

mod trace;

const RAW: &[u8] = include_bytes!(
    "../../../../../../../../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-2026-12-11/cft-40-pair-recapture-pass01/candidate-pairs-pass01.ndjson"
);
const CFT_VERIFICATION: &[u8] = include_bytes!(
    "../../../../../../../../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-2026-12-11/cft-40-pair-recapture-pass01/verification-pass01.json"
);
const PAIR_MANIFEST: &[u8] = include_bytes!(
    "../../../../../../../../spec/internal/evidence/c11-4-blink-gridset-runtime-trace-contract-2026-12-11/candidate-pair-manifest-pass01.json"
);
const PAIR_VERIFICATION: &[u8] = include_bytes!(
    "../../../../../../../../spec/internal/evidence/c11-4-blink-gridset-runtime-trace-contract-2026-12-11/candidate-pair-manifest-verification-pass01.json"
);

const RAW_SHA256: &str = "dad5d492d804352c15d58952f9744f0df4569b82ba7dd5b358d0aa8a6fb0ed19";
const CFT_VERIFICATION_SHA256: &str =
    "8396cde67f248b0de6d79eb65cd4e66771e8578a1b38f302f52ef374866a037a";
const PAIR_MANIFEST_SHA256: &str =
    "2b28eeac8862791407e6d04c098cffdac205a061e597cff68d85f3772a84ee02";
const PAIR_VERIFICATION_SHA256: &str =
    "378a42c31046969a1c23ec48bdb866be70da474fff6fa473404bff42bfc67b6c";
const FIXTURE_SHA256: &str = "66593c91c6861a227afec578f4d9b3cde2d27d87e396462c6ca63a7b374f0e6b";
const SCENE_COUNT: usize = 40;
const ROW_TOLERANCE_CSS_PX: f32 = 0.01;

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn json_lines(bytes: &[u8], label: &str) -> Vec<Value> {
    std::str::from_utf8(bytes)
        .unwrap_or_else(|error| panic!("{label} is UTF-8: {error}"))
        .lines()
        .map(|line| {
            serde_json::from_str(line).unwrap_or_else(|error| panic!("{label} is JSON: {error}"))
        })
        .collect()
}

fn records() -> &'static [Value] {
    static RECORDS: OnceLock<Vec<Value>> = OnceLock::new();
    RECORDS.get_or_init(|| json_lines(RAW, "CFT 40-scene raw"))
}

fn pair_manifest() -> &'static Value {
    static MANIFEST: OnceLock<Value> = OnceLock::new();
    MANIFEST.get_or_init(|| {
        serde_json::from_slice(PAIR_MANIFEST).expect("fixed pair manifest is valid JSON")
    })
}

fn emit(record: &Value) {
    let stdout = io::stdout();
    let mut output = stdout.lock();
    writeln!(
        output,
        "SPINON_C11_4_CURRENT_SOURCE_SCENE {}",
        serde_json::to_string(record).expect("runner output serializes as JSON")
    )
    .expect("runner output is written");
    output.flush().expect("runner output is flushed");
}

fn validate_inputs() {
    static VALIDATED: OnceLock<()> = OnceLock::new();
    VALIDATED.get_or_init(|| {
        assert_eq!(sha256_hex(RAW), RAW_SHA256, "fixed CFT raw hash");
        assert_eq!(
            sha256_hex(CFT_VERIFICATION),
            CFT_VERIFICATION_SHA256,
            "fixed CFT verification hash"
        );
        assert_eq!(
            sha256_hex(PAIR_MANIFEST),
            PAIR_MANIFEST_SHA256,
            "fixed pair manifest hash"
        );
        assert_eq!(
            sha256_hex(PAIR_VERIFICATION),
            PAIR_VERIFICATION_SHA256,
            "fixed pair verification hash"
        );

        let cft_verification: Value =
            serde_json::from_slice(CFT_VERIFICATION).expect("CFT verification is valid JSON");
        assert_eq!(cft_verification["status"], "verified-capture");
        assert_eq!(cft_verification["raw"]["sha256"], RAW_SHA256);
        assert_eq!(cft_verification["candidateControlPairs"].as_u64(), Some(20));
        assert_eq!(cft_verification["uniqueScenesCaptured"].as_u64(), Some(40));

        let pair_verification: Value = serde_json::from_slice(PAIR_VERIFICATION)
            .expect("pair manifest verification is valid JSON");
        assert_eq!(pair_verification["status"], "verified");
        assert_eq!(
            pair_verification["manifest"]["sha256"],
            PAIR_MANIFEST_SHA256
        );
        assert_eq!(
            pair_verification["candidateControlPairsValidated"].as_u64(),
            Some(20)
        );
        assert_eq!(
            pair_verification["projectedScenesValidated"].as_u64(),
            Some(40)
        );
        assert_eq!(
            pair_verification["runtimeMismatchIndependentReproduction"],
            false
        );

        let lines = records();
        assert_eq!(
            lines.len(),
            SCENE_COUNT + 1,
            "one metadata and 40 scene records"
        );
        let metadata = &lines[0];
        assert_eq!(metadata["record"], "metadata");
        assert_eq!(
            metadata["schema"],
            "spinon.c11-4.cft-gridset-candidate-pairs/v1"
        );
        assert_eq!(metadata["pairManifest"]["sha256"], PAIR_MANIFEST_SHA256);
        assert_eq!(metadata["fixture"]["sha256"], FIXTURE_SHA256);
        assert_eq!(metadata["selectedPairCount"].as_u64(), Some(20));
        assert_eq!(metadata["selectedSceneCount"].as_u64(), Some(40));

        let manifest = pair_manifest();
        assert_eq!(manifest["status"], "pre-run-input-manifest");
        assert_eq!(manifest["pairs"].as_array().map(Vec::len), Some(20));
        for (pair_ordinal, pair) in manifest["pairs"].as_array().unwrap().iter().enumerate() {
            let control = &pair["control"]["inputProjection"]["projection"]["scene"];
            let candidate = &pair["candidate"]["inputProjection"]["projection"]["scene"];
            let mut control_without_mask = control.clone();
            let mut candidate_without_mask = candidate.clone();
            for scene in [&mut control_without_mask, &mut candidate_without_mask] {
                let object = scene.as_object_mut().expect("pair scene is an object");
                let _ = object.remove("minimumMask");
                let _ = object.remove("autoItems");
            }
            assert_eq!(
                control_without_mask, candidate_without_mask,
                "pair {pair_ordinal}: only minimumMask and autoItems may differ"
            );

            for (role, role_key, offset) in
                [("control", "control", 0), ("candidate", "candidate", 1)]
            {
                let record_index = pair_ordinal * 2 + offset + 1;
                let record = &lines[record_index];
                let expected = &pair[role_key];
                assert_eq!(record["record"], "scene");
                assert_eq!(record["pairOrdinal"].as_u64(), Some(pair_ordinal as u64));
                assert_eq!(record["role"], role);
                assert_eq!(record["oracleIndex"], expected["oracleIndex"]);
                assert_eq!(
                    record["runtimeSessionIndex"],
                    expected["runtimeSessionIndex"]
                );
                assert_eq!(record["runtimeSampleIndex"], expected["runtimeSampleIndex"]);
                assert_eq!(
                    record["inputProjectionSha256"],
                    expected["inputProjection"]["canonicalUtf8Sha256"]
                );
                assert_eq!(
                    record["observed"]["scene"], expected["inputProjection"]["projection"]["scene"],
                    "pair {pair_ordinal} {role}: full scene projection"
                );
            }
        }
    });
}

fn runtime_snapshot(session: &super::super::super::RuntimeSession) -> Value {
    let layout = session.wait_for_layout_snapshot(Duration::from_secs(5));
    let completed = layout.completed.as_ref();
    let diagnostics =
        completed.and_then(|snapshot| snapshot.grid_track_sizing_diagnostics.as_ref());
    let grid_diagnostics = diagnostics.map(|diagnostics| {
        trace::diagnostics_json(
            &diagnostics.revision,
            &diagnostics.traces,
            &diagnostics.intrinsic_measurements,
            &diagnostics.item_inputs,
            &diagnostics.item_text_layouts,
            diagnostics.text_layout_snapshots.len(),
            &diagnostics.item_frames,
        )
    });
    let rows = diagnostics
        .and_then(|diagnostics| {
            diagnostics
                .traces
                .iter()
                .find_map(|trace| trace.row_normalization_trace.as_ref())
        })
        .map(|trace| trace.final_units.clone());
    let frames = completed
        .map(|snapshot| {
            snapshot
                .frames
                .iter()
                .map(|frame| {
                    serde_json::json!({
                        "nodeId": frame.node_id,
                        "frameCssPx": [frame.x, frame.y, frame.width, frame.height]
                    })
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    serde_json::json!({
        "state": format!("{:?}", layout.state),
        "error": format!("{:?}", layout.error),
        "revision": completed.map(|snapshot| format!("{:?}", snapshot.key)),
        "runtimeRowLayoutUnits": rows,
        "gridTrackSizingDiagnostics": grid_diagnostics,
        "layoutFramesByNodeId": frames,
    })
}

fn run_scene(scene_index: usize) {
    validate_inputs();
    let record = &records()[scene_index + 1];
    let observed = &record["observed"];
    let scene = &observed["scene"];
    let role = record["role"].as_str().expect("scene role is recorded");
    let label = format!(
        "CFT current-source scene {} pair {} {role}",
        record["oracleIndex"], record["pairOrdinal"]
    );

    emit(&serde_json::json!({
        "schema": "spinon.c11-4.current-source-scene/v1",
        "phase": "input",
        "sceneOrdinal": scene_index,
        "pairOrdinal": record["pairOrdinal"],
        "role": role,
        "oracleIndex": record["oracleIndex"],
        "runtimeSessionIndex": record["runtimeSessionIndex"],
        "inputProjectionSha256": record["inputProjectionSha256"],
        "scene": scene,
        "expectedRowValuesCssPx": observed["rowValues"],
    }));

    let track_list = scene["trackList"].as_str().expect("track list is a string");
    let source = source_for_six_fit_mixed_minimum_track_list(track_list);
    let (session, initial) = super::super::super::run(&source);
    assert_eq!(
        initial.state,
        crate::session::RuntimeLayoutState::Ready,
        "{label}: current source initializes: {:?}; diagnostics={:?}",
        initial.error,
        initial.diagnostics
    );
    let capture_revision = phase_replay_capture_revision(&initial);
    let before_oracle_assertions =
        spinon_layout::with_c11_phase_replay_capture(capture_revision, || {
            let configured_environment = configure_six_fit_mixed_minimum_scene(&session, observed);
            assert_eq!(
                configured_environment,
                capture_revision.environment(),
                "{label}: configured environment uses the scoped trace revision"
            );
            let layout = session.wait_for_layout_snapshot(Duration::from_secs(5));
            assert_phase_replay_capture_revision(&layout, capture_revision, &label);
            runtime_snapshot(&session)
        });
    emit(&serde_json::json!({
        "schema": "spinon.c11-4.current-source-scene/v1",
        "phase": "runtime-snapshot",
        "sceneOrdinal": scene_index,
        "pairOrdinal": record["pairOrdinal"],
        "role": role,
        "oracleIndex": record["oracleIndex"],
        "inputProjectionSha256": record["inputProjectionSha256"],
        "traceCaptureRevision": format!("{capture_revision:?}"),
        "expectedRowValuesCssPx": observed["rowValues"],
        "runtime": before_oracle_assertions,
    }));
    assert_eq!(
        before_oracle_assertions["state"], "Ready",
        "{label}: RuntimeSession produced a ready current snapshot"
    );

    let result = observe_current(&session, observed, &label);
    let expected_rows = row_values(observed);
    let comparisons = result
        .runtime_row_units
        .iter()
        .zip(expected_rows.iter())
        .enumerate()
        .map(|(row, (actual_units, expected_css_px))| {
            let actual_css_px = *actual_units as f32 / 64.0;
            serde_json::json!({
                "row": row,
                "runtimeLayoutUnits": actual_units,
                "runtimeCssPx": actual_css_px,
                "cftRoundedCssPx": expected_css_px,
                "differenceCssPx": actual_css_px - expected_css_px,
                "withinTolerance": (actual_css_px - expected_css_px).abs() <= ROW_TOLERANCE_CSS_PX,
            })
        })
        .collect::<Vec<_>>();
    let rows_match = comparisons.len() == expected_rows.len()
        && comparisons
            .iter()
            .all(|comparison| comparison["withinTolerance"] == true);
    emit(&serde_json::json!({
        "schema": "spinon.c11-4.current-source-scene/v1",
        "phase": "observer-result",
        "sceneOrdinal": scene_index,
        "pairOrdinal": record["pairOrdinal"],
        "role": role,
        "oracleIndex": record["oracleIndex"],
        "inputProjectionSha256": record["inputProjectionSha256"],
        "runtimeEnvironmentRevision": result.runtime_environment_revision,
        "runtimeLayoutRevision": format!("{:?}", result.runtime_layout_revision),
        "rowComparisons": comparisons,
        "rowsMatch": rows_match,
        "semanticItemFramesCssPx": result.item_frames,
        "semanticPayloadFramesCssPx": result.payload_frames,
    }));
    assert!(
        rows_match,
        "{label}: CFT rounded row values differ by more than {ROW_TOLERANCE_CSS_PX} CSS px"
    );
}

macro_rules! cft_scene_test {
    ($name:ident, $scene_index:literal) => {
        #[test]
        fn $name() {
            run_scene($scene_index);
        }
    };
}

cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_000, 0);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_001, 1);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_002, 2);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_003, 3);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_004, 4);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_005, 5);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_006, 6);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_007, 7);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_008, 8);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_009, 9);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_010, 10);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_011, 11);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_012, 12);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_013, 13);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_014, 14);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_015, 15);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_016, 16);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_017, 17);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_018, 18);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_019, 19);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_020, 20);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_021, 21);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_022, 22);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_023, 23);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_024, 24);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_025, 25);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_026, 26);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_027, 27);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_028, 28);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_029, 29);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_030, 30);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_031, 31);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_032, 32);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_033, 33);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_034, 34);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_035, 35);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_036, 36);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_037, 37);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_038, 38);
cft_scene_test!(cft_four_fit_mixed_minimum_current_source_scene_039, 39);
