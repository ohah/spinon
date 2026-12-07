use flate2::read::GzDecoder;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::sync::OnceLock;

#[path = "chunks.rs"]
mod chunks;

pub(super) fn runtime_rows(session: &super::super::super::RuntimeSession, label: &str) -> Vec<f32> {
    chunks::runtime_rows(session, label)
}

const OBSERVATIONS: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../spec/internal/evidence/c11-4-root-html-repeated-text-row-span-two-fit-mixed-auto-minimum-precomparison-2026-11-14/chrome-observation.ndjson.gz"
));
const CAPTURE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../spec/internal/evidence/c11-4-root-html-repeated-text-row-span-two-fit-mixed-auto-minimum-precomparison-2026-11-14/capture.json"
));
const SCREENSHOT_CORRECTION: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../spec/internal/evidence/c11-4-root-html-repeated-text-row-span-two-fit-mixed-auto-minimum-precomparison-2026-11-14/overflow-screenshot-correction.json"
));
const CAPTURE_FIXTURE: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c11/root-html-grid-repeated-text-row-span-two-fit-mixed-auto-minimum-precomparison.html"
));
const CAPTURE_COLLECTOR: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../spec/internal/evidence/c11-4-root-html-repeated-text-row-span-two-fit-mixed-auto-minimum-precomparison-2026-11-14/capture-chrome.mjs"
));
const ORIGINAL_OVERFLOW_SCREENSHOT: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../spec/internal/evidence/c11-4-root-html-repeated-text-row-span-two-fit-mixed-auto-minimum-precomparison-2026-11-14/chrome157-two-fit-mixed-overflow-sample.png"
));
const CORRECTED_OVERFLOW_SCREENSHOT: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../spec/internal/evidence/c11-4-root-html-repeated-text-row-span-two-fit-mixed-auto-minimum-precomparison-2026-11-14/chrome157-two-fit-mixed-overflow-scene-86112.png"
));
const OBSERVATION_SHA256: &str = "c128e3f56f27a23c1e6f08f0f07cc7c33f5ebb53a35c49deb97e582136044fe2";
const CAPTURE_FIXTURE_SHA256: &str =
    "e85e475a36fcc518955b0a81e88ed258b6d6e101cc8a4590f0546235ef9847c8";
const CAPTURE_COLLECTOR_SHA256: &str =
    "7694a6850f14c79710f54be984c80e02074febe3d9affe5de7742291984dd17a";
const ORIGINAL_OVERFLOW_SCREENSHOT_SHA256: &str =
    "53829254186a7162de4c8d5c5e6c65bd6d13598cf1a064a9aad6c1cbd6a32ee3";
const CORRECTED_OVERFLOW_SCREENSHOT_SHA256: &str =
    "8c76678875da46ddebc72ffeeb4aa3e12039a98a32921febfacd63f8e2bcd5c8";
