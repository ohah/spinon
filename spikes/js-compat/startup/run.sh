#!/usr/bin/env bash
set -euo pipefail
bin="$1"
out="$2"
serial="$3"
device="$4"
test -x "$bin/ios-startup" && test -x "$bin/android-startup" || exit 2
mkdir -m 700 "$out"
cp "$bin"/{ios.gn,android.gn,bundles/build.json} "$out/"
(cd "$bin" && shasum -a 256 ios-startup android-startup) > "$out/programs.sha256"
adb_device() { adb -s "$serial" "$@"; }
test "$(adb_device shell getprop ro.kernel.qemu | tr -d '\r')" = 1
sim=(xcrun simctl)
if [[ -n "${SPINON_SIM_DEVICE_SET:-}" ]]; then sim+=(--set "$SPINON_SIM_DEVICE_SET"); fi
remote="$(adb_device shell mktemp -d /data/local/tmp/spinon-e08.XXXXXXXX | tr -d '\r')"
[[ "$remote" =~ ^/data/local/tmp/spinon-e08\.[a-zA-Z0-9]{8}$ ]]
cleanup() {
  adb_device shell rm -f "$remote/probe"
  adb_device shell rmdir "$remote"
}
trap cleanup EXIT
adb_device push "$bin/android-startup" "$remote/probe"
adb_device shell chmod 700 "$remote/probe"
for index in 1 2 3; do
  for bundle in vite rspack; do
    for platform in ios android; do
      sample="$platform-$bundle-$index"
      echo "$sample $(date -u +%FT%TZ)" >> "$out/starts.txt"
      if [[ "$platform" = ios ]]; then
        "${sim[@]}" spawn "$device" "$bin/ios-startup" "$bundle" > "$out/$sample.jsonl"
      else
        adb_device shell "$remote/probe" "$bundle" > "$out/$sample.jsonl"
      fi
    done
  done
done
