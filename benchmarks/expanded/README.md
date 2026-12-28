# U12 · 목록과 글, 계산 전환 비교

[판정 기준](../../plan/u12-expanded.md)과 [수집 결과](../../spec/internal/evidence/u12-expanded-2026-12-29/README.md)를 함께 본다. 네 구현의 같은 버튼을 누른 뒤 운영체제가 읽어 주는 행과 실제 화면을 확인한다. 안드로이드와 iOS의 수집 비용이 다르므로 이 시간으로 앱이나 플랫폼의 순위를 정하지 않는다.

## 입력과 빌드

[R04](../counter/README.md)의 버전, SDK와 별도 가상 기기를 사용한다. 전용 Android 17 API 37.1 ARM64 AVD(1080×2400, 420dpi)와 iPhone 17 Pro iOS 26.2 Simulator에 다른 비교 앱이나 미리보기 앱이 없는 상태에서 시작한다. 아래에서 avd와 udid는 각각의 기기 번호다. SPINON_SIM_DEVICE_SET과 IDB_SOCKET은 전용 iOS 기기 집합과 idb_companion 소켓을 가리킨다. 루트의 스피논 의존성과 V8은 [빌드 안내](../../README.md)대로 준비한다.

[준비 도구](prepare.mjs)는 새 폴더에 R04 셸과 잠금 파일을 복사하고 UI와 이미지 처리를 바꾼다. Android 관찰기의 시작 대기 조건도 Next로 바꾼다. Fabric, ReactLynx, 스피논은 [같은 JS](workload.js)를 실행한다. 네이티브는 [Java](MainActivity.java)와 [Swift](Counter.swift)로 같은 입력과 계산을 구현한다. 앱은 고정 PNG만 읽는다. 네트워크와 외부 이미지 입력은 사용하지 않는다.

```sh
set -eu
root="$PWD"
out=$(mktemp -d)
node benchmarks/expanded/prepare.mjs "$out/work"
cd "$out/work"
npm ci --ignore-scripts --no-audit --no-fund
npm run lynx
cd android
gradle --no-daemon --max-workers 4 :views:assembleRelease :app:assembleRelease :lynx:assembleRelease :observer:assembleRelease
cd ../ios
xcodegen generate
pod install --deployment
export NODE_BINARY="$(command -v node)"
for name in FabricCounter LynxCounter NativeCounter
do
  xcodebuild -workspace Counters.xcworkspace -scheme "$name" -configuration Release \
    -sdk iphonesimulator -destination 'generic/platform=iOS Simulator' -jobs 6 \
    -derivedDataPath "$out/derived" ARCHS=arm64 ONLY_ACTIVE_ARCH=YES CODE_SIGNING_ALLOWED=NO
done
cd "$root"
for os in android ios
do
  node packages/cli/src/main.mjs build --platform "$os" --project "$out/work/spinon" --out "$out/spinon-$os"
done
```

## 설치와 수집

```sh
for module in views app lynx observer
do
  adb -s "$avd" install "$out/work/android/$module/build/outputs/apk/release/$module-release.apk"
done
adb -s "$avd" install "$out/spinon-android/Spinon.apk"
for name in NativeCounter FabricCounter LynxCounter
do
  xcrun simctl --set "$SPINON_SIM_DEVICE_SET" install "$udid" \
    "$out/derived/Build/Products/Release-iphonesimulator/$name.app"
done
xcrun simctl --set "$SPINON_SIM_DEVICE_SET" install "$udid" "$out/spinon-ios/Spinon.app"
node benchmarks/expanded/run.mjs "$out/records" "$avd" "$udid" "$out/work" "$out/derived" \
  "$out/spinon-android" "$out/spinon-ios"
node benchmarks/expanded/verify.mjs "$out/records"
```

[실행 도구](run.mjs)는 새 출력 폴더만 허용한다. [수집기](../counter/collect.mjs)가 설치된 앱, 프로세스, 전경을 확인한다. Android에서는 관찰기의 터치 탐색 종료를 확인한 뒤 입력한다. [측정 코드](measure.mjs)가 직전 화면에서 읽은 버튼을 누르고 헤더 변화를 확인한다. 실패한 폴더는 남겨 두고 새 폴더로 다시 실행한다. [검사기](verify.mjs)는 3회차 순서, 실행 파일과 번들, 입력과 모든 행, 이미지 다섯 지점, 글자 모양의 반복 일치를 확인한다. 각 동작의 관찰 시간 9개와 중앙값·p95를 출력한다. 초기 실패는 저장 자료 전용 [별도 검사기](verify-initial.mjs)로 확인한다.
