#!/usr/bin/env bash
set -euo pipefail
bin="$1"
out="$2"
serial="$3"
device="$4"
test -x "$bin/ios-isolates" && test -x "$bin/android-isolates"
adb_device() { adb -s "$serial" "$@"; }
test "$(adb_device shell getprop ro.kernel.qemu | tr -d '\r')" = 1
sim=(xcrun simctl)
if [[ -n "${SPINON_SIM_DEVICE_SET:-}" ]]; then sim+=(--set "$SPINON_SIM_DEVICE_SET"); fi
[[ "$device" =~ ^[a-fA-F0-9-]{36}$ ]]
"${sim[@]}" list devices booted | grep -Fq "($device) (Booted)"
mkdir -m 700 "$out"
(cd "$bin" && shasum -a 256 ios-isolates android-isolates ios.gn android.gn) >"$out/programs.sha256"
remote="$(adb_device shell mktemp -d /data/local/tmp/spinon-owners.XXXXXXXX | tr -d '\r')"
[[ "$remote" =~ ^/data/local/tmp/spinon-owners\.[a-zA-Z0-9]{8}$ ]]
cleanup() {
  adb_device shell rm -f "$remote/probe"
  adb_device shell rmdir "$remote"
}
trap cleanup EXIT
adb_device push "$bin/android-isolates" "$remote/probe"
adb_device shell chmod 700 "$remote/probe"
for index in 1 2 3 4 5; do
  modes=(dedicated shared)
  if (( index % 2 == 0 )); then modes=(shared dedicated); fi
  for mode in "${modes[@]}"; do
    run="$mode-$index"
    echo "$run $(date -u +%FT%TZ)" >>"$out/starts.txt"
    "${sim[@]}" spawn "$device" "$bin/ios-isolates" "$mode" >"$out/ios-$run.json"
    adb_device shell "$remote/probe" "$mode" >"$out/android-$run.json"
  done
done
