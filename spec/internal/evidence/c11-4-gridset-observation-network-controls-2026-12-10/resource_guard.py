#!/usr/bin/env python3
"""고정 상한 Chromium 진단 단계를 위한 임시 host 감독기."""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import plistlib
import signal
import subprocess
import sys
import time
from datetime import datetime, timezone
from pathlib import Path

GIB = 1_073_741_824
HOST_DATA = Path("/System/Volumes/Data")
HOST_STOP_BYTES = 32 * GIB
SAMPLE_SECONDS = 1.0
PROCESS_SAMPLE_SECONDS = 0.1
APFS_SAMPLE_SECONDS = 5.0
TERM_SECONDS = 5.0


def run_text(args: list[str], *, env: dict[str, str] | None = None) -> str:
    result = subprocess.run(args, check=True, capture_output=True, text=True, env=env)
    return result.stdout


def df_bytes(path: Path) -> dict[str, int]:
    lines = run_text(["/bin/df", "-Pk", str(path)]).splitlines()
    if len(lines) < 2:
        raise RuntimeError(f"df returned no data for {path}")
    columns = lines[-1].split()
    if len(columns) < 4:
        raise RuntimeError(f"unparseable df record for {path}: {lines[-1]}")
    return {
        "totalBytes": int(columns[1]) * 1024,
        "usedBytes": int(columns[2]) * 1024,
        "availableBytes": int(columns[3]) * 1024,
    }


def apfs_info(path: Path) -> dict[str, object]:
    raw = run_text(["/usr/sbin/diskutil", "info", "-plist", str(path)])
    value = plistlib.loads(raw.encode("utf-8"))
    free = value.get("APFSContainerFree")
    reference = value.get("APFSContainerReference")
    if not isinstance(free, int) or not isinstance(reference, str):
        raise RuntimeError(f"APFS container fields missing for {path}")
    return {"containerReference": reference, "containerFreeBytes": free}


def process_rows() -> list[dict[str, object]]:
    env = os.environ.copy()
    env["LC_ALL"] = "C"
    raw = run_text(
        ["/bin/ps", "-axo", "pid=,ppid=,pgid=,lstart=,command="], env=env
    )
    rows: list[dict[str, object]] = []
    for line in raw.splitlines():
        columns = line.strip().split(None, 8)
        if len(columns) != 9:
            continue
        try:
            rows.append(
                {
                    "pid": int(columns[0]),
                    "ppid": int(columns[1]),
                    "pgid": int(columns[2]),
                    "started": " ".join(columns[3:8]),
                    "command": columns[8],
                }
            )
        except ValueError:
            continue
    return rows


def confined_profile(profile: Path, mount: Path, *, network_outbound: bool) -> None:
    text = profile.read_text(encoding="utf-8")
    expected = {
        "(version 1)",
        "(deny default)",
        '(deny file-read* (subpath "/Users"))',
        '(deny file-read* (subpath "/System/Volumes/Data/Users"))',
        '(deny file-read* (subpath "/Volumes"))',
        '(deny file-read* (subpath "/opt/homebrew"))',
        '(deny file-read* (subpath "/usr/local"))',
        '(deny file-read* (subpath "/private/var/folders"))',
        f'(deny file-read* (require-all (subpath "/private/tmp") (require-not (subpath "{mount}"))))',
        '(deny file-read* (subpath "/private/var/tmp"))',
        "(allow process*)",
        "(allow file-read*)",
        '(allow file-read* (literal "/dev/null"))',
        f'(allow file-write* (subpath "{mount}"))',
        '(allow file-write* (literal "/dev/null"))',
        "(allow sysctl-read)",
    }
    if network_outbound:
        expected.add("(allow network-outbound)")
    actual = {line.strip() for line in text.splitlines() if line.strip() and not line.strip().startswith(";")}
    if actual != expected:
        raise RuntimeError(f"sandbox profile differs from the closed rule allowlist: {sorted(actual)}")


def path_inside(path: Path, mount: Path) -> Path:
    resolved = path.resolve(strict=False)
    try:
        resolved.relative_to(mount)
    except ValueError as error:
        raise RuntimeError(f"path escapes the mounted image: {path}") from error
    return resolved


