#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/../../../.." && pwd)"
evidence_dir="$repo_root/spec/internal/evidence/c11-4-two-fit-mixed-minimum-platform-smoke-2026-12-07"
capture_dir="${SPINON_C114_CAPTURE_DIR:-$evidence_dir}"
android_serial="emulator-5554"
ios_udid="ACA7BF91-E2D5-4CF7-909A-08D1AD95FF3D"
ios_app="$repo_root/build/spinon/DerivedData/Build/Products/Debug-iphonesimulator/SpinonBootstrap.app"
bootstrap_dir="$repo_root/examples/bootstrap"
backup_dir="$(mktemp -d /tmp/spinon-c114-bootstrap.XXXXXX)"
ios_started_by_script=0
original_index_sha="e7ecee32a5c5f645cc90ea7bd0c524caaf9da93fd4c780ff9dbb29d0894dd3b9"
original_app_sha="b87b53883ce838df86412657e1353f8dc90435049eb8ead6ba8fa478ca8a1c32"

cp "$bootstrap_dir/index.html" "$backup_dir/index.html"
cp "$bootstrap_dir/root-app.js" "$backup_dir/root-app.js"

restore_bootstrap() {
  cp "$backup_dir/index.html" "$bootstrap_dir/index.html"
  cp "$backup_dir/root-app.js" "$bootstrap_dir/root-app.js"
  local restored_index_sha restored_app_sha
  restored_index_sha="$(shasum -a 256 "$bootstrap_dir/index.html" | cut -d ' ' -f 1)"
  restored_app_sha="$(shasum -a 256 "$bootstrap_dir/root-app.js" | cut -d ' ' -f 1)"
  [[ "$restored_index_sha" == "$original_index_sha" ]]
  [[ "$restored_app_sha" == "$original_app_sha" ]]
  if [[ "$ios_started_by_script" == 1 ]]; then
    xcrun simctl shutdown "$ios_udid" >/dev/null 2>&1 || true
  fi
}
trap restore_bootstrap EXIT HUP INT TERM

mkdir -p "$capture_dir"

adb -s "$android_serial" wait-for-device
if ! xcrun simctl list devices booted | rg -q "$ios_udid"; then
  xcrun simctl boot "$ios_udid"
  ios_started_by_script=1
fi
xcrun simctl bootstatus "$ios_udid" -b
failures=0

capture_variant() {
  local variant="$1"
  local fixture_dir="$capture_dir/$variant"
  local expected_boxes
  case "$variant" in
    mixed-minimum) expected_boxes=15 ;;
    zero-cap-overflow) expected_boxes=14 ;;
    *) echo "unknown fixture variant: $variant" >&2; return 2 ;;
  esac
  local expected_marker="SPINON_ROOT_HTML_DEFAULT_APP_BOOT status=pass root_app_marker=ready status=0 layout=ready boxes=$expected_boxes"
  cp "$fixture_dir/index.html" "$bootstrap_dir/index.html"
  cp "$fixture_dir/root-app.js" "$bootstrap_dir/root-app.js"

  (cd "$repo_root" && mise exec -- bun run bundle:bootstrap) \
    > "$capture_dir/$variant-bundle.log" 2>&1
  (cd "$repo_root" && SPINON_ENABLE_C04_RUNTIME_GPU=1 mise exec -- bun run build:android) \
    > "$capture_dir/$variant-android-build.log" 2>&1
  adb -s "$android_serial" shell am force-stop dev.spinon.bootstrap
  adb -s "$android_serial" install -r \
    "$repo_root/platforms/android/app/build/outputs/apk/debug/app-debug.apk" \
    > "$capture_dir/$variant-android-install.log" 2>&1
  adb -s "$android_serial" logcat -c
  adb -s "$android_serial" shell am start -W -n dev.spinon.bootstrap/.MainActivity \
    > "$capture_dir/$variant-android-launch.log" 2>&1
  sleep 8
  adb -s "$android_serial" logcat -d -v threadtime \
    | rg 'SPINON_ROOT_HTML|SPINON_C0412|SPINON_BOOTSTRAP_RESULT|FATAL EXCEPTION' \
    > "$capture_dir/$variant-android-markers.log" || true
  adb -s "$android_serial" exec-out screencap -p \
    > "$capture_dir/$variant-android.png"
  if rg -Fq "$expected_marker" \
    "$capture_dir/$variant-android-markers.log"; then
    echo pass > "$capture_dir/$variant-android-status.txt"
  else
    echo fail > "$capture_dir/$variant-android-status.txt"
    failures=1
  fi

  (cd "$repo_root" && SPINON_ENABLE_C04_RUNTIME_GPU=1 mise exec -- bun run build:ios-sim) \
    > "$capture_dir/$variant-ios-build.log" 2>&1
  xcrun simctl terminate "$ios_udid" dev.spinon.bootstrap >/dev/null 2>&1 || true
  xcrun simctl install "$ios_udid" "$ios_app" \
    > "$capture_dir/$variant-ios-install.log" 2>&1
  local ios_launch_started_at
  ios_launch_started_at="$(date '+%Y-%m-%d %H:%M:%S')"
  xcrun simctl launch "$ios_udid" dev.spinon.bootstrap \
    > "$capture_dir/$variant-ios-launch.log" 2>&1
  sleep 8
  xcrun simctl spawn "$ios_udid" log show --style compact --start "$ios_launch_started_at" \
    --predicate 'process == "SpinonBootstrap" AND (eventMessage CONTAINS "SPINON_ROOT_HTML" OR eventMessage CONTAINS "SPINON_C0412" OR eventMessage CONTAINS "SPINON_BOOTSTRAP_RESULT")' \
    > "$capture_dir/$variant-ios-markers.log" 2>&1
  xcrun simctl io "$ios_udid" screenshot "$capture_dir/$variant-ios.png" \
    > "$capture_dir/$variant-ios-screenshot.log" 2>&1
  if rg -Fq "$expected_marker" \
    "$capture_dir/$variant-ios-markers.log"; then
    echo pass > "$capture_dir/$variant-ios-status.txt"
  else
    echo fail > "$capture_dir/$variant-ios-status.txt"
    failures=1
  fi
}

capture_variant mixed-minimum
capture_variant zero-cap-overflow
restore_bootstrap
exit "$failures"
