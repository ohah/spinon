#!/usr/bin/env python3
"""pass05의 고정 CFT 결과와 Spinon RuntimeSession 출력을 독립 대조한다."""

from __future__ import annotations

import hashlib
import json
import math
import sys
from collections import Counter
from pathlib import Path


ROOT = Path(__file__).resolve().parents[4]
EVIDENCE = ROOT / "spec/internal/evidence/c11-4-four-fit-mixed-total-quantization-2026-12-12"
RAW = ROOT / "spec/internal/evidence/c11-4-blink-gridset-runtime-observation-2026-12-11/cft-40-pair-recapture-pass01/candidate-pairs-pass01.ndjson"
CFT_VERIFICATION = RAW.with_name("verification-pass01.json")
PAIR_MANIFEST = ROOT / "spec/internal/evidence/c11-4-blink-gridset-runtime-trace-contract-2026-12-11/candidate-pair-manifest-pass01.json"
PAIR_VERIFICATION = PAIR_MANIFEST.with_name("candidate-pair-manifest-verification-pass01.json")
BASELINE = ROOT / "spec/internal/evidence/c11-4-blink-gridset-runtime-observation-2026-12-12/current-source-row-trace-pass02/pair-summary-pass02.json"
RUN = EVIDENCE / "cft-candidate-pairs-pass05.stdout.log"
RUN_META = EVIDENCE / "cft-candidate-pairs-pass05.execution.json"
TOLERANCE = 0.01
MARKER = "SPINON_C11_4_CURRENT_SOURCE_SCENE "

PINNED_HASHES = {
    RAW: "dad5d492d804352c15d58952f9744f0df4569b82ba7dd5b358d0aa8a6fb0ed19",
    CFT_VERIFICATION: "8396cde67f248b0de6d79eb65cd4e66771e8578a1b38f302f52ef374866a037a",
    PAIR_MANIFEST: "2b28eeac8862791407e6d04c098cffdac205a061e597cff68d85f3772a84ee02",
    PAIR_VERIFICATION: "378a42c31046969a1c23ec48bdb866be70da474fff6fa473404bff42bfc67b6c",
}


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read_json(path: Path):
    return json.loads(path.read_text())


def assert_close(actual, expected, label, errors):
    if not isinstance(actual, (int, float)) or not isinstance(expected, (int, float)):
        errors.append(f"{label}: 숫자값이 아님 actual={actual!r} expected={expected!r}")
        return None
    difference = float(actual) - float(expected)
    if not math.isfinite(difference) or abs(difference) > TOLERANCE:
        errors.append(
            f"{label}: 허용오차 초과 actual={actual!r} expected={expected!r} difference={difference!r}"
        )
    return abs(difference)


def compare_frame_maps(actual, expected, label, errors):
    if not isinstance(actual, dict) or set(actual) != set(expected):
        errors.append(
            f"{label}: 아이디 집합 불일치 actual={sorted(actual) if isinstance(actual, dict) else actual!r} "
            f"expected={sorted(expected)!r}"
        )
        return 0, None
    count = 0
    maximum = 0.0
    for item_id, expected_frame in expected.items():
        actual_frame = actual[item_id]
        if not isinstance(actual_frame, list) or len(actual_frame) != 4:
            errors.append(f"{label}.{item_id}: 실제 frame이 4개 값이 아님 {actual_frame!r}")
            continue
        if not isinstance(expected_frame, list) or len(expected_frame) != 4:
            errors.append(f"{label}.{item_id}: 기대 frame이 4개 값이 아님 {expected_frame!r}")
            continue
        for axis, (actual_value, expected_value) in enumerate(zip(actual_frame, expected_frame)):
            difference = assert_close(
                actual_value, expected_value, f"{label}.{item_id}[{axis}]", errors
            )
            count += 1
            if difference is not None:
                maximum = max(maximum, difference)
    return count, maximum