def identity_matches(row: dict[str, object], saved: dict[str, object]) -> bool:
    return row["pid"] == saved["pid"] and row["started"] == saved["started"]


def descendants(rows: list[dict[str, object]], root_pid: int, pgid: int) -> dict[int, dict[str, object]]:
    found: dict[int, dict[str, object]] = {}
    known = {root_pid}
    changed = True
    while changed:
        changed = False
        for row in rows:
            pid = int(row["pid"])
            if pid in known:
                continue
            if int(row["ppid"]) in known or int(row["pgid"]) == pgid:
                known.add(pid)
                found[pid] = row
                changed = True
    root = next((row for row in rows if int(row["pid"]) == root_pid), None)
    if root is not None:
        found[root_pid] = root
    return found


def current_tracked(
    rows: list[dict[str, object]], tracked: dict[int, dict[str, object]], pgid: int, mount: Path
) -> list[dict[str, object]]:
    current = {int(row["pid"]): row for row in rows}
    result = []
    for pid, saved in tracked.items():
        row = current.get(pid)
        if row is not None and identity_matches(row, saved):
            result.append(row)
    for row in rows:
        if int(row["pgid"]) == pgid and not any(identity_matches(row, item) for item in result):
            result.append(row)
    ancestor_pids = {os.getpid()}
    parent_pid = os.getppid()
    while parent_pid > 1 and parent_pid not in ancestor_pids:
        ancestor_pids.add(parent_pid)
        parent = current.get(parent_pid)
        if parent is None:
            break
        parent_pid = int(parent["ppid"])
    target_path_prefix = str(mount) + "/"
    for row in rows:
        pid = int(row["pid"])
        if pid in ancestor_pids or int(row["ppid"]) == os.getpid():
            continue
        if target_path_prefix in str(row["command"]) and not any(
            identity_matches(row, item) for item in result
        ):
            result.append(row)
    return result


