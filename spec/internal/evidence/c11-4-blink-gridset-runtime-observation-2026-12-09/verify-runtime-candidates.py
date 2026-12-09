#!/usr/bin/env python3
"""검증된 Chrome 기준선과 pass01 mismatch 후보 JSON의 일관성을 확인한다.

이 도구는 보존된 일회성 RuntimeSession 진단 실행을 재실행하지 않는다.
실제 값은 후보 JSON의 관측 기록으로만 확인하며, 이 도구는 Chrome 기대값,
scene 대응, 차이 산술, 입력 hash를 독립적으로 검증한다.
"""

from __future__ import annotations

import gzip
import hashlib
import json
from pathlib import Path


HERE = Path(__file__).resolve().parent
ORACLE = HERE / "chrome157-four-fit-mixed-observation.ndjson.gz"
SAMPLE = HERE / "runtime-matrix-3840.ndjson.gz"
CANDIDATES = HERE / "runtime-candidate-diff-pass01.json"
TEST_SOURCE = (
    HERE.parents[3]
    / "crates/spinon-runtime/src/session/tests/root_html_grid_fit_content_auto_rows"
    / "repeated_text_span/four_fit_mixed_auto_minimum/matrix.rs"
)
OUTPUT = HERE / "runtime-candidate-verification-pass01.json"

ORACLE_SHA256 = "b9a575b1ab672942f2a1e0a42e4dff69a377473d4deecb9c434d4b0af8b4d068"
SAMPLE_SHA256 = "d449a24e62e7495aea2ecc5fe169dd0af547991872b177c1336d37d452ae410c"
TEST_SOURCE_SHA256 = "5144312c8b703748d3a5181f0b022cb911d112b6313f1c27e9e5dc27ceeaf35c"


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def load_gzip_jsonl(path: Path) -> list[dict[str, object]]:
    with gzip.open(path, "rt", encoding="utf-8") as stream:
        return [json.loads(line) for line in stream]


def require(condition: bool, message: str) -> None:
    if not condition:
        raise SystemExit(message)


