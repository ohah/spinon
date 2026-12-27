"""스크립트 인자는 기본 아카이브의 복사본 디렉터리와 시험 빌드의 target이다."""
import os
from pathlib import Path
import subprocess
import sys

nm = Path(os.environ["SPINON_V8_DIR"]) / "third_party/llvm-build/Release+Asserts/bin/llvm-nm"
prefix = "spinon_s05_counter_"
names = {prefix + name for name in ("new", "surface", "confirm", "press", "tap", "free")}
for target in ("aarch64-apple-ios-sim", "aarch64-linux-android"):
    for enabled, archive in (
        (False, Path(sys.argv[1]) / f"default-{target}.a"),
        (True, Path(sys.argv[2]) / target / "release/libspinon_ffi.a"),
    ):
        output = subprocess.check_output([nm, "--defined-only", "-g", archive], text=True)
        found = {line.split()[-1].lstrip("_") for line in output.splitlines() if prefix in line}
        data = archive.read_bytes()
        marker = b"S05_COUNTER_APP_FIXTURE" in data
        print(target, archive.name, len(data), sorted(found), marker)
        if found != (names if enabled else set()) or marker != enabled or (prefix.encode() in data) != enabled:
            raise RuntimeError(archive)
