# R04 · 작은 카운터 비교 앱

Android Views·UIKit, React Native Fabric·Hermes, ReactLynx에 같은 작은 카운터를 구현했다. 스피논 비교 입력은 [React 문서 앱](spinon/App.jsx)이다. [사전 판정](../../plan/r04-counter.md)과 [실행 결과](../../spec/internal/evidence/r04-counter-2026-12-29/README.md)를 함께 본다. 이 예제는 내부 비교용이며 제품에 연결하거나 배포하지 않는다.

## 빌드

macOS ARM64에서 Node 24.20.0과 npm 11.19.0, Xcode 26.2, XcodeGen 2.45.4, Ruby 3.4.9와 CocoaPods 1.16.2를 사용했다. Android는 Temurin 17, Gradle 9.4.1, Android Gradle Plugin 9.2.1, SDK 37, 빌드 도구 37.0.0, NDK 28.2.13676358, CMake 3.22.1을 사용했다. 저장소 루트에서 시작한다. 외부 앱 의존성과 생성 파일은 새 임시 폴더에만 둔다.

```sh
root="$PWD"
out=$(mktemp -d)
mkdir "$out/work"
git archive HEAD:benchmarks/counter | tar -xf - -C "$out/work"
cd "$out/work"
npm ci --ignore-scripts --no-audit --no-fund
npm run lynx
cd android
gradle --no-daemon --max-workers 5 :views:assembleRelease :app:assembleRelease :lynx:assembleRelease :observer:assembleRelease
cd ../ios
xcodegen generate
pod install --deployment
for name in NativeCounter FabricCounter LynxCounter
do
  xcodebuild -workspace Counters.xcworkspace -scheme "$name" -configuration Release \
    -sdk iphonesimulator -destination 'generic/platform=iOS Simulator' \
    -derivedDataPath "$out/derived" ARCHS=arm64 ONLY_ACTIVE_ARCH=YES CODE_SIGNING_ALLOWED=NO
done
cd "$root"
for os in android ios
do
  node packages/cli/src/main.mjs build --platform "$os" --project benchmarks/counter/spinon --out "$out/spinon-$os"
done
```

[React Native 통합 안내](https://reactnative.dev/docs/integration-with-existing-apps)와 0.89.1 템플릿의 도구 조합을 사용한다. 빌드 때 Metro가 번들을 만들고 앱의 첫 렌더에서 Fabric과 Hermes 실행 조건을 확인한다. [Lynx 통합 안내](https://lynxjs.org/guide/start/integrate-with-existing-apps)에 따라 두 플랫폼 모두 4.3.0으로 고정했다. Rspeedy 0.19.6, ReactLynx 0.130.2의 같은 main.lynx.bundle을 두 앱에 넣는다. Android는 ARM64만 포함하며 전용 AVD 설치용 디버그 키로 릴리스 APK를 서명한다. iOS는 시뮬레이터용이다. 이 서명과 바이너리로 앱을 배포하지 않는다.

## 전용 가상 기기에서 확인

Android 17 API 37.1의 1080×2400, 420dpi AVD와 iPhone 17 Pro iOS 26.2 Simulator를 사용한다. 다른 시험 앱이 없는 새 기기에서 시작한다. avd는 emulator 일련번호, udid는 별도 SPINON_SIM_DEVICE_SET에 속한 부팅된 기기다. IDB_SOCKET은 그 기기 전용 idb_companion의 소켓이다. 스피논 자체의 빌드 환경은 [루트 안내](../../README.md)를 따른다.

```sh
android="$out/work/android"
ios="$out/derived/Build/Products/Release-iphonesimulator"
for module in views app lynx observer
do
  adb -s "$avd" install "$android/$module/build/outputs/apk/release/$module-release.apk"
done
adb -s "$avd" install "$out/spinon-android/Spinon.apk"
for name in NativeCounter FabricCounter LynxCounter
do
  xcrun simctl --set "$SPINON_SIM_DEVICE_SET" install "$udid" "$ios/$name.app"
done
xcrun simctl --set "$SPINON_SIM_DEVICE_SET" install "$udid" "$out/spinon-ios/Spinon.app"
mkdir -p "$out/records/android" "$out/records/ios"
for app in views fabric lynx spinon
do
  a="$android"
  i="$ios"
  if test "$app" = spinon
  then
    a="$out/spinon-android"
    i="$out/spinon-ios"
  fi
  node benchmarks/counter/collect.mjs android "$avd" "$app" "$a" "$out/records/android/$app"
  node benchmarks/counter/collect.mjs ios "$udid" "$app" "$i" "$out/records/ios/$app"
done
node benchmarks/counter/verify.mjs "$out/records"
```

[수집기](collect.mjs)는 지정한 시험 앱의 바이너리가 설치된 버전과 일치하는지 확인하고 새 프로세스로 시작한다. Android에서는 별도 observer가 UiAutomation으로 터치 탐색을 요청한다. 접근성 트리를 읽은 후 탐색이 꺼졌을 때만 일반 탭을 보낸다. 탐색이 이미 사용 중이거나 대상이 바뀌면 중단한다. 화면의 Count와 Item은 앱이 그리며 검사기는 값을 주입하지 않는다. [검사기](verify.mjs)는 수집기와 독립적으로 숫자·행·클릭·위치와 PNG를 다시 대조한다.
