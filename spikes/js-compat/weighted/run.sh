#!/usr/bin/env bash
set -euo pipefail
bin="$1"
out="$2"
serial="$3"
device="$4"
mode="${5:-}"
[[ -z "$mode" || "$mode" = --sources ]]
test -x "$bin/ios" && test -x "$bin/android"
mkdir -m 700 "$out"
(cd "$bin" && shasum -a 256 ios android) > "$out/programs.sha256"
adb_device() { adb -s "$serial" "$@"; }
test "$(adb_device shell getprop ro.kernel.qemu | tr -d '\r')" = 1
sim=(xcrun simctl)
if [[ -n "${SPINON_SIM_DEVICE_SET:-}" ]]; then sim+=(--set "$SPINON_SIM_DEVICE_SET"); fi
remote="$(adb_device shell mktemp -d /data/local/tmp/spinon-e05.XXXXXXXX | tr -d '\r')"
[[ "$remote" =~ ^/data/local/tmp/spinon-e05\.[a-zA-Z0-9]{8}$ ]]
cleanup() {
  adb_device shell rm -f "$remote/probe"
  adb_device shell rmdir "$remote"
}
trap cleanup EXIT
adb_device push "$bin/android" "$remote/probe"
adb_device shell chmod 700 "$remote/probe"
for index in 1 2 3 4 5; do
  for policy in strict weighted; do
    run="$policy-$index"
    echo "$run $(date -u +%FT%TZ)" >> "$out/starts.txt"
    "${sim[@]}" spawn "$device" "$bin/ios" "$policy" ${mode:+"$mode"} > "$out/ios-$run.txt"
    adb_device shell "$remote/probe" "$policy" ${mode:+"$mode"} > "$out/android-$run.txt"
  done
done
