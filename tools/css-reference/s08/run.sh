#!/usr/bin/env bash
# 전용 가상 기기에만 매번 새 앱 ID로 설치한다.
set -euo pipefail
system=${1:?android 또는 ios}
device=${2:?기기}
app=${3:?빌드 경로}
id=${4:?앱 ID}
out=${5:?새 기록 경로}
font_case=${6:-0}
[[ "$font_case" =~ ^[0-3]$ ]]
[[ "$id" =~ ^dev\.spinon\.preview\.p[0-9a-f]{16}$ ]]
mkdir "$out"
if [[ "$system" == android ]]; then
  [[ "$device" =~ ^emulator-[0-9]+$ ]]
  agent=(adb -s "$device")
  names=$("${agent[@]}" shell pm list packages "$id")
  [[ -z "$names" ]]
  "${agent[@]}" install "$app/Spinon.apk"
  trap '"${agent[@]}" uninstall "$id"' EXIT
else
  [[ "$system" == ios && -n "${SPINON_SIM_DEVICE_SET:?전용 기기 집합}" ]]
  agent=(xcrun simctl --set "$SPINON_SIM_DEVICE_SET")
  [[ "$(plutil -extract CFBundleIdentifier raw "$app/Spinon.app/Info.plist")" == "$id" ]]
  if "${agent[@]}" get_app_container "$device" "$id" app >/dev/null 2>&1; then exit 1; fi
  "${agent[@]}" install "$device" "$app/Spinon.app"
  trap '"${agent[@]}" uninstall "$device" "$id"' EXIT
  container=$("${agent[@]}" get_app_container "$device" "$id" data)
fi
for scale in 1 2; do
  file="$out/$scale.txt"
  if [[ "$system" == android ]]; then
    "${agent[@]}" shell am force-stop "$id"
    "${agent[@]}" shell run-as "$id" rm -f files/block.txt files/block.png
    "${agent[@]}" shell am start -W -n "$id/dev.spinon.counter.SpinonActivity" --ei scale "$scale" --ei fontCase "$font_case"
  else
    if [[ $scale == 2 ]]; then "${agent[@]}" terminate "$device" "$id"; fi
    rm -f "$container/tmp/block.txt"
    "${agent[@]}" launch "$device" "$id" -scale "$scale" -fontCase "$font_case"
  fi
  for ((n=0;n<150;n++)); do
    if [[ "$system" == android ]]; then
      "${agent[@]}" exec-out run-as "$id" cat files/block.txt > "$file" || true
    elif [[ -f "$container/tmp/block.txt" ]]; then
      cp "$container/tmp/block.txt" "$file"
    fi
    if [[ -s "$file" ]] && grep -qx done "$file"; then break; fi
    sleep 0.3
  done
  grep -qx done "$file" && grep -qx ok "$file" || exit 1
  if [[ "$system" == android ]]; then
    grep -q '^pixelCopy 0 ' "$file"
    "${agent[@]}" exec-out run-as "$id" cat files/block.png > "$out/$scale.png"
  fi
done
