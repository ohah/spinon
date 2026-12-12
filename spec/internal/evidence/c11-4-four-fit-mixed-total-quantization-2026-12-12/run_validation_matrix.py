#!/usr/bin/env python3
"""계획에 고정한 Rust 회귀 gate를 순서대로 실행하고 원시 로그를 보존한다."""

from __future__ import annotations

import hashlib
import json
import subprocess
import time
from pathlib import Path


ROOT = Path(__file__).resolve().parents[4]
EVIDENCE = Path(__file__).resolve().parent
COMMANDS = [
    (
        "four-fit-sample-metadata",
        ["cargo", "test", "--locked", "--offline", "-p", "spinon-runtime", "--features", "c11-4-grid-track-sizing-fixture-test", "parsed_root_html_four_fit_mixed_minimum_metadata_covers_balanced_3840_scene_sample", "--", "--test-threads=1"],
        1,
    ),
    (
        "four-fit-sample-3840",
        ["cargo", "test", "--locked", "--offline", "-p", "spinon-runtime", "--features", "c11-4-grid-track-sizing-fixture-test", "parsed_root_html_four_fit_mixed_minimum_matrix_chunk_matches_chrome", "--", "--test-threads=1"],
        1,
    ),
    (
        "four-fit-known-scene-36929",
        ["cargo", "test", "--locked", "--offline", "-p", "spinon-runtime", "--features", "c11-4-grid-track-sizing-fixture-test", "parsed_root_html_four_fit_mixed_scene_36929_runtime_rows_match_chrome", "--", "--test-threads=1"],
        1,
    ),
    (
        "four-fit-rejection-recovery",
        ["cargo", "test", "--locked", "--offline", "-p", "spinon-runtime", "--features", "c11-4-grid-track-sizing-fixture-test", "parsed_root_html_four_fit_mixed_minimum_rejects_control_and_invalid_item_then_recovers", "--", "--test-threads=1"],
        1,
    ),
    (
        "four-fit-full-12-chunks",
        ["cargo", "test", "--locked", "--offline", "-p", "spinon-runtime", "--features", "c11-4-grid-track-sizing-fixture-test", "parsed_root_html_four_fit_mixed_minimum_matrix_full_chunk_", "--", "--test-threads=1"],
        12,
    ),
    (
        "adjacent-one-fit-120960",
        ["cargo", "test", "--locked", "--offline", "-p", "spinon-runtime", "--features", "c11-4-grid-track-sizing-fixture-test", "parsed_root_html_one_fit_row_span_itemwise_mixed_minimum_matches_all_120960_chrome_scenes", "--", "--test-threads=1"],
        1,
    ),
    (
        "adjacent-three-fit-6912",
        ["cargo", "test", "--locked", "--offline", "-p", "spinon-runtime", "--features", "c11-4-grid-track-sizing-fixture-test", "parsed_root_html_three_fit_mixed_minimum_matches_6912_chrome_scenes", "--", "--test-threads=1"],
        1,
    ),
    (
        "adjacent-five-fit-residual",
        ["cargo", "test", "--locked", "--offline", "-p", "spinon-runtime", "--features", "c11-4-grid-track-sizing-fixture-test", "parsed_root_html_five_fit_mixed_minimum_auto_tail_stretch_reconciles_rounding_residual", "--", "--test-threads=1"],
        1,
    ),
]


def digest(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def main() -> int:
    summaries = []
    failures = 0
    for name, argv, expected_tests in COMMANDS:
        started = time.monotonic()
        result = subprocess.run(argv, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        elapsed = time.monotonic() - started
        test_results = []
        executed_test_names = []
        for line in result.stdout.decode("utf-8", errors="replace").splitlines():
            stripped = line.strip()
            if stripped.startswith("test ") and stripped.endswith(" ... ok"):
                executed_test_names.append(stripped[5 : -len(" ... ok")].split("::")[-1])
            if line.startswith("test result:"):
                import re
                match = re.search(r"test result: ok\. (\d+) passed; (\d+) failed", line)
                if match:
                    test_results.append({"passed": int(match.group(1)), "failed": int(match.group(2))})
                else:
                    test_results.append({"summary": line})
        observed_tests = sum(item.get("passed", 0) for item in test_results)
        observed_failures = sum(item.get("failed", 0) for item in test_results)
        test_filter = next(arg for arg in argv if arg.startswith("parsed_root_html_"))
        verified_exit = result.returncode
        if (
            observed_tests != expected_tests
            or observed_failures
            or len(executed_test_names) != expected_tests
            or any(not name.startswith(test_filter) for name in executed_test_names)
        ):
            verified_exit = verified_exit or 1
        stdout_path = EVIDENCE / f"{name}-pass02.stdout.log"
        stderr_path = EVIDENCE / f"{name}-pass02.stderr.log"
        stdout_path.write_bytes(result.stdout)
        stderr_path.write_bytes(result.stderr)
        record = {
            "name": name,
            "cwd": str(ROOT),
            "argv": argv,
            "cargoExitCode": result.returncode,
            "verifiedExitCode": verified_exit,
            "expectedPassedTests": expected_tests,
            "observedTestResults": test_results,
            "observedPassedTests": observed_tests,
            "observedFailedTests": observed_failures,
            "executedTestNames": executed_test_names,
            "elapsedSeconds": round(elapsed, 3),
            "stdout": str(stdout_path.relative_to(ROOT)),
            "stdoutBytes": len(result.stdout),
            "stdoutSha256": digest(result.stdout),
            "stderr": str(stderr_path.relative_to(ROOT)),
            "stderrBytes": len(result.stderr),
            "stderrSha256": digest(result.stderr),
        }
        metadata_path = EVIDENCE / f"{name}-pass02.execution.json"
        metadata_path.write_text(json.dumps(record, ensure_ascii=False, indent=2) + "\n")
        record["executionRecord"] = str(metadata_path.relative_to(ROOT))
        summaries.append(record)
        failures += int(verified_exit != 0)
        print(json.dumps({"name": name, "cargoExitCode": result.returncode, "verifiedExitCode": verified_exit, "expectedPassedTests": expected_tests, "observedPassedTests": observed_tests, "elapsedSeconds": record["elapsedSeconds"], "stdoutSha256": record["stdoutSha256"]}, ensure_ascii=False), flush=True)
    summary = {
        "schema": "spinon.c11-4.validation-matrix-run/v1",
        "commands": summaries,
        "failedCommands": failures,
        "passed": failures == 0,
    }
    path = EVIDENCE / "validation-matrix-pass02.json"
    path.write_text(json.dumps(summary, ensure_ascii=False, indent=2) + "\n")
    print(json.dumps({"summary": str(path.relative_to(ROOT)), "failedCommands": failures, "passed": failures == 0}, ensure_ascii=False))
    return 0 if failures == 0 else 1


if __name__ == "__main__":
    raise SystemExit(main())