def signal_exact(rows: list[dict[str, object]], sig: int) -> list[int]:
    sent = []
    current = {int(row["pid"]): row for row in process_rows()}
    for row in rows:
        pid = int(row["pid"])
        if pid == os.getpid() or pid == os.getppid():
            continue
        live = current.get(pid)
        if live is None or not identity_matches(live, row) or live["command"] != row["command"]:
            continue
        try:
            os.kill(pid, sig)
            sent.append(pid)
        except ProcessLookupError:
            pass
    return sent


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--mount", required=True, type=Path)
    parser.add_argument("--profile", required=True, type=Path)
    parser.add_argument("--cwd", required=True, type=Path)
    parser.add_argument("--target-log", required=True, type=Path)
    parser.add_argument("--report", required=True, type=Path)
    parser.add_argument("--network-outbound", action="store_true")
    parser.add_argument("command", nargs=argparse.REMAINDER)
    args = parser.parse_args()
    if args.command and args.command[0] == "--":
        args.command = args.command[1:]
    if not args.command:
        raise RuntimeError("target command is required after --")

    mount = args.mount.resolve(strict=True)
    cwd = path_inside(args.cwd, mount)
    log_path = path_inside(args.target_log, mount)
    report_path = path_inside(args.report, mount)
    if not cwd.is_dir():
        raise RuntimeError(f"target working directory is absent: {cwd}")
    profile_path = args.profile.resolve(strict=True)
    confined_profile(profile_path, mount, network_outbound=args.network_outbound)
    image_fs = run_text(["/usr/sbin/diskutil", "info", "-plist", str(mount)])
    image_info = plistlib.loads(image_fs.encode("utf-8"))
    if image_info.get("FilesystemType") != "apfs":
        raise RuntimeError("mounted target is not APFS")
    if not args.profile.is_file() or not log_path.parent.is_dir() or not report_path.parent.is_dir():
        raise RuntimeError("profile or target log/report directory is missing")

    env = {
        "PATH": f"{mount}/depot_tools:/usr/bin:/bin:/usr/sbin:/sbin",
        "LANG": "en_US.UTF-8",
        "LC_ALL": "C",
        "USER": "spinon-build",
        "LOGNAME": "spinon-build",
        "HOME": str(mount / "home"),
        "TMPDIR": str(mount / "tmp"),
        "XDG_CACHE_HOME": str(mount / "xdg-cache"),
        "DEPOT_TOOLS_UPDATE": "0",
        "GIT_TERMINAL_PROMPT": "0",
    }
    for name in ("HOME", "TMPDIR", "XDG_CACHE_HOME"):
        Path(env[name]).mkdir(parents=True, exist_ok=True)

    host_apfs = apfs_info(HOST_DATA)
    initial_host_df = df_bytes(HOST_DATA)
    initial_free_min = min(initial_host_df["availableBytes"], int(host_apfs["containerFreeBytes"]))
    if initial_free_min <= HOST_STOP_BYTES:
        raise RuntimeError("host reserve is already at or below the 32 GiB stop threshold")

    sandbox_command = ["/usr/bin/sandbox-exec", "-f", str(args.profile.resolve()), *args.command]
    log_file = log_path.open("wb")
    proc: subprocess.Popen[bytes] | None = None
    samples: list[dict[str, object]] = []
    tracked: dict[int, dict[str, object]] = {}
    stop_reason: str | None = None
    cleanup_report: dict[str, object] = {}
    cleanup_report["sandboxProfileSha256"] = hashlib.sha256(profile_path.read_bytes()).hexdigest()
    cleanup_report["networkOutboundAllowed"] = args.network_outbound
    result_code = 1
    last_apfs_at = 0.0
    latest_apfs = host_apfs

    def handle_stop_signal(signum: int, _frame: object) -> None:
        nonlocal stop_reason
        stop_reason = f"supervisor_signal_{signum}"
        raise KeyboardInterrupt

    signal.signal(signal.SIGTERM, handle_stop_signal)
    signal.signal(signal.SIGINT, handle_stop_signal)

    def sample(processes: list[dict[str, object]] | None = None) -> dict[str, object]:
        nonlocal last_apfs_at, latest_apfs
        now_mono = time.monotonic()
        if now_mono - last_apfs_at >= APFS_SAMPLE_SECONDS:
            latest_apfs = apfs_info(HOST_DATA)
            last_apfs_at = now_mono
        host_df = df_bytes(HOST_DATA)
        image_df = df_bytes(mount)
        free_min = min(host_df["availableBytes"], int(latest_apfs["containerFreeBytes"]))
        if processes is None:
            processes = process_rows()
        if proc is not None:
            tracked.update(descendants(processes, proc.pid, proc.pid))
        row = {
            "atUtc": datetime.now(timezone.utc).isoformat(),
            "hostDataAvailableBytes": host_df["availableBytes"],
            "hostContainerReference": latest_apfs["containerReference"],
            "hostContainerFreeBytes": latest_apfs["containerFreeBytes"],
            "hostFreeMinimumBytes": free_min,
            "imageTotalBytes": image_df["totalBytes"],
            "imageUsedBytes": image_df["usedBytes"],
            "imageAvailableBytes": image_df["availableBytes"],
            "trackedProcessCount": len(tracked),
        }
        samples.append(row)
        print(json.dumps(row, ensure_ascii=False), flush=True)
        return row

    try:
        if initial_free_min <= HOST_STOP_BYTES:
            raise RuntimeError("host reserve crossed the threshold before launch")
        first = sample()
        if int(first["hostFreeMinimumBytes"]) <= HOST_STOP_BYTES:
            raise RuntimeError("host reserve crossed the threshold before launch")
        with log_file:
            proc = subprocess.Popen(
                sandbox_command,
                cwd=cwd,
                env=env,
                stdin=subprocess.DEVNULL,
                stdout=log_file,
                stderr=subprocess.STDOUT,
                start_new_session=True,
            )
            if os.getpgid(proc.pid) != proc.pid or os.getsid(proc.pid) != proc.pid or os.getpgrp() == proc.pid:
                stop_reason = "isolated_process_group_not_proven"
                raise RuntimeError(stop_reason)
            tracked.update(descendants(process_rows(), proc.pid, proc.pid))
            next_resource_sample = time.monotonic() + SAMPLE_SECONDS
            while proc.poll() is None:
                time.sleep(PROCESS_SAMPLE_SECONDS)
                processes = process_rows()
                tracked.update(descendants(processes, proc.pid, proc.pid))
                if time.monotonic() >= next_resource_sample:
                    current = sample(processes)
                    next_resource_sample = time.monotonic() + SAMPLE_SECONDS
                    if int(current["hostFreeMinimumBytes"]) <= HOST_STOP_BYTES:
                        stop_reason = "host_free_minimum_at_or_below_32_gib"
                        break
        result_code = proc.returncode if proc.returncode is not None else 1
    except KeyboardInterrupt:
        stop_reason = "supervisor_interrupted"
        result_code = 130
    except BaseException as error:
        stop_reason = stop_reason or f"supervisor_error: {type(error).__name__}: {error}"
        result_code = 1
    finally:
        if proc is not None:
            cleanup_report["trackedAtCleanup"] = sorted(
                tracked.values(), key=lambda row: int(row["pid"])
            )
            try:
                os.killpg(proc.pid, signal.SIGTERM)
                cleanup_report["groupTermSent"] = True
            except ProcessLookupError:
                cleanup_report["groupTermSent"] = False
            try:
                proc.wait(timeout=TERM_SECONDS)
                cleanup_report["leaderReapedAfterTerm"] = True
            except subprocess.TimeoutExpired:
                cleanup_report["leaderReapedAfterTerm"] = False
                try:
                    os.killpg(proc.pid, signal.SIGKILL)
                    cleanup_report["groupKillSent"] = True
                except ProcessLookupError:
                    cleanup_report["groupKillSent"] = False
                try:
                    proc.wait(timeout=TERM_SECONDS)
                    cleanup_report["leaderReapedAfterKill"] = True
                except subprocess.TimeoutExpired:
                    cleanup_report["leaderReapedAfterKill"] = False
            deadline = time.monotonic() + TERM_SECONDS
            while time.monotonic() < deadline:
                current_rows = process_rows()
                survivors = current_tracked(current_rows, tracked, proc.pid, mount)
                if not survivors:
                    break
                cleanup_report.setdefault("exactPidTermSent", []).extend(
                    signal_exact(survivors, signal.SIGTERM)
                )
                time.sleep(0.1)
            current_rows = process_rows()
            survivors = current_tracked(current_rows, tracked, proc.pid, mount)
            if survivors:
                cleanup_report["survivorsAfterTerm"] = survivors
                try:
                    os.killpg(proc.pid, signal.SIGKILL)
                    cleanup_report["groupKillSent"] = True
                except ProcessLookupError:
                    cleanup_report["groupKillSent"] = False
                cleanup_report["exactPidKillSent"] = signal_exact(survivors, signal.SIGKILL)
                deadline = time.monotonic() + TERM_SECONDS
                while time.monotonic() < deadline and current_tracked(process_rows(), tracked, proc.pid, mount):
                    time.sleep(0.1)
            if proc.poll() is None:
                try:
                    proc.wait(timeout=1)
                except subprocess.TimeoutExpired:
                    cleanup_report["leaderReapedFinal"] = False
                else:
                    cleanup_report["leaderReapedFinal"] = True
            final_rows = process_rows()
            final_survivors = current_tracked(final_rows, tracked, proc.pid, mount)
            cleanup_report["finalSurvivors"] = final_survivors
            cleanup_report["noTrackedOrGroupProcessesRemain"] = not final_survivors
            if final_survivors:
                result_code = 1
        cleanup_report["stopReason"] = stop_reason
        cleanup_report["returnCode"] = result_code
        cleanup_report["samples"] = samples
        try:
            report_path.write_text(json.dumps(cleanup_report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        except OSError as error:
            result_code = 1
            cleanup_report["returnCode"] = 1
            cleanup_report["reportWriteError"] = repr(error)
            print(json.dumps({"reportWriteError": repr(error), "summary": cleanup_report}, ensure_ascii=False), flush=True)
        if proc is not None and not cleanup_report.get("noTrackedOrGroupProcessesRemain", False):
            result_code = 1
    return result_code


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except Exception as error:
        print(f"resource guard refused to start: {type(error).__name__}: {error}", file=sys.stderr, flush=True)
        raise SystemExit(2)
