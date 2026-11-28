#!/usr/bin/env python3
import hashlib
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
ARTIFACT = ROOT / "target/debug/libspinon_layout.rlib"
MARKERS = (
    b"C11.4 residual allocation unavailable",
    b"C11.4 residual rejection",
)
CASES = (
    ("default", ("cargo", "build", "--locked", "--message-format=json", "-p", "spinon-layout", "--lib"), ()),
    (
        "fixtureFeature",
        (
            "cargo",
            "build",
            "--locked",
            "--message-format=json",
            "-p",
            "spinon-layout",
            "--lib",
            "--features",
            "c11-4-grid-track-sizing-fixture-test",
        ),
        ("c11-4-grid-track-sizing-fixture-test",),
    ),
)

results = {}
for name, command, expected_features in CASES:
    completed = subprocess.run(command, cwd=ROOT, capture_output=True, text=True)
    (OUT / f"artifact-build-{name}.jsonl").write_text(completed.stdout)
    (OUT / f"artifact-build-{name}.stderr.log").write_text(completed.stderr)
    if completed.returncode != 0:
        raise SystemExit(f"{name} build failed with exit {completed.returncode}")

    artifact_messages = []
    for line in completed.stdout.splitlines():
        try:
            event = json.loads(line)
        except json.JSONDecodeError:
            continue
        if event.get("reason") == "compiler-artifact" and event.get("target", {}).get("name") == "spinon_layout":
            artifact_messages.append(event)
    if len(artifact_messages) != 1:
        raise SystemExit(f"{name} expected one spinon_layout compiler-artifact record")
    event = artifact_messages[0]
    actual_features = tuple(event.get("features", ()))
    if actual_features != expected_features:
        raise SystemExit(f"{name} features {actual_features!r} != {expected_features!r}")

    artifact = ARTIFACT.read_bytes()
    markers = {marker.decode(): marker in artifact for marker in MARKERS}
    if name == "default" and any(markers.values()):
        raise SystemExit(f"fixture-only markers leaked into default artifact: {markers}")
    if name == "fixtureFeature" and not all(markers.values()):
        raise SystemExit(f"fixture positive-control markers missing: {markers}")
    results[name] = {
        "command": list(command),
        "features": list(actual_features),
        "artifactPath": "target/debug/libspinon_layout.rlib",
        "artifactBytes": len(artifact),
        "artifactSha256": hashlib.sha256(artifact).hexdigest(),
        "fixtureOnlyMarkerPresence": markers,
    }

report = {
    "schema": "spinon.c11-4-five-fit-artifact-boundary/v1",
    "source": "crates/spinon-layout/src/grid/root_html_fit_content_auto_rows/repeated_text/track_trace/rounding.rs",
    "cases": results,
    "result": "PASS",
}
(OUT / "artifact-boundary-verification.json").write_text(
    json.dumps(report, indent=2, ensure_ascii=False) + "\n"
)
print(json.dumps(report, indent=2, ensure_ascii=False))
