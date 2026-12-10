#!/usr/bin/env python3
"""Verify the preserved C11.4 network-gate and candidate-replay evidence."""

from __future__ import annotations

import hashlib
import json
import pathlib
import sys


HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[3]
EXPECTED = ROOT / "spec/internal/evidence/c11-4-blink-gridset-runtime-observation-2026-12-09/runtime-candidate-diff-pass01.json"


def load_json(name: str) -> object:
    return json.loads((HERE / "logs" / name).read_text(encoding="utf-8"))


def sha256(path: pathlib.Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def require(condition: bool, message: str) -> None:
    if not condition:
        raise AssertionError(message)


def main() -> int:
    write_profile = HERE / "write-boundary.sb"
    network_profile = HERE / "fetch-network-boundary.sb"
    write_rules = {line.strip() for line in write_profile.read_text().splitlines() if line.strip()}
    network_rules = {line.strip() for line in network_profile.read_text().splitlines() if line.strip()}
    require("(deny default)" in write_rules, "write-only profile must deny by default")
    for protected in ("/Users", "/System/Volumes/Data/Users", "/Volumes", "/opt/homebrew", "/usr/local", "/private/var/folders", "/private/var/tmp"):
        rule = f'(deny file-read* (subpath "{protected}"))'
        require(rule in write_rules and rule in network_rules, f"profile does not deny host data path {protected}")
    temp_deny = f'(deny file-read* (require-all (subpath "/private/tmp") (require-not (subpath "/private/tmp/spinon-c11-4-sandbox-gate-pass01-2026-12-10/pass07/mount"))))'
    require(temp_deny in write_rules and temp_deny in network_rules, "profile does not deny other temporary data")
    require("(allow network-outbound)" not in write_rules, "write-only profile unexpectedly enables outbound network")
    require("(deny default)" in network_rules, "network profile must deny by default")
    require("(allow network-outbound)" in network_rules, "network profile lacks explicit outbound permission")
    require("(allow network-inbound)" not in network_rules, "network profile unexpectedly enables inbound network")
    require('(allow file-read* (literal "/dev/null"))' in write_rules, "profile omits the explicit /dev/null read rule")

    broad_write_profile = HERE / "profiles/write-boundary-broad-pass04.sb"
    broad_network_profile = HERE / "profiles/fetch-network-boundary-broad-pass04.sb"
    broad_positive = load_json("network-report-final.json")
    broad_denied = load_json("network-denied-report-final.json")
    require(broad_positive["sandboxProfileSha256"] == sha256(broad_network_profile), "historical broad network profile hash mismatch")
    require(broad_denied["sandboxProfileSha256"] == sha256(broad_write_profile), "historical broad write profile hash mismatch")

    positive = load_json("restricted-runner-network-report.json")
    denied = load_json("restricted-runner-writeonly-report.json")
    for report, expected_network, expected_code, expected_profile in ((positive, True, 0, network_profile), (denied, False, 6, write_profile)):
        require(report["sandboxProfileSha256"] == sha256(expected_profile), "restricted profile hash mismatch")
        require(report["networkOutboundAllowed"] is expected_network, "network mode differs from report")
        require(report["returnCode"] == expected_code, "network target exit differs from report")
        require(report["noTrackedOrGroupProcessesRemain"] is True, "network control left a tracked process")
        require(report["finalSurvivors"] == [], "network control reported residual processes")
    require("HTTP:200" in (HERE / "logs/restricted-runner-network-target.log").read_text(), "restricted outbound HTTPS positive control failed")
    denied_text = (HERE / "logs/restricted-runner-writeonly-target.log").read_text()
    require("curl: (6)" in denied_text and "HTTP:000" in denied_text, "write-only DNS negative control changed")
    markers = ("HOME_READ_BLOCKED", "PHYSICAL_USER_READ_BLOCKED", "OUTSIDE_TMP_READ_BLOCKED", "OTHER_VOLUME_READ_BLOCKED", "IMAGE_WRITE_ALLOWED", "OUTSIDE_WRITE_BLOCKED")
    for name in ("restricted-runner-network-target.log", "restricted-runner-writeonly-target.log"):
        output = (HERE / "logs" / name).read_text()
        require(all(marker in output for marker in markers), f"restricted read/write marker missing in {name}")

    direct = load_json("restricted-profile-boundary-control-final.json")
    require(direct["status"] == "pass", "direct restricted profile control failed")
    require("HTTP:200" in direct["network"]["stdout"], "direct network profile control failed")
    require("HTTP:000" in direct["writeOnly"]["stdout"] and "curl: (6)" in direct["writeOnly"]["stderr"], "direct write-only network control failed")
    for profile_result in (direct["network"], direct["writeOnly"]):
        require(all(marker in profile_result["stdout"] for marker in markers), "direct profile read/write marker missing")

    boundary = load_json("mount-control-result.json")
    child = boundary["child"]
    require(boundary["pass"] is True, "write-boundary control failed")
    require(child["outside_write_blocked"] is True and child["outside_errno"] == 1, "outside write was not denied with EPERM")
    require(boundary["child_new_session"] is True, "detached child control did not create a new session")
    require(boundary["escaped_child_terminated"] is True and boundary["final_residual_processes"] == [], "detached child survived cleanup")

    for report_name, marker_name in (
        ("guard-report-final-pass04.json", "detached-marker-final-pass04.json"),
        ("guard-network-detached-final.json", "detached-marker-network-final.json"),
        ("restricted-detached-network-report.json", "detached-marker-restricted-network.json"),
        ("restricted-detached-writeonly-report.json", "detached-marker-restricted-writeonly.json"),
    ):
        report = load_json(report_name)
        marker = load_json(marker_name)
        require(marker["pid"] == marker["sid"] == marker["pgid"], "detached marker is not in a new process session/group")
        require(marker["pid"] in report.get("exactPidTermSent", []), "escaped child PID was not explicitly terminated")
        require(report["finalSurvivors"] == [], "detached-child supervisor left survivors")
        require(report["noTrackedOrGroupProcessesRemain"] is True, "detached-child supervisor did not pass cleanup")

    mismatch_controls = load_json("network-profile-mismatch-controls-final.json")
    require(len(mismatch_controls) == 2, "expected both profile/flag mismatch controls")
    for case in mismatch_controls:
        require(case["returnCode"] == 2 and case["targetRan"] is False and case["profileError"] is True, "mismatched network profile did not fail closed")
    report_failure = load_json("report-failure-injection-final.json")
    require(report_failure["processReturnCode"] == report_failure["summaryReturnCode"] == 1, "report-write failure did not fail the run")
    require(report_failure["reportExists"] is False and report_failure["noTrackedOrGroupProcessesRemain"] is True, "report-write failure left a report or process")
    restricted_report_failure = load_json("restricted-report-failure-injection-final.json")
    require(restricted_report_failure["processReturnCode"] == restricted_report_failure["summaryReturnCode"] == 1, "restricted runner report-write failure did not fail the run")
    require(restricted_report_failure["reportFileExists"] is False and restricted_report_failure["reportWriteError"] is not None, "restricted runner report-write failure was not preserved")
    require(restricted_report_failure["noTrackedOrGroupProcessesRemain"] is True and restricted_report_failure["finalSurvivors"] == [], "restricted runner left a process after report failure")
    threshold = load_json("host-threshold-failfast-final.json")
    require(threshold["preflightRejected"] is True and threshold["targetRan"] is False, "host threshold did not reject before target launch")
    env_report = load_json("restricted-runner-env-report.json")
    require(env_report["returnCode"] == 0 and env_report["finalSurvivors"] == [], "sanitized environment probe failed")
    env = dict(line.split("=", 1) for line in (HERE / "logs/restricted-runner-env-target.log").read_text().splitlines() if "=" in line)
    expected_env = {"PATH", "LANG", "LC_ALL", "USER", "LOGNAME", "HOME", "TMPDIR", "XDG_CACHE_HOME", "DEPOT_TOOLS_UPDATE", "GIT_TERMINAL_PROMPT"}
    require(set(env) == expected_env, "subprocess environment contains unexpected variables")
    require(env["USER"] == env["LOGNAME"] == "spinon-build", "host identity leaked into subprocess environment")
    require(env["HOME"].endswith("/home") and env["TMPDIR"].endswith("/tmp") and env["XDG_CACHE_HOME"].endswith("/xdg-cache"), "cache directories are not image-local")
    require("/opt/homebrew" not in env["PATH"] and "/usr/local" not in env["PATH"], "host package-manager path is exposed")

    candidate = json.loads(EXPECTED.read_text(encoding="utf-8"))
    recorded = candidate["runtimeComparison"]["mismatches"]
    raw = (HERE / "logs/runtime-candidate-replay-pass01.raw.log").read_text(encoding="utf-8")
    records = [json.loads(line.split("C11_4_RUNTIME_CANDIDATE_REPRO\t", 1)[1]) for line in raw.splitlines() if "C11_4_RUNTIME_CANDIDATE_REPRO\t" in line]
    require(len(records) == len(recorded) == 20, "candidate replay did not contain exactly 20 records")
    by_sample = {item["sampleIndex"]: item for item in records}
    require(len(by_sample) == 20, "candidate replay contains duplicate sample indexes")
    for expected in recorded:
        observed = by_sample.get(expected["sampleIndex"])
        require(observed is not None, f"missing sample {expected['sampleIndex']}")
        require(observed["sceneIndex"] == expected["sceneIndex"], "scene index mismatch")
        require(observed["item"] == expected["item"] and observed["component"] == expected["component"], "candidate identity mismatch")
        require(observed["recordedRuntimeCssPx"] == expected["actualCssPx"], "recorded actual differs from candidate source")
        require(observed["rerunRuntimeCssPx"] == expected["actualCssPx"], "replayed actual differs from candidate source")
        require(observed["chromeExpectedCssPx"] == expected["chromeExpectedCssPx"], "Chrome expectation mismatch")
        require(observed["rerunDeltaLayoutUnits"] == expected["deltaLayoutUnits"], "LayoutUnit delta mismatch")
    require("test result: ok. 1 passed; 0 failed" in raw, "targeted replay test did not pass")
    require("3840" not in (HERE / "replay-command.txt").read_text(), "replay command must not imply a full-matrix rerun")

    source_hashes = {
        "crates/spinon-runtime/src/session/tests/root_html_grid_fit_content_auto_rows/repeated_text_span.rs": "7a0f9400bb68898b622754923a15ef7cbc133b683e3ccf3f735e78f1dad7f70d",
        "crates/spinon-runtime/src/session/tests/root_html_grid_fit_content_auto_rows/repeated_text_span/four_fit_mixed_auto_minimum/matrix.rs": "5144312c8b703748d3a5181f0b022cb911d112b6313f1c27e9e5dc27ceeaf35c",
        "crates/spinon-runtime/src/session/tests/root_html_grid_fit_content_auto_rows/repeated_text_span/three_fit_auto_minimum/dynamic.rs": "26f9e08b1143a773feb9f06463e806cb3559b39c1e67cccd4784b3229696dba8",
    }
    for rel, digest in source_hashes.items():
        require(sha256(ROOT / rel) == digest, f"restored source hash mismatch: {rel}")

    summary = {
        "status": "pass",
        "networkControls": {
            "explicitOutboundProfile": sha256(network_profile),
            "writeOnlyProfile": sha256(write_profile),
            "httpsAllowed": positive["returnCode"] == 0 and "HTTP:200" in (HERE / "logs/restricted-runner-network-target.log").read_text(),
            "dnsDeniedWithoutOutbound": denied["returnCode"] == 6,
            "networkInboundAllowRulePresent": False,
            "detachedChildControls": 2,
            "profileMismatchControls": len(mismatch_controls),
            "sanitizedEnvironment": True,
            "reportWriteFailureFailsClosed": True,
            "noResidualProcesses": True,
        },
        "runtimeCandidateReplay": {
            "candidateCount": len(records),
            "positiveDeltaCount": sum(1 for r in records if r["rerunDeltaLayoutUnits"] == 1),
            "negativeDeltaCount": sum(1 for r in records if r["rerunDeltaLayoutUnits"] == -1),
            "full3840RuntimeMatrixReplayed": False,
            "causeEstablished": False,
        },
        "restoredSourceHashes": source_hashes,
    }
    print(json.dumps(summary, ensure_ascii=False, indent=2))
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except Exception as error:  # evidence verifier reports failed closed
        print(f"검증 실패: {type(error).__name__}: {error}", file=sys.stderr)
        raise SystemExit(1)
