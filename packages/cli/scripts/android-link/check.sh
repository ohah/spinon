#!/bin/sh
# 이 스크립트가 설치한 검사 패키지와 출석 기록 앱만 종료 시 제거한다.
set -eu
serial=$1
build=$2
out=$3
case ${4:-} in "") lists=false;; --lists) lists=true;; --titles) lists=title;; --title-reset) lists=reset;; --button-name) lists=button;; *) exit 2;; esac
case "$serial" in emulator-*) ;; *) exit 2;; esac
sdk=${ANDROID_SDK_ROOT:-"$HOME/Library/Android/sdk"}
bt="$sdk/build-tools/36.0.0"
jar="$sdk/platforms/android-36/android.jar"
dir=$(cd "$(dirname "$0")" && pwd)
test -f "$build/Spinon.apk"
id=$(node -e 'const p=JSON.parse(require("fs").readFileSync(process.argv[1])); if(p.dev!==false || p.app!=="Spinon.apk" || !/^dev\.spinon\.preview\.p[a-f0-9]{16}$/.test(p.id)) process.exit(1);console.log(p.id)' "$build/preview.json")
resolved=$("$bt/aapt" dump badging "$build/Spinon.apk" | sed -n "s/^package: name='\([^']*\)'.*/\1/p")
test "$id" = "$resolved"
device() { "$sdk/platform-tools/adb" -s "$serial" "$@"; }
inspector=dev.spinon.record.inspect
test "$(device shell getprop ro.kernel.qemu | tr -d '\r')" = 1
test -z "$(device shell pm list packages "$inspector")"
test -z "$(device shell pm list packages "$id")"
mkdir -m 700 "$out"
mkdir "$out/classes"
javac --release 17 -classpath "$jar" -d "$out/classes" "$dir/Inspector.java"
"$bt/d8" --lib "$jar" --min-api 30 --output "$out" "$out"/classes/dev/spinon/record/inspect/*.class
"$bt/aapt" package -I "$jar" -M "$dir/AndroidManifest.xml" -F "$out/base.apk"
(
  cd "$out"
  "$bt/aapt" add base.apk classes.dex
  "$bt/zipalign" -f 4 base.apk aligned.apk
  keytool -genkeypair -keystore test.p12 -alias temporary -keyalg RSA -keysize 2048 -storepass android -validity 1 -dname CN=SpinonRecord
  "$bt/apksigner" sign --ks test.p12 --ks-pass pass:android --out Inspector.apk aligned.apk
  rm test.p12
)
installed=no
cleanup() {
  failed=0
  if [ "$installed" = yes ]; then device uninstall "$id" || failed=1; fi
  device uninstall "$inspector" || failed=1
  test "$failed" = 0
}
device install --no-incremental "$out/Inspector.apk"
trap cleanup EXIT
device install --no-incremental "$build/Spinon.apk"
installed=yes
device shell am start -W -n "$id/dev.spinon.counter.SpinonActivity"
device shell am instrument -w -e lists "$lists" -e target "$id" "$inspector/.Inspector" > "$out/observation.txt"
sed -i.bak 's/[[:space:]]*$//' "$out/observation.txt"
cat "$out/observation.txt"
if [ "$lists" = button ]; then
  device shell dumpsys window | grep 'mCurrentFocus=' | grep -F "$id/" >/dev/null
  device exec-out screencap -p >"$out/end.png"
fi
grep -q 'INSTRUMENTATION_RESULT: observation=' "$out/observation.txt"
grep -q '^INSTRUMENTATION_CODE: 0' "$out/observation.txt"
