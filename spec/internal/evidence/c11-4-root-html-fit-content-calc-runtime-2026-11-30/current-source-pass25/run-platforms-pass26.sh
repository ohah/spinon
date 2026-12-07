#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "$0")/../../../../.." && pwd)"
out="$(cd "$(dirname "$0")" && pwd)"
android_apk="$root/platforms/android/app/build/outputs/apk/debug/app-debug.apk"
ios_app="$root/build/spinon/DerivedData/Build/Products/Debug-iphonesimulator/SpinonBootstrap.app"
ios_udid="ACA7BF91-E2D5-4CF7-909A-08D1AD95FF3D"
android_serial="emulator-5554"
cd "$root"

run_logged() {
  local log="$1"
  shift
  if "$@" >"$out/$log" 2>&1; then
    printf 'PASS %s\n' "$log"
  else
    local status=$?
    printf 'FAIL %s (exit %s)\n' "$log" "$status"
    tail -n 80 "$out/$log"
    exit "$status"
  fi
}

run_logged pass26-android-product-build.log mise exec -- env \
  SPINON_ENABLE_C04_RUNTIME_GPU=1 SPINON_ENABLE_C04_RUNTIME_GPU_FIXTURE_TEST=0 \
  bun run build:android
run_logged pass26-android-product-artifact-scan.txt bash \
  "$out/scan-android-product-artifact.sh" "$android_apk"
shasum -a 256 "$android_apk" > "$out/pass26-android-product-apk.sha256"

run_logged pass26-android-fixture-build.log mise exec -- env \
  SPINON_ENABLE_C04_RUNTIME_GPU=1 SPINON_ENABLE_C04_RUNTIME_GPU_FIXTURE_TEST=1 \
  bun run build:android
run_logged pass26-android-fixture-artifact-scan.txt bash \
  "$out/scan-android-fixture-artifact.sh" "$android_apk"
shasum -a 256 "$android_apk" > "$out/pass26-android-fixture-apk.sha256"
run_logged pass26-android-install.log adb -s "$android_serial" install -r "$android_apk"
adb -s "$android_serial" shell am force-stop dev.spinon.bootstrap
adb -s "$android_serial" logcat -c
run_logged pass26-android-launch.log adb -s "$android_serial" shell am start -S -W \
  -n dev.spinon.bootstrap/.MainActivity --ez spinon_c114_fit_content_calc_recovery true
for _ in {1..80}; do
  if adb -s "$android_serial" logcat -d -s SpinonBootstrap:I 2>/dev/null \
      | rg -q 'SPINON_C114_FIT_CONTENT_CALC_RECOVERY status=pass'; then
    break
  fi
  sleep 0.25
done
adb -s "$android_serial" logcat -d -s SpinonBootstrap:I \
  > "$out/pass26-android-app.log"
grep -q 'SPINON_C114_FIT_CONTENT_CALC_RECOVERY status=pass' "$out/pass26-android-app.log"
grep -q 'scenes=4' "$out/pass26-android-app.log"
grep -q 'same_runtime_session=1' "$out/pass26-android-app.log"
adb -s "$android_serial" exec-out screencap -p > "$out/pass26-android-app.png"
printf 'PASS pass26-android-app.log and screenshot\n'

run_logged pass26-ios-product-build.log mise exec -- env \
  SPINON_ENABLE_C04_RUNTIME_GPU=1 SPINON_ENABLE_C04_RUNTIME_GPU_FIXTURE_TEST=0 \
  bun run build:ios-sim
run_logged pass26-ios-product-artifact-scan.txt bash \
  "$out/scan-ios-app-artifact.sh" "$ios_app" negative
shasum -a 256 "$ios_app/SpinonBootstrap" > "$out/pass26-ios-product-app.sha256"

run_logged pass26-ios-fixture-build.log mise exec -- env \
  SPINON_ENABLE_C04_RUNTIME_GPU=1 SPINON_ENABLE_C04_RUNTIME_GPU_FIXTURE_TEST=1 \
  bun run build:ios-sim
run_logged pass26-ios-fixture-artifact-scan.txt bash \
  "$out/scan-ios-app-artifact.sh" "$ios_app" positive
shasum -a 256 "$ios_app/SpinonBootstrap" > "$out/pass26-ios-fixture-app.sha256"
run_logged pass26-ios-install.log xcrun simctl install "$ios_udid" "$ios_app"
xcrun simctl terminate "$ios_udid" dev.spinon.bootstrap >/dev/null 2>&1 || true
xcrun simctl spawn "$ios_udid" log erase --all >/dev/null 2>&1 || true
run_logged pass26-ios-launch.log xcrun simctl launch --terminate-running-process \
  "$ios_udid" dev.spinon.bootstrap --spinon-c114-fit-content-calc-recovery
for _ in {1..80}; do
  if xcrun simctl spawn "$ios_udid" log show --last 2m --style compact \
      --predicate 'process == "SpinonBootstrap" AND eventMessage CONTAINS "SPINON_C114_FIT_CONTENT_CALC_RECOVERY"' 2>/dev/null \
      | rg -q 'status=pass'; then
    break
  fi
  sleep 0.25
done
xcrun simctl spawn "$ios_udid" log show --last 2m --style compact \
  --predicate 'process == "SpinonBootstrap" AND eventMessage CONTAINS "SPINON_C114_FIT_CONTENT_CALC_RECOVERY"' \
  > "$out/pass26-ios-app.log"
grep -q 'status=pass' "$out/pass26-ios-app.log"
grep -q 'scenes=4' "$out/pass26-ios-app.log"
grep -q 'same_runtime_session=1' "$out/pass26-ios-app.log"
xcrun simctl io "$ios_udid" screenshot "$out/pass26-ios-app.png" >/dev/null
printf 'PASS pass26-ios-app.log and screenshot\n'
