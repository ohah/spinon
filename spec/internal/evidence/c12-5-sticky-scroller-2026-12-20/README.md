# C12.5 · 고정 블록 안의 독립 스크롤

[비교 계획](../../../../plan/c12-5-sticky-scroller.md) · [계약 0082](../../0082-c12-5-sticky-positioning.md) · [Chrome 관측](../../../../tests/fixtures/css/references/c12-5-sticky-scroller.json) · [검증용 JavaScript](../../../../tests/fixtures/css/c12/runtime-sticky-positioning-c12-5.js)

빨간 부모가 위쪽에 고정된 후 초록 자식의 내용을 가로 36px, 세로 10px 스크롤했다. 파란 손자만 왼쪽 위로 이동한다. 보라색 테두리와 주황색 형제는 그대로 남는다. 부모의 오른쪽 경계는 자식의 테두리 안쪽까지 잘라낸다.

| Chrome 159 | Android API 37 ARM64 에뮬레이터 | iOS 26.2 시뮬레이터 |
| --- | --- | --- |
| <img src="chrome.png" alt="Chrome 독립 스크롤" width="300"> | <img src="android.png" alt="Android PixelCopy 표면" width="300"> | <img src="ios.png" alt="iPhone 17 Pro 시뮬레이터 화면" width="148"> |

## 스크롤에 따른 변화

| 바깥 y | 안쪽 y | 자식 x, y | 부모와 자식 상단 | 손자 x, y | 형제 상단 |
| --- | --- | --- | --- | --- | --- |
| 0 | 0 | 0, 0 | 118 | 58, 138 | 168 |
| 0 | 96 | 0, 0 | 90 | 58, 110 | 140 |
| 0 | 96 | 20, 0 | 90 | 38, 110 | 140 |
| 0 | 96 | 58, 58 | 90 | 0, 52 | 140 |
| 12 | 96 | 58, 58 | 78 | 0, 40 | 128 |
| 0 | 160 | 36, 10 | 40 | 22, 50 | 90 |
| 0 | 96 | 36, 10 | 90 | 22, 100 | 140 |

표의 수치는 CSS px다. 두 앱의 V8이 만든 문서에서 [스크롤 검사](../../../../crates/spinon-ffi/src/runtime_gpu/fixtures/c12_5_sticky_host/descendants.rs)는 이동량과 입력 대상이 정확히 일치하고 상자별 좌표와 크기가 각각 0.5 CSS px 이내일 때 통과한다. 23개 상태의 상자 161개와 입력 552곳을 확인했다. 마지막 상태에서 (35, 124)는 자식의 테두리, (36, 124)는 손자, (164, 124)는 바깥 구역, (52, 140)은 형제다.

## 실행 근거

[Android 로그](android.log)와 [iOS 로그](ios.log)에서 고정 경로 누락, 왼쪽 고정과 독립 스크롤 동시 지정은 거부됐다. 기본·자손·형제·하단·왼쪽·오른쪽·중첩·독립 스크롤 장면을 각각 실행했다. 두 앱은 기존 자손 검사와 독립 스크롤 검사를 모두 통과한 경우에만 `SPINON_C125_SCROLLER`를 기록한다. 마지막 장면의 상자는 16개, 스크롤 리비전은 22다.

| CSS 좌표 | Android PixelCopy | iOS 합성 전 Metal | RGBA |
| --- | --- | --- | --- |
| (52, 124) 손자 | (137, 327) | (157, 373) | 51, 85, 221, 255 |
| (52, 145) 형제 | (137, 382) | (157, 436) | 255, 184, 51, 255 |

마지막 화면의 [비교기](compare.mjs)는 Android PixelCopy의 945×683과 iOS 전체 화면에서 (63,921)부터 1080×780인 영역을 사용한다. 각 화면의 CSS 픽셀 중심 93,600곳이 Chrome과 일치했다. 고정 블록의 다섯 색상이 차지하는 10,400곳과 입력 지점 24곳도 따로 확인했다. iOS에서 합성 전에 읽은 Metal 표본은 위의 두 점이다.

## 재현

[빌드와 설치본 지문](builds.json)의 기준 커밋은 모바일 변경 직전이며 [파일 지문](sources.sha256)은 실행한 변경을 포함한다. Android APK 내부 파일과 iOS 실행 파일에서 검증 함수, 스크립트, 독립 스크롤 결과 로그, 표본, 실행 옵션, HTML 지문이 검증 빌드에만 들어가는지 확인했다. 기본 GPU 빌드는 두 `FIXTURE_TEST` 값을 모두 0으로 둔다.

```sh
export SPINON_ENABLE_C04_RUNTIME_GPU=1
export SPINON_ENABLE_C04_RUNTIME_GPU_FIXTURE_TEST=1
export SPINON_ENABLE_C12_5_STICKY_FIXTURE_TEST=1
export CARGO_BUILD_JOBS=1

mise exec -- platforms/android/gradlew -p platforms/android --offline --max-workers=1 --no-daemon :app:assembleDebug
adb -e install -r platforms/android/app/build/outputs/apk/debug/app-debug.apk
adb -e shell am start -S -n dev.spinon.bootstrap/.MainActivity --ez spinon_c125_sticky_fixture true --ez spinon_c125_scroller true

mise exec -- bun run build:ios-sim
xcrun simctl install booted build/spinon/DerivedData/Build/Products/Debug-iphonesimulator/SpinonBootstrap.app
xcrun simctl launch --terminate-running-process booted dev.spinon.bootstrap --spinon-c125-sticky --spinon-c125-scroller

node --test tools/css-reference/c12-5-sticky-scroller-precomparison.test.mjs
node spec/internal/evidence/c12-5-sticky-scroller-2026-12-20/compare.mjs
shasum -a 256 -c spec/internal/evidence/c12-5-sticky-scroller-2026-12-20/sources.sha256
```

Android는 SwiftShader, iOS는 iPhone 17 Pro 시뮬레이터를 사용했다. 실제 손가락 입력, 실기기 성능, 모든 중간 화면의 색상과 물리 패널 출력은 측정하지 않았다. Android Gradle 플러그인과 SDK 호환 경고, iOS의 Swift 및 `RawWindowMetalLayer` 중복 심볼 경고가 남았다. 호스트 FFI 검사 203개가 통과했고 모바일 V8 초기화가 필요한 기존 C12.2·C12.3·C12.4 검사 3개는 기본 제외 상태로 두었다.
