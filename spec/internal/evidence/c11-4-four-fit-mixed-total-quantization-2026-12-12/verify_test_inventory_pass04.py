#!/usr/bin/env python3
"""feature-on RuntimeSession test binary의 pass04 test graph를 확인한다."""

from __future__ import annotations

import hashlib
import json
import subprocess
from pathlib import Path


ROOT = Path(__file__).resolve().parents[4]
EVIDENCE = Path(__file__).resolve().parent
BUILD_RECORD = EVIDENCE / "feature-on-no-run-pass04.execution.json"
OUTPUT = EVIDENCE / "feature-test-inventory-pass04.json"
EXPECTED_EXACT = {
    "parsed_root_html_four_fit_mixed_scene_36929_runtime_rows_match_chrome",
    "parsed_root_html_four_fit_mixed_minimum_metadata_covers_balanced_3840_scene_sample",
    "parsed_root_html_four_fit_mixed_minimum_matrix_chunk_matches_chrome",
    "parsed_root_html_four_fit_mixed_minimum_rejects_control_and_invalid_item_then_recovers",
    "parsed_root_html_one_fit_row_span_auto_minimum_matches_all_2880_chrome_pairs",
    "parsed_root_html_three_fit_mixed_minimum_matches_6912_chrome_scenes",
    "parsed_root_html_five_fit_mixed_minimum_auto_tail_stretch_reconciles_rounding_residual",
}


def main() -> int:
    build = json.loads(BUILD_RECORD.read_text())
    binary = build.get("runtimeTestBinary")
    errors = []
    if not build.get("passed") or not binary:
        errors.append("feature-on Rust test binary 증거가 없거나 실패했다")
        return write_result(errors)
    binary_path = ROOT / binary["path"]
    before_hash = hashlib.sha256(binary_path.read_bytes()).hexdigest()
    if before_hash != binary["sha256"]:
        errors.append(f"test binary hash 변경: {before_hash} != {binary['sha256']}")
    result = subprocess.run([str(binary_path), "--list"], cwd=ROOT, capture_output=True, text=True)
    (EVIDENCE / "feature-test-inventory-pass04.stdout.log").write_text(result.stdout)
    (EVIDENCE / "feature-test-inventory-pass04.stderr.log").write_text(result.stderr)
    names = sorted(
        line.split(": test", 1)[0].split("::")[-1]
        for line in result.stdout.splitlines()
        if line.rstrip().endswith(": test")
    )
    exact_counts = {name: names.count(name) for name in sorted(EXPECTED_EXACT)}
    for name, count in exact_counts.items():
        if count != 1:
            errors.append(f"필수 test 함수 {name} 등록 수가 1이 아님: {count}")
    chunk_names = [
        f"parsed_root_html_four_fit_mixed_minimum_matrix_full_chunk_{index:02d}_matches_chrome"
        for index in range(1, 13)
    ]
    chunk_counts = {name: names.count(name) for name in chunk_names}
    for name, count in chunk_counts.items():
        if count != 1:
            errors.append(f"full oracle chunk {name} 등록 수가 1이 아님: {count}")
    after_hash = hashlib.sha256(binary_path.read_bytes()).hexdigest()
    status = {
        "schema": "spinon.c11-4.fixture-test-inventory/v1",
        "binaryPath": binary["path"],
        "binarySha256BeforeList": before_hash,
        "binarySha256AfterList": after_hash,
        "listExitCode": result.returncode,
        "stdoutSha256": hashlib.sha256(result.stdout.encode()).hexdigest(),
        "stderrSha256": hashlib.sha256(result.stderr.encode()).hexdigest(),
        "listedTestCount": len(names),
        "requiredExactTestCounts": exact_counts,
        "fullMatrixChunkTestCounts": chunk_counts,
        "errors": errors,
        "passed": not errors and result.returncode == 0 and before_hash == after_hash,
    }
    OUTPUT.write_text(json.dumps(status, ensure_ascii=False, indent=2) + "\n")
    print(json.dumps(status, ensure_ascii=False, indent=2))
    return 0 if status["passed"] else 1


def write_result(errors):
    status = {"passed": False, "errors": errors}
    OUTPUT.write_text(json.dumps(status, ensure_ascii=False, indent=2) + "\n")
    print(json.dumps(status, ensure_ascii=False, indent=2))
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