const CAPTURE_BROWSER_USER_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) HeadlessChrome/157.0.0.0 Safari/537.36";
const SCENE_COUNT: usize = 92_160;
// 늘어난 auto 행이 인접한 내재 크기 행의 합산 반올림을 흡수하면 원시 Taffy f32 트랙
// 기준 크기가 Blink의 트랙별 LayoutUnit 기여값과 1 unit 이상 다를 수 있다. 덮는 span 합과
// 최종 item frame은 별도로 비교하며, 허용치는 각각 1/64px와 0.01px로 유지한다.
pub(super) const RAW_TRACE_TOLERANCE: f32 = 1.0 / 32.0 + 0.001;

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub(super) fn records() -> &'static [Value] {
    static RECORDS: OnceLock<Vec<Value>> = OnceLock::new();
    RECORDS.get_or_init(|| {
        assert_eq!(
            sha256_hex(OBSERVATIONS),
            OBSERVATION_SHA256,
            "RuntimeSession matrix reads the exact compressed Chrome 157 oracle"
        );
        assert_eq!(sha256_hex(CAPTURE_FIXTURE), CAPTURE_FIXTURE_SHA256);
        assert_eq!(sha256_hex(CAPTURE_COLLECTOR), CAPTURE_COLLECTOR_SHA256);
        assert_eq!(
            sha256_hex(ORIGINAL_OVERFLOW_SCREENSHOT),
            ORIGINAL_OVERFLOW_SCREENSHOT_SHA256
        );
        assert_eq!(
            sha256_hex(CORRECTED_OVERFLOW_SCREENSHOT),
            CORRECTED_OVERFLOW_SCREENSHOT_SHA256
        );
        let capture: Value =
            serde_json::from_str(CAPTURE).expect("Chrome capture metadata is JSON");
        let correction: Value = serde_json::from_str(SCREENSHOT_CORRECTION)
            .expect("visible-overflow screenshot correction is JSON");
        assert_eq!(
            capture["schema"],
            "spinon.c11-4.root-html-row-span-two-fit-mixed.capture/v1"
        );
        assert_eq!(capture["browserUserAgent"], CAPTURE_BROWSER_USER_AGENT);
        assert_eq!(capture["devicePixelRatio"].as_f64(), Some(1.0));
        assert_eq!(capture["viewport"], serde_json::json!([1280, 900]));
        assert_eq!(capture["sceneCount"].as_u64(), Some(SCENE_COUNT as u64));
        assert_eq!(capture["batchSize"].as_u64(), Some(240));
        assert_eq!(
            capture["fixture"]["path"],
            "tests/fixtures/css/c11/root-html-grid-repeated-text-row-span-two-fit-mixed-auto-minimum-precomparison.html"
        );
        assert_eq!(capture["fixture"]["sha256"], CAPTURE_FIXTURE_SHA256);
        assert_eq!(
            capture["collector"]["path"],
            "spec/internal/evidence/c11-4-root-html-repeated-text-row-span-two-fit-mixed-auto-minimum-precomparison-2026-11-14/capture-chrome.mjs"
        );
        assert_eq!(capture["collector"]["sha256"], CAPTURE_COLLECTOR_SHA256);
        assert_eq!(capture["observation"]["path"], "chrome-observation.ndjson.gz");
        assert_eq!(capture["observation"]["sha256"], OBSERVATION_SHA256);
        assert_eq!(capture["visibleOverflowControlScene"].as_u64(), Some(73_824));
        assert_eq!(
            capture["visibleOverflowScreenshot"],
            "chrome157-two-fit-mixed-overflow-sample.png"
        );
        assert_eq!(
            capture["screenshots"]["visibleOverflow"]["path"],
            capture["visibleOverflowScreenshot"]
        );
        assert_eq!(
            capture["screenshots"]["visibleOverflow"]["sha256"],
            ORIGINAL_OVERFLOW_SCREENSHOT_SHA256
        );
        assert_eq!(
            correction["schema"],
            "spinon.c11-4.root-html-row-span-two-fit-mixed.overflow-screenshot-correction/v1"
        );
        assert_eq!(
            correction["sceneIndex"].as_u64(),
            Some(86_112)
        );
        assert_eq!(
            correction["scene"]["fitPositions"],
            serde_json::json!([5, 6])
        );
        assert_eq!(
            correction["scene"]["fitCaps"],
            serde_json::json!(["0px", "0%"])
        );
        assert_eq!(
            correction["scene"]["minimumMask"].as_u64(),
            Some(0)
        );
        assert_eq!(
            correction["gridFrameCssPx"],
            serde_json::json!([0, 0, 40, 220])
        );
        assert_eq!(
            correction["overflowPayloadFrameCssPx"],
            serde_json::json!([0, 220, 40, 30])
        );
        assert_eq!(
            correction["lastTextLineBottomCssPx"].as_f64(),
            Some(250.0)
        );
        assert_eq!(
            correction["screenshot"]["path"],
            "chrome157-two-fit-mixed-overflow-scene-86112.png"
        );
        assert_eq!(
            correction["screenshot"]["sha256"],
            CORRECTED_OVERFLOW_SCREENSHOT_SHA256
        );
        assert_eq!(
            correction["supersededScreenshot"]["selectedSceneIndex"].as_u64(),
            Some(73_824)
        );
        assert_eq!(correction["supersededScreenshot"]["retained"], false);
        assert_eq!(
            correction["supersededScreenshot"]["sha256"],
            ORIGINAL_OVERFLOW_SCREENSHOT_SHA256
        );

        let mut decoder = GzDecoder::new(OBSERVATIONS);
        let mut contents = String::new();
        decoder
            .read_to_string(&mut contents)
            .expect("two-fit mixed Chrome observations decompress as UTF-8");
        let records = contents
            .lines()
            .enumerate()
            .map(|(index, line)| {
                let record: Value =
                    serde_json::from_str(line).expect("Chrome scene observation is JSON");
                assert_eq!(record["index"].as_u64(), Some(index as u64));
                record
            })
            .collect::<Vec<_>>();
        assert_eq!(records.len(), SCENE_COUNT);
        records
    })
}

