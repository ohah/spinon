#!/usr/bin/env python3
"""feature-on 계획 test를 순차 실행하고 실제 test 이름·개수를 확인한다."""

from __future__ import annotations

import hashlib
import json
import re
import subprocess
import time
from pathlib import Path


ROOT = Path(__file__).resolve().parents[4]
EVIDENCE = Path(__file__).resolve().parent
FEATURE = "c11-4-grid-track-sizing-fixture-test"
COMMANDS = [
    (
        "cft-candidate-pairs",
        ["cargo", "test", "--locked", "--offline", "-p", "spinon-runtime", "--features", FEATURE, "cft_four_fit_mixed_minimum_current_source", "--", "--nocapture", "--test-threads=1"],
        40,
    ),
    (
        "four-fit-sample-metadata",
        ["cargo", "test", "--locked", "--offline", "-p", "spinon-runtime", "--features", FEATURE, "parsed_root_html_four_fit_mixed_minimum_metadata_covers_balanced_3840_scene_sample", "--", "--test-threads=1"],
        1,
    ),
    (
        "four-fit-sample-3840",
        ["cargo", "test", "--locked", "--offline", "-p", "spinon-runtime", "--features", FEATURE, "parsed_root_html_four_fit_mixed_minimum_matrix_chunk_matches_chrome", "--", "--test-threads=1"],
        1,
    ),
    (
        "four-fit-known-scene-36929",
        ["cargo", "test", "--locked", "--offline", "-p", "spinon-runtime", "--features", FEATURE, "parsed_root_html_four_fit_mixed_scene_36929_runtime_rows_match_chrome", "--", "--test-threads=1"],
        1,
    ),
    (
        "four-fit-rejection-recovery",
        ["cargo", "test", "--locked", "--offline", "-p", "spinon-runtime", "--features", FEATURE, "parsed_root_html_four_fit_mixed_minimum_rejects_control_and_invalid_item_then_recovers", "--", "--test-threads=1"],
        1,
    ),
    (
        "four-fit-full-chunk-01",
        ["cargo", "test", "--locked", "--offline", "-p", "spinon-runtime", "--features", FEATURE, "parsed_root_html_four_fit_mixed_minimum_matrix_full_chunk_01_matches_chrome", "--", "--test-threads=1"],
        1,
    ),
    (
        "adjacent-one-fit-2880-pairs",
        ["cargo", "test", "--locked", "--offline", "-p", "spinon-runtime", "--features", FEATURE, "parsed_root_html_one_fit_row_span_auto_minimum_matches_all_2880_chrome_pairs", "--", "--test-threads=1"],
        1,
    ),
]


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def main() -> int:
    commands = []
    failed = 0
    for name, argv, expected in COMMANDS:
        started = time.monotonic()
        result = subprocess.run(argv, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        elapsed = time.monotonic() - started
        stdout_path = EVIDENCE / f"{name}-pass03.stdout.log"
        stderr_path = EVIDENCE / f"{name}-pass03.stderr.log"
        stdout_path.write_bytes(result.stdout)
        stderr_path.write_bytes(result.stderr)
        text = result.stdout.decode("utf-8", errors="replace")
        summaries = []
        executed_names = []
        for line in text.splitlines():
            stripped = line.strip()
            if stripped.startswith("test ") and stripped.endswith(" ... ok"):
                executed_names.append(stripped[5 : -len(" ... ok")].split("::")[-1])
            elif name == "cft-candidate-pairs" and stripped.startswith("test ") and " ... SPINON_C11_4_CURRENT_SOURCE_SCENE " in stripped:
                executed_names.append(stripped[5:].split(" ... SPINON_C11_4_CURRENT_SOURCE_SCENE ", 1)[0].split("::")[-1])
            if line.startswith("test result:"):
                match = re.search(r"test result: ok\. (\d+) passed; (\d+) failed", line)
                if match:
                    summaries.append({"passed": int(match.group(1)), "failed": int(match.group(2))})
                else:
                    summaries.append({"summary": line})
        passed = sum(item.get("passed", 0) for item in summaries)
        failures = sum(item.get("failed", 0) for item in summaries)
        test_filter = next(arg for arg in argv if arg.startswith("cft_four_fit_") or arg.startswith("parsed_root_html_"))
        verified_exit = result.returncode
        if passed != expected or failures or len(executed_names) != expected or any(not n.startswith(test_filter) for n in executed_names):
            verified_exit = verified_exit or 1
        record = {
            "name": name,
            "cwd": str(ROOT),
            "argv": argv,
            "cargoExitCode": result.returncode,
            "verifiedExitCode": verified_exit,
            "expectedPassedTests": expected,
            "observedTestResults": summaries,
            "observedPassedTests": passed,
            "observedFailedTests": failures,
            "executedTestNames": executed_names,
            "elapsedSeconds": round(elapsed, 3),
            "stdout": str(stdout_path.relative_to(ROOT)),
            "stdoutBytes": len(result.stdout),
            "stdoutSha256": sha256(result.stdout),
            "stderr": str(stderr_path.relative_to(ROOT)),
            "stderrBytes": len(result.stderr),
            "stderrSha256": sha256(result.stderr),
        }
        execution_path = EVIDENCE / f"{name}-pass03.execution.json"
        execution_path.write_text(json.dumps(record, ensure_ascii=False, indent=2) + "\n")
        record["executionRecord"] = str(execution_path.relative_to(ROOT))
        commands.append(record)
        failed += int(verified_exit != 0)
        print(json.dumps({"name": name, "cargoExitCode": result.returncode, "verifiedExitCode": verified_exit, "expected": expected, "observed": passed, "seconds": record["elapsedSeconds"], "stdoutSha256": record["stdoutSha256"]}, ensure_ascii=False), flush=True)
    summary = {"schema": "spinon.c11-4.validation-matrix-run/v2", "commands": commands, "failedCommands": failed, "passed": failed == 0}
    output = EVIDENCE / "validation-matrix-pass03.json"
    output.write_text(json.dumps(summary, ensure_ascii=False, indent=2) + "\n")
    print(json.dumps({"summary": str(output.relative_to(ROOT)), "failedCommands": failed, "passed": failed == 0}, ensure_ascii=False))
    return 0 if failed == 0 else 1


if __name__ == "__main__":
    raise SystemExit(main())
