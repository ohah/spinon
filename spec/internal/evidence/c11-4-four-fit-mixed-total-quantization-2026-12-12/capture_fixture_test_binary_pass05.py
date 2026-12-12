#!/usr/bin/env python3
"""feature-on Rust test 실행파일의 경로와 hash를 pass05로 보존한다."""

from __future__ import annotations

import hashlib
import json
import re
import subprocess
import time
from pathlib import Path


ROOT = Path(__file__).resolve().parents[4]
EVIDENCE = Path(__file__).resolve().parent
COMMAND = [
    "cargo",
    "test",
    "--locked",
    "--offline",
    "-p",
    "spinon-runtime",
    "--features",
    "c11-4-grid-track-sizing-fixture-test",
    "--no-run",
]


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main() -> int:
    started = time.monotonic()
    result = subprocess.run(COMMAND, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    elapsed = time.monotonic() - started
    stdout_path = EVIDENCE / "feature-on-no-run-pass05.stdout.log"
    stderr_path = EVIDENCE / "feature-on-no-run-pass05.stderr.log"
    stdout_path.write_bytes(result.stdout)
    stderr_path.write_bytes(result.stderr)
    combined = result.stdout.decode("utf-8", errors="replace") + result.stderr.decode("utf-8", errors="replace")
    binaries = []
    for match in re.finditer(r"Executable (.*?) \(([^)]+)\)", combined):
        target = match.group(1)
        path = Path(match.group(2))
        if not path.is_absolute():
            path = ROOT / path
        if path.is_file():
            binaries.append({"target": target, "path": str(path.relative_to(ROOT)), "sha256": sha256(path), "bytes": path.stat().st_size})
    runtime_test_binaries = [binary for binary in binaries if binary["target"] == "unittests src/lib.rs"]
    record = {
        "schema": "spinon.c11-4.fixture-test-binary/v1",
        "cwd": str(ROOT),
        "argv": COMMAND,
        "exitCode": result.returncode,
        "elapsedSeconds": round(elapsed, 3),
        "stdout": str(stdout_path.relative_to(ROOT)),
        "stdoutSha256": sha256(stdout_path),
        "stderr": str(stderr_path.relative_to(ROOT)),
        "stderrSha256": sha256(stderr_path),
        "testBinaries": binaries,
        "runtimeTestBinary": runtime_test_binaries[0] if len(runtime_test_binaries) == 1 else None,
        "passed": result.returncode == 0 and len(runtime_test_binaries) == 1,
    }
    out = EVIDENCE / "feature-on-no-run-pass05.execution.json"
    out.write_text(json.dumps(record, ensure_ascii=False, indent=2) + "\n")
    print(json.dumps(record, ensure_ascii=False, indent=2))
    return 0 if record["passed"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