pub(super) fn batches() -> &'static BTreeMap<String, Vec<&'static Value>> {
    static BATCHES: OnceLock<BTreeMap<String, Vec<&'static Value>>> = OnceLock::new();
    BATCHES.get_or_init(|| {
        let mut batches = BTreeMap::<String, Vec<&'static Value>>::new();
        for record in records() {
            let track_list = record["scene"]["trackList"]
                .as_str()
                .expect("scene track list is a string")
                .to_owned();
            batches.entry(track_list).or_default().push(record);
        }
        batches
    })
}

#[path = "matrix/scene.rs"]
mod scene;
pub(super) use scene::{
    assert_css_text_line_geometry, encoded_minimum_mask, topology_item_ids, validate_record,
    with_auto_items_for_existing_observer,
};

#[test]
fn parsed_root_html_two_fit_mixed_minimum_oracle_metadata_covers_all_92160_scenes() {
    let batches = batches();
    assert_eq!(batches.len(), 480, "all two-fit track lists are present");
    assert_eq!(records().len(), SCENE_COUNT);
    let mut fit_positions = BTreeSet::new();
    let mut cap_assignments = BTreeSet::new();
    let mut tails = BTreeSet::new();
    let mut alignments = BTreeSet::new();
    let mut topologies = BTreeSet::new();
    let mut masks_by_topology = BTreeMap::<String, BTreeSet<usize>>::new();
    let mut automatic_minimum_occurrences = 0;
    let mut uniform_scenes = 0;
    let mut payload_overflow_scenes = 0;
    let mut line_overflow_scenes = 0;

    for (track_list, scenes) in batches {
        assert_eq!(
            scenes.len(),
            192,
            "{track_list}: complete mask/order/alignment set"
        );
        for record in scenes {
            let scene = &record["scene"];
            let (item_count, payload_overflow, line_overflow) = validate_record(record);
            let topology = scene["topology"].as_str().unwrap().to_owned();
            let mask = encoded_minimum_mask(scene);
            masks_by_topology
                .entry(topology.clone())
                .or_default()
                .insert(mask);
            fit_positions.insert(scene["fitPositions"].to_string());
            cap_assignments.insert(scene["fitCaps"].to_string());
            tails.insert(scene["tail"].to_string());
            alignments.insert(scene["alignContent"].as_str().unwrap().to_owned());
            topologies.insert(topology);
            automatic_minimum_occurrences += scene["autoItemIds"].as_array().unwrap().len();
            if mask == 0 || mask == (1 << item_count) - 1 {
                uniform_scenes += 1;
            }
            payload_overflow_scenes += usize::from(payload_overflow);
            line_overflow_scenes += usize::from(line_overflow);
        }
    }

    assert_eq!(fit_positions.len(), 15);
    assert_eq!(cap_assignments.len(), 8);
    assert_eq!(tails.len(), 4);
    assert_eq!(
        alignments,
        BTreeSet::from(["start".into(), "stretch".into()])
    );
    assert_eq!(
        topologies,
        BTreeSet::from([
            "span2Six-forward".into(),
            "span2Six-reverse".into(),
            "span2Span3Six-forward".into(),
            "span2Span3Six-reverse".into(),
        ])
    );
    for (topology, masks) in masks_by_topology {
        let expected_masks = if topology.starts_with("span2Six-") {
            32
        } else {
            16
        };
        assert_eq!(
            masks.len(),
            expected_masks,
            "{topology}: every semantic mask"
        );
        assert_eq!(masks.first().copied(), Some(0));
        assert_eq!(masks.last().copied(), Some(expected_masks - 1));
    }
    assert_eq!(uniform_scenes, 7_680, "all-zero and all-auto endpoints");
    assert_eq!(automatic_minimum_occurrences, 215_040);
    assert_eq!(
        payload_overflow_scenes, 320,
        "visible text payload overflow control"
    );
    assert_eq!(
        line_overflow_scenes, 320,
        "visible text line overflow control"
    );
}

#[test]
fn parsed_root_html_two_fit_mixed_minimum_scene_adapter_preserves_semantic_mask_ids() {
    let record = records()
        .iter()
        .find(|record| {
            record["scene"]["topology"] == "span2Six-reverse" && record["scene"]["minimumMask"] == 5
        })
        .expect("oracle includes reverse mixed-mask scene");
    let mut misowned = record["scene"].clone();
    misowned["autoItemIds"] = serde_json::json!(["B", "C"]);
    let failure = std::panic::catch_unwind(|| encoded_minimum_mask(&misowned));
    assert!(
        failure.is_err(),
        "reordered mask ownership is rejected by the fixture"
    );
}