def main() -> None:
    actual_hashes = {
        "oracleSha256": sha256(ORACLE),
        "runtimeSampleSha256": sha256(SAMPLE),
        "testSourceSha256": sha256(TEST_SOURCE),
    }
    require(actual_hashes["oracleSha256"] == ORACLE_SHA256, "Chrome oracle hash mismatch")
    require(actual_hashes["runtimeSampleSha256"] == SAMPLE_SHA256, "Runtime sample hash mismatch")
    require(actual_hashes["testSourceSha256"] == TEST_SOURCE_SHA256, "Runtime test source hash mismatch")

    oracle_records = load_gzip_jsonl(ORACLE)
    sample_records = load_gzip_jsonl(SAMPLE)
    require(len(oracle_records) == 138_241, "Chrome oracle line count mismatch")
    require(oracle_records[0].get("record") == "metadata", "Chrome metadata is absent")
    oracle_scenes = {row["index"]: row for row in oracle_records[1:]}
    require(len(oracle_scenes) == 138_240, "Chrome scene count mismatch")

    require(len(sample_records) == 3_841, "Runtime sample line count mismatch")
    sample_metadata, sample_scenes = sample_records[0], sample_records[1:]
    require(sample_metadata.get("record") == "metadata", "Runtime sample metadata is absent")
    require(sample_metadata.get("sceneCount") == 3_840, "Runtime sample metadata count mismatch")
    require(sample_metadata.get("fullOracleSha256") == ORACLE_SHA256, "Runtime sample oracle binding mismatch")
    sample_by_index: dict[int, dict[str, object]] = {}
    for sample_index, row in enumerate(sample_scenes):
        require(row.get("sampleIndex") == sample_index, f"sample order mismatch at {sample_index}")
        oracle_index = row.get("index")
        require(oracle_index in oracle_scenes, f"sample oracle scene missing: {oracle_index}")
        require(row == {**oracle_scenes[oracle_index], "sampleIndex": sample_index}, f"sample scene differs from oracle: {sample_index}")
        sample_by_index[sample_index] = row

    data = json.loads(CANDIDATES.read_text(encoding="utf-8"))
    baseline = data["baseline"]
    require(baseline.get("runtimeSampleSha256") == SAMPLE_SHA256, "candidate sample hash binding mismatch")
    require(baseline.get("fullOracleSha256") == ORACLE_SHA256, "candidate oracle hash binding mismatch")
    comparison = data["runtimeComparison"]
    candidates = comparison["mismatches"]
    require(len(candidates) == 20, "candidate count mismatch")
    require(comparison["temporaryDiagnostic"].get("rawStdoutRedirectedToFile") is False, "raw output retention state changed")

    seen_sample_indices: set[int] = set()
    deltas: dict[str, int] = {"1": 0, "-1": 0}
    for candidate in candidates:
        sample_index = candidate["sampleIndex"]
        scene_index = candidate["sceneIndex"]
        require(sample_index not in seen_sample_indices, f"duplicate sample candidate: {sample_index}")
        seen_sample_indices.add(sample_index)
        sample = sample_by_index.get(sample_index)
        oracle = oracle_scenes.get(scene_index)
        require(sample is not None and oracle is not None, f"candidate scene missing: {sample_index}/{scene_index}")
        require(sample["index"] == scene_index, f"sample/oracle scene mapping mismatch: {sample_index}")
        require(sample["scene"] == oracle["scene"], f"candidate scene metadata mismatch: {sample_index}")
        scene = oracle["scene"]
        for field in ("trackList", "topology", "minimumMask", "autoItems", "alignContent", "fitPositions", "fitCaps", "tail"):
            require(candidate[field] == scene[field], f"candidate {field} mismatch at {sample_index}")
        require(candidate["chromeRowsCssPx"] == oracle["rowValues"], f"Chrome rows mismatch at {sample_index}")
        item_id = candidate["item"]
        expected_item = next((item for item in oracle["items"] if item["id"] == item_id), None)
        require(expected_item is not None, f"candidate item absent from Chrome scene: {sample_index}/{item_id}")
        require(candidate["chromeItemFrame"] == expected_item["frame"], f"Chrome frame mismatch at {sample_index}/{item_id}")
        component = candidate["componentIndex"]
        require(candidate["component"] in ("x", "y", "width", "height"), f"unknown frame component: {sample_index}")
        require(component in range(4), f"invalid component index: {sample_index}")
        require(candidate["chromeExpectedCssPx"] == expected_item["frame"][component], f"Chrome expected component mismatch: {sample_index}")
        actual = candidate["actualCssPx"]
        expected = candidate["chromeExpectedCssPx"]
        delta = candidate["deltaCssPx"]
        lu = candidate["deltaLayoutUnits"]
        require(abs((actual - expected) - delta) < 1e-12, f"candidate delta arithmetic mismatch: {sample_index}")
        require(abs(delta * 64 - lu) < 1e-12 and lu in (-1, 1), f"candidate LayoutUnit mismatch: {sample_index}")
        deltas[str(lu)] += 1

    require(deltas == {"1": 14, "-1": 6}, f"delta distribution mismatch: {deltas}")
    result = {
        "schema": "spinon.c11-4.blink-gridset-runtime-candidate-verification/v1",
        "status": "candidate-artifact-consistency-verified",
        **actual_hashes,
        "oracleScenes": len(oracle_scenes),
        "runtimeInputSampleScenes": len(sample_scenes),
        "candidateRecordsValidated": len(candidates),
        "candidateDeltaLayoutUnits": deltas,
        "rawRuntimeDiagnosticOutputPreserved": False,
        "runtimeMismatchIndependentReproduction": False,
        "interpretation": "Chrome expected geometry, scene mapping, hashes and candidate arithmetic are valid. This check does not rerun RuntimeSession or independently reproduce the recorded actual values.",
    }
    OUTPUT.write_text(json.dumps(result, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(result, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
