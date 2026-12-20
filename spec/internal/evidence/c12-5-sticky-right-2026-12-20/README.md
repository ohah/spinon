# C12.5 · 오른쪽 고정과 자손의 잘림

[검증 계획](../../../../plan/c12-5-sticky-right-mobile.md) · [계약 0082](../../0082-c12-5-sticky-positioning.md) · [Chrome 관측](../../../../tests/fixtures/css/references/c12-5-sticky-right.json) · [앱 스크립트](../../../../tests/fixtures/css/c12/runtime-sticky-positioning-c12-5.js)

안쪽 스크롤이 76px에 도달하면 블록의 왼쪽이 x=167에 고정된다. 250px을 넘으면 일반 배치 위치를 따라 다시 왼쪽으로 움직인다. 아래는 안쪽 가로 이동량만 140px인 마지막 상태다. 오른쪽 고정 예제에는 검은 배경을 명시했다.

| Chrome 159 | Android API 37 ARM64 에뮬레이터 | iOS 26.2 시뮬레이터 |
| --- | --- | --- |
| <img src="chrome.png" alt="브라우저의 비교 화면" width="300"> | <img src="android.png" alt="PixelCopy로 읽은 화면" width="300"> | <img src="ios.png" alt="아이폰 시뮬레이터 전체 화면" width="148"> |

## 이동과 입력

V8이 문서를 만들고 기존 자손 검사를 마친 뒤 [앱의 호스트](../../../../crates/spinon-ffi/src/runtime_gpu/fixtures/c12_5_sticky_host/descendants.rs)가 안팎의 가로·세로 이동량을 지정했다. 두 앱 모두 16개 상태에서 상자 112개의 좌표와 크기가 Chrome과 각각 0.5 CSS px 이내였고, 입력 대상 240개와 스크롤 값이 일치했다.

| 안쪽 가로 이동량 | 고정 상자의 x | 관측 |
| --- | --- | --- |
| 75, 76, 77 | 168, 167, 167 | 부모의 왼쪽 경계에서 떨어져 고정 |
| 140 | 167 | (238,137)은 손자, (239,137)은 고정 블록 |
| 249, 250, 251 | 167, 167, 166 | 원래 배치 위치를 따라 이동 |
| 356 | 61 | 스크롤 끝의 (283,124)는 안쪽 패딩 |
| 76, 0, 140 | 167, 243, 167 | 역방향 이동과 원점 복귀 후 재진입 |

표는 다른 스크롤 값이 0인 경우다. 안쪽 이동량 (140,12)에 바깥 이동량 (16,10)을 조합하면 블록 왼쪽 위가 (151,96)이다.

## 표면 색

[Android 기록](android.log)과 [iOS 기록](ios.log)에 기본·자손·형제·하단·왼쪽·오른쪽 장면의 성공 요약과 두 색상 표본을 남겼다. 고정 장면 옵션 누락과 좌우 동시 지정은 두 앱 모두 거부했다. 오른쪽 장면에서 상자는 16개이며 최종 스크롤 리비전은 15다.

| CSS 위치 | Android PixelCopy | iOS 합성 전 Metal | RGBA |
| --- | --- | --- | --- |
| (221,130) 손자 | (581,342) | (664,391) | 51, 85, 221, 255 |
| (245,130) 잘림 밖의 고정 상자 | (644,342) | (736,391) | 219, 51, 68, 255 |

[비교기](compare.mjs)로 마지막 화면의 CSS 픽셀 중심 93,600곳을 비교했다. 두 앱 모두 Chrome과 차이가 없었다. 고정 블록의 네 색상이 차지하는 2,800곳과 입력 기준 15곳도 따로 확인했다. Android는 945×683 PixelCopy 결과를, iOS는 1206×2622 캡처에서 (63,921)부터 1080×780인 영역을 사용했다. Metal에서 직접 읽은 표본은 위의 두 점이다.

iOS 시스템 로그에서 긴 평가 결과 뒷부분이 생략됐다. [Swift 코드](../../../../platforms/ios/Sources/C0410RuntimeGpuDemo.swift)는 메모리에서 `right_matrix`와 `descendant_matrix`의 성공을 확인해야 성공 요약을 기록한다.

## 재현

[빌드 및 설치본 지문](builds.json)의 기준 커밋은 앱을 빌드할 때의 변경 전 기준이다. [실행에 사용한 파일 지문](sources.sha256)은 모바일 변경을 포함한다. Android APK 내부 파일과 iOS 실행 파일에서 전용 함수, 스크립트, HTML 지문, 실행 옵션과 표본 이름이 검증 빌드에서만 나타났다. 기본 GPU 빌드는 두 `FIXTURE_TEST` 값을 모두 0으로 둔다.

```sh
export SPINON_ENABLE_C04_RUNTIME_GPU=1
export SPINON_ENABLE_C04_RUNTIME_GPU_FIXTURE_TEST=1
export SPINON_ENABLE_C12_5_STICKY_FIXTURE_TEST=1
export CARGO_BUILD_JOBS=1

mise exec -- platforms/android/gradlew -p platforms/android --offline --max-workers=1 --no-daemon :app:assembleDebug
adb -e install -r platforms/android/app/build/outputs/apk/debug/app-debug.apk
adb -e shell am start -S -n dev.spinon.bootstrap/.MainActivity --ez spinon_c125_sticky_fixture true --ez spinon_c125_right true

mise exec -- bun run build:ios-sim
xcrun simctl install booted build/spinon/DerivedData/Build/Products/Debug-iphonesimulator/SpinonBootstrap.app
xcrun simctl launch --terminate-running-process booted dev.spinon.bootstrap --spinon-c125-sticky --spinon-c125-right

node --test tools/css-reference/c12-5-sticky-right-precomparison.test.mjs
node spec/internal/evidence/c12-5-sticky-right-2026-12-20/compare.mjs
shasum -a 256 -c spec/internal/evidence/c12-5-sticky-right-2026-12-20/sources.sha256
```

Android는 SwiftShader, iOS는 iPhone 17 Pro 시뮬레이터를 사용했다. 실제 손가락 입력, 실기기 성능, 모든 중간 화면의 색상과 물리 패널 출력은 측정하지 않았다. Android Gradle 플러그인과 SDK 호환 경고, iOS의 Swift 및 `RawWindowMetalLayer` 중복 심볼 경고가 남았다. 호스트 FFI 검사 202개가 통과했고 모바일 V8 초기화가 필요한 기존 C12.2·C12.3·C12.4 검사 3개는 기본 제외 상태로 두었다.