def main() -> int:
    errors: list[str] = []
    hashes = {}
    for path, expected in PINNED_HASHES.items():
        actual = sha256(path)
        hashes[str(path.relative_to(ROOT))] = actual
        if actual != expected:
            errors.append(f"고정 입력 hash 불일치: {path.relative_to(ROOT)} {actual} != {expected}")

    raw_records = [json.loads(line) for line in RAW.read_text().splitlines() if line.strip()]
    if len(raw_records) != 41 or raw_records[0].get("record") != "metadata":
        errors.append(f"고정 CFT 원본 레코드 수/metadata 오류: {len(raw_records)}")
        return write_result(errors, hashes, {}, 2)
    scenes = raw_records[1:]
    if len(scenes) != 40:
        errors.append(f"CFT scene 수가 40이 아님: {len(scenes)}")
    role_counts = Counter(scene.get("role") for scene in scenes)
    if role_counts != Counter({"control": 20, "candidate": 20}):
        errors.append(f"고정 CFT control/candidate 수 불일치: {dict(role_counts)}")

    baseline = read_json(BASELINE)
    baseline_pairs = {pair["pairOrdinal"]: pair for pair in baseline.get("pairs", [])}
    if len(baseline_pairs) != 20:
        errors.append(f"고정 control 기준 pair 수가 20이 아님: {len(baseline_pairs)}")

    phase_counts = Counter()
    outputs = {}
    for line_number, line in enumerate(RUN.read_text(errors="replace").splitlines(), start=1):
        if MARKER not in line:
            continue
        payload = line.split(MARKER, 1)[1]
        try:
            record = json.loads(payload)
        except json.JSONDecodeError as error:
            errors.append(f"실행 출력 line {line_number} JSON 오류: {error}")
            continue
        if record.get("schema") != "spinon.c11-4.current-source-scene/v1":
            errors.append(f"line {line_number}: 알 수 없는 출력 schema")
            continue
        scene_ordinal = record.get("sceneOrdinal")
        phase = record.get("phase")
        key = (scene_ordinal, phase)
        phase_counts[phase] += 1
        if key in outputs:
            errors.append(f"중복 출력 record: {key}")
        outputs[key] = record

    expected_phases = {"input", "runtime-snapshot", "observer-result"}
    if set(phase_counts) != expected_phases or any(phase_counts[p] != 40 for p in expected_phases):
        errors.append(f"phase 수 불일치: {dict(phase_counts)}")
    if len(outputs) != 120:
        errors.append(f"고유 phase 출력이 120개가 아님: {len(outputs)}")

    row_count = 0
    frame_count = 0
    max_row_delta = 0.0
    max_frame_delta = 0.0
    control_unchanged = 0
    candidate_pass = 0

    for scene_ordinal, raw_record in enumerate(scenes):
        expected_role = raw_record.get("role")
        expected_pair = raw_record.get("pairOrdinal")
        expected_index = raw_record.get("oracleIndex")
        observed = raw_record["observed"]
        expected_rows = observed["rowValues"]
        expected_items = {item["id"]: item["frame"] for item in observed["items"]}
        expected_payloads = {
            item["id"]: item["payloadFrame"]
            for item in observed["items"]
            if item.get("payloadFrame") is not None
        }

        input_record = outputs.get((scene_ordinal, "input"))
        snapshot = outputs.get((scene_ordinal, "runtime-snapshot"))
        result = outputs.get((scene_ordinal, "observer-result"))
        if not input_record or not snapshot or not result:
            errors.append(f"scene {scene_ordinal}: input/snapshot/result 중 누락")
            continue
        for label, record in (("input", input_record), ("snapshot", snapshot), ("result", result)):
            expected_fields = {
                "sceneOrdinal": scene_ordinal,
                "pairOrdinal": expected_pair,
                "role": expected_role,
                "oracleIndex": expected_index,
                "inputProjectionSha256": raw_record.get("inputProjectionSha256"),
            }
            for field, expected_value in expected_fields.items():
                if record.get(field) != expected_value:
                    errors.append(
                        f"scene {scene_ordinal} {label}: {field} 불일치 "
                        f"actual={record.get(field)!r} expected={expected_value!r}"
                    )
        if input_record.get("scene") != observed.get("scene"):
            errors.append(f"scene {scene_ordinal}: 실행 입력 scene이 고정 CFT 입력과 다름")
        if input_record.get("expectedRowValuesCssPx") != expected_rows:
            errors.append(f"scene {scene_ordinal}: 실행 oracle row가 고정 CFT row와 다름")

        runtime = snapshot.get("runtime", {})
        if runtime.get("state") != "Ready":
            errors.append(f"scene {scene_ordinal}: RuntimeSession 상태가 Ready가 아님")
        actual_units = runtime.get("runtimeRowLayoutUnits")
        comparisons = result.get("rowComparisons")
        if not isinstance(actual_units, list) or not isinstance(comparisons, list):
            errors.append(f"scene {scene_ordinal}: row 결과 형식 오류")
            continue
        if len(actual_units) != len(expected_rows) or len(comparisons) != len(expected_rows):
            errors.append(
                f"scene {scene_ordinal}: row 수 불일치 runtime={len(actual_units)} "
                f"comparison={len(comparisons)} CFT={len(expected_rows)}"
            )
            continue
        for row, (units, expected_px, comparison) in enumerate(
            zip(actual_units, expected_rows, comparisons)
        ):
            if comparison.get("row") != row or comparison.get("runtimeLayoutUnits") != units:
                errors.append(f"scene {scene_ordinal} row {row}: snapshot/result 값 불일치")
            actual_px = units / 64.0
            delta = assert_close(actual_px, expected_px, f"scene {scene_ordinal} row {row}", errors)
            row_count += 1
            if delta is not None:
                max_row_delta = max(max_row_delta, delta)
        if result.get("rowsMatch") is not True:
            errors.append(f"scene {scene_ordinal}: Rust row assertion 결과 false")

        item_frames, item_delta = compare_frame_maps(
            result.get("semanticItemFramesCssPx"), expected_items,
            f"scene {scene_ordinal} item frame", errors
        )
        frame_count += item_frames
        if item_delta is not None:
            max_frame_delta = max(max_frame_delta, item_delta)
        payload_frames, payload_delta = compare_frame_maps(
            result.get("semanticPayloadFramesCssPx"), expected_payloads,
            f"scene {scene_ordinal} payload frame", errors
        )
        frame_count += payload_frames
        if payload_delta is not None:
            max_frame_delta = max(max_frame_delta, payload_delta)

        if expected_role == "control":
            old_pair = baseline_pairs.get(expected_pair)
            if not old_pair:
                errors.append(f"control pair {expected_pair}: 이전 기준 누락")
            elif actual_units != old_pair.get("controlRows"):
                errors.append(
                    f"control pair {expected_pair}: 이전 Rust row 기준과 달라짐 "
                    f"actual={actual_units} baseline={old_pair.get('controlRows')}"
                )
            else:
                control_unchanged += 1
        elif expected_role == "candidate":
            candidate_pass += 1
        else:
            errors.append(f"scene {scene_ordinal}: 알 수 없는 role {expected_role!r}")

    run_meta = read_json(RUN_META)
    status = {
        "schema": "spinon.c11-4.independent-cft-total-quantization-verification/v3",
        "plan": "plan/c11-4-four-fit-auto-row-residual-tie-break.md",
        "run": str(RUN.relative_to(ROOT)),
        "runSha256": sha256(RUN),
        "runMeta": str(RUN_META.relative_to(ROOT)),
        "runMetaSha256": sha256(RUN_META),
        "runExitCode": run_meta.get("verifiedExitCode"),
        "recordedStdoutSha256": run_meta.get("stdoutSha256"),
        "recordedStderrSha256": run_meta.get("stderrSha256"),
        "inputHashes": hashes,
        "cftSceneCount": len(scenes),
        "phaseCounts": dict(phase_counts),
        "uniquePhaseOutputs": len(outputs),
        "rowComparisons": row_count,
        "maxRowAbsoluteDifferenceCssPx": max_row_delta,
        "itemAndPayloadFrameCoordinates": frame_count,
        "maxFrameAbsoluteDifferenceCssPx": max_frame_delta,
        "controlsMatchingPriorRustRows": control_unchanged,
        "candidateScenesChecked": candidate_pass,
        "toleranceCssPx": TOLERANCE,
        "sourceHashes": {
            "rounding.rs": sha256(ROOT / "crates/spinon-layout/src/grid/root_html_fit_content_auto_rows/repeated_text/track_trace/rounding.rs"),
            "layout_unit_total.rs": sha256(ROOT / "crates/spinon-layout/src/grid/root_html_fit_content_auto_rows/repeated_text/track_trace/rounding/layout_unit_total.rs"),
            "remediation_tests.rs": sha256(ROOT / "crates/spinon-layout/src/grid/root_html_fit_content_auto_rows/repeated_text/track_trace/rounding/remediation_tests.rs"),
            "cft_candidate_pairs.rs": sha256(ROOT / "crates/spinon-runtime/src/session/tests/root_html_grid_fit_content_auto_rows/repeated_text_span/four_fit_mixed_auto_minimum/cft_candidate_pairs.rs"),
        },
        "cargoTestCommand": run_meta.get("argv"),
        "errors": errors,
        "passed": not errors and run_meta.get("verifiedExitCode") == 0,
    }
    output_path = EVIDENCE / "independent-cft-total-quantization-pass05.json"
    output_path.write_text(json.dumps(status, ensure_ascii=False, indent=2) + "\n")
    print(json.dumps(status, ensure_ascii=False, indent=2))
    return 0 if status["passed"] else 1


def write_result(errors, hashes, phase_counts, code):
    result = {"passed": False, "errors": errors, "inputHashes": hashes, "phaseCounts": dict(phase_counts)}
    print(json.dumps(result, ensure_ascii=False, indent=2))
    return code


if __name__ == "__main__":
    sys.exit(main())
