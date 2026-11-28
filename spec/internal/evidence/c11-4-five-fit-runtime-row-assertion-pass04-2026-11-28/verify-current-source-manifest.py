import hashlib
import json
import os
import subprocess
import sys
from datetime import datetime
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
HERE = Path(__file__).resolve().parent
MANIFEST = HERE / "current-source-manifest-pass04.json"
manifest = json.loads(MANIFEST.read_text())
head = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
results = []
for entry in manifest["files"]:
    path = ROOT / entry["path"]
    if not path.is_file():
        results.append({"path": entry["path"], "result": "MISSING"})
        continue
    data = path.read_bytes()
    actual = hashlib.sha256(data).hexdigest()
    results.append({
        "path": entry["path"],
        "expectedBytes": entry["bytes"],
        "actualBytes": len(data),
        "expectedSha256": entry["sha256"],
        "actualSha256": actual,
        "result": "MATCH" if len(data) == entry["bytes"] and actual == entry["sha256"] else "MISMATCH",
    })
failed = [item for item in results if item["result"] != "MATCH"]
dirty_raw = subprocess.check_output(
    ["git", "ls-files", "--modified", "--others", "--exclude-standard", "-z"], cwd=ROOT
)
current_dirty_sources = set()
for raw_path in dirty_raw.split(b"\0"):
    if not raw_path:
        continue
    rel = os.fsdecode(raw_path)
    path = Path(rel)
    if rel == "Cargo.lock" or path.suffix == ".rs" or path.name in {"Cargo.toml", "build.rs"}:
        current_dirty_sources.add(rel)
expected_dirty_sources = {
    entry["path"] for entry in manifest["files"]
    if entry.get("gitStatus") not in {"", "clean at pinned HEAD"}
    and (entry["path"] == "Cargo.lock" or Path(entry["path"]).suffix == ".rs" or Path(entry["path"]).name in {"Cargo.toml", "build.rs"})
}
unpinned_dirty_sources = sorted(current_dirty_sources - expected_dirty_sources)
report = {
    "schema": "spinon.c11-4-five-fit-source-hash-closure/v1",
    "capturedAt": datetime.now().astimezone().isoformat(),
    "phase": sys.argv[1] if len(sys.argv) > 1 else "unspecified",
    "manifestPath": "spec/internal/evidence/c11-4-five-fit-runtime-row-assertion-pass04-2026-11-28/current-source-manifest-pass04.json",
    "manifestSha256": hashlib.sha256(MANIFEST.read_bytes()).hexdigest(),
    "expectedHead": manifest["head"],
    "actualHead": head,
    "headMatches": head == manifest["head"],
    "fileCount": len(results),
    "matches": len(results) - len(failed),
    "mismatches": failed,
    "unpinnedDirtySources": unpinned_dirty_sources,
    "result": "PASS" if head == manifest["head"] and not failed and not unpinned_dirty_sources else "FAIL",
}
out_name = f"source-hash-closure-{report['phase']}-pass01.json"
(HERE / out_name).write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n")
print(json.dumps(report, indent=2, ensure_ascii=False))
raise SystemExit(0 if report["result"] == "PASS" else 1)
