#!/usr/bin/env bash
# 전용 가상 기기에서 홈 전환 전후를 한 번씩 검사한다.
set -euo pipefail
system=${1:?android 또는 ios}
device=${2:?전용 기기}
app=${3:?앱 빌드 경로}
id=${4:?임시 앱 ID}
out=${5:?새 기록 경로}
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
  [[ -S "${IDB_SOCKET:?전용 소켓}" ]]
  agent=(xcrun simctl --set "$SPINON_SIM_DEVICE_SET")
  [[ "$(plutil -extract CFBundleIdentifier raw "$app/Spinon.app/Info.plist")" == "$id" ]]
  if "${agent[@]}" get_app_container "$device" "$id" app >/dev/null 2>&1; then exit 1; fi
  "${agent[@]}" install "$device" "$app/Spinon.app"
  trap '"${agent[@]}" uninstall "$device" "$id"' EXIT
  container=$("${agent[@]}" get_app_container "$device" "$id" data)
fi
save_stage() {
  local name="$1" file="$dir/$1.txt"
  for ((n=0;n<150;n++)); do
    if [[ "$system" == android ]]; then
      "${agent[@]}" exec-out run-as "$id" cat "files/$name.txt" > "$file" || true
    elif [[ -f "$container/tmp/$name.txt" ]]; then
      cp "$container/tmp/$name.txt" "$file"
    fi
    if [[ -s "$file" ]] && grep -qx done "$file"; then break; fi
    sleep 0.3
  done
  grep -qx done "$file"
  if [[ "$name" == away ]]; then
    grep -qx 'detached -11 0 0' "$file"
  else
    grep -qx ok "$file"
    if [[ "$system" == android ]]; then
      grep -q '^pixelCopy 0 ' "$file"
      "${agent[@]}" exec-out run-as "$id" cat "files/$name.png" > "$dir/$name.png"
    fi
  fi
}
for scale in 1 2; do
  dir="$out/$scale"
  mkdir "$dir"
  if [[ "$system" == android ]]; then
    "${agent[@]}" shell am force-stop "$id"
    "${agent[@]}" shell run-as "$id" rm -f files/stage0.txt files/stage1.txt files/away.txt files/stage0.png files/stage1.png
    "${agent[@]}" shell am start -W -n "$id/dev.spinon.counter.SpinonActivity" --ei scale "$scale"
  else
    if [[ $scale == 2 ]]; then "${agent[@]}" terminate "$device" "$id"; fi
    rm -f "$container/tmp/stage0.txt" "$container/tmp/away.txt" "$container/tmp/stage1.txt"
    "${agent[@]}" launch "$device" "$id" -scale "$scale"
  fi
  save_stage stage0
  if [[ "$system" == android ]]; then
    "${agent[@]}" shell input keyevent KEYCODE_HOME
  else
    env -i PATH="$PATH" USER="$USER" HOME="$HOME" TMPDIR="$TMPDIR" "${IDB:-idb}" --companion "$IDB_SOCKET" ui button HOME
  fi
  save_stage away
  sleep 1
  if [[ "$system" == android ]]; then
    "${agent[@]}" shell am start -W -n "$id/dev.spinon.counter.SpinonActivity"
  else
    "${agent[@]}" launch "$device" "$id"
  fi
  save_stage stage1
  grep -q '^previous -12 ' "$dir/stage1.txt"
done
