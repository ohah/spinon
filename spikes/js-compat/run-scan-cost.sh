#!/usr/bin/env bash
set -euo pipefail
base="$1"
candidate="$2"
out="$3"
serial="$4"
device="$5"
adb_device() { adb -s "$serial" "$@"; }
test "$(adb_device shell getprop ro.kernel.qemu | tr -d '\r')" = 1
sim=(xcrun simctl --set "${SPINON_SIM_DEVICE_SET:?전용 Simulator 경로 필요}")
[[ "$device" =~ ^[a-fA-F0-9-]{36}$ ]]
"${sim[@]}" list devices booted | grep -Fq "($device) (Booted)"
mkdir -m 700 "$out"
remote="$(adb_device shell mktemp -d /data/local/tmp/spinon-scan.XXXXXXXX | tr -d '\r')"
[[ "$remote" =~ ^/data/local/tmp/spinon-scan\.[a-zA-Z0-9]{8}$ ]]
cleanup() {
  adb_device shell rm -f "$remote/base" "$remote/candidate"
  adb_device shell rmdir "$remote"
}
trap cleanup EXIT
for mode in base candidate; do
  dir="$base"
  if [[ "$mode" == candidate ]]; then dir="$candidate"; fi
  (cd "$dir" && shasum -a 256 ios-session android-session ios.gn android.gn) >"$out/$mode.sha256"
  adb_device push "$dir/android-session" "$remote/$mode"
  adb_device shell chmod 700 "$remote/$mode"
done
for index in 1 2 3; do
  modes=(base candidate)
  if [[ "$index" == 2 ]]; then modes=(candidate base); fi
  for mode in "${modes[@]}"; do
    run="$mode-$index"
    dir="$base"
    if [[ "$mode" == candidate ]]; then dir="$candidate"; fi
    echo "$run $(date -u +%FT%TZ)" >>"$out/starts.txt"
    "${sim[@]}" spawn "$device" "$dir/ios-session" --scan-cost >"$out/ios-$run.log"
    adb_device shell "$remote/$mode" --scan-cost >"$out/android-$run.log"
  done
done
"${sim[@]}" spawn "$device" "$candidate/ios-session" --scan-repeat >"$out/ios-repeat.log"
adb_device shell "$remote/candidate" --scan-repeat >"$out/android-repeat.log"
