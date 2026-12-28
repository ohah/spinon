#!/bin/sh
# XCTest가 인식하는 별도 Simulator에만 설치한다.
set -eu
dev=$1
build=$2
out=$3
here=$(cd "$(dirname "$0")" && pwd)
xcrun simctl list devices | grep -F "($dev) (Booted)" >/dev/null
id=$(node -e 'const v=JSON.parse(require("fs").readFileSync(process.argv[1])); if(v.dev!==false || v.app!=="Spinon.app" || !/^dev\.spinon\.preview\.p[a-f0-9]{16}$/.test(v.id))process.exit(1);console.log(v.id)' "$build/preview.json")
test "$(plutil -extract CFBundleIdentifier raw "$build/Spinon.app/Info.plist")" = "$id"
apps=$(xcrun simctl listapps "$dev")
if printf '%s' "$apps" | grep -F "$id" >/dev/null; then exit 1; fi
mkdir -m 700 "$out"
mkdir "$out/Tests"
sed 's/Rotation/Touch/g;s/dev.spinon.rotation/dev.spinon.touch/' "$here/../rotation/project.yml" >"$out/project.yml"
sed "s/SPINON_TEST_APP/$id/" "$here/Touch.swift" >"$out/Tests/Touch.swift"
xcrun simctl install "$dev" "$build/Spinon.app"
trap 'xcrun simctl uninstall "$dev" "$id"' EXIT
cd "$out"
xcodegen generate
xcodebuild -project Touch.xcodeproj -scheme Touch -destination "platform=iOS Simulator,id=$dev" \
    -derivedDataPath "$out/derived" -parallel-testing-enabled NO -disableAutomaticPackageResolution \
    -skipPackageUpdates test >result.log 2>&1
grep -q 'Executed 1 test, with 0 failures' result.log
grep '^SPINON_TOUCH ' result.log >observation.txt
cat observation.txt
