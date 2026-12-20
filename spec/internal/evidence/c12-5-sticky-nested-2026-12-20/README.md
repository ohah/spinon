# C12.5 · 같은 스크롤 영역의 중첩 고정

[비교 계획](../../../../plan/c12-5-sticky-nested.md) · [계약 0082](../../0082-c12-5-sticky-positioning.md) · [Chrome 관측](../../../../tests/fixtures/css/references/c12-5-sticky-nested.json) · [검증용 JavaScript](../../../../tests/fixtures/css/c12/runtime-sticky-positioning-c12-5.js)

빨간 부모가 고정될 때 초록 자식은 이미 고정돼 있다. 나중에 부모가 위로 이동해도 자식은 부모의 아래쪽에 닿을 때까지 고정된다. 아래는 안쪽 세로 이동량 96px, 나머지 이동량 0인 마지막 화면이다. 파란 손자의 오른쪽은 부모가, 아래쪽은 자식이 자른다.

| Chrome 159 | Android API 37 ARM64 에뮬레이터 | iOS 26.2 시뮬레이터 |
| --- | --- | --- |
| <img src="chrome.png" alt="Chrome에서 측정한 중첩 고정" width="300"> | <img src="android.png" alt="PixelCopy로 읽은 Android 표면" width="300"> | <img src="ios.png" alt="iPhone 17 Pro 시뮬레이터 화면" width="148"> |

## 스크롤에 따른 변화

| 안쪽 세로 이동량 | 부모의 상단 | 자식의 상단 | 관측 |
| --- | --- | --- | --- |
| 7, 8, 9 | 111, 110, 109 | 111, 110, 110 | 자식이 먼저 고정 |
| 27, 28, 29 | 91, 90, 90 | 110, 110, 110 | 부모도 고정 |
| 109, 110, 111 | 90, 90, 89 | 110, 110, 110 | 부모가 위로 이동 |
| 143, 144, 145 | 57, 56, 55 | 110, 110, 109 | 자식이 부모 끝에 닿아 함께 이동 |
| 160 | 40 | 94 | 자식과 부모의 아래쪽이 120에서 일치 |

위 표는 바깥 이동량이 0일 때의 CSS px 단위 좌표다. 안쪽이 96이고 바깥이 12이면 부모와 자식의 상단은 각각 78, 98이다. V8이 만든 문서에서 [스크롤 검사](../../../../crates/spinon-ffi/src/runtime_gpu/fixtures/c12_5_sticky_host/descendants.rs)는 매 상태의 실제 이동량과 입력 대상이 정확히 일치하고 상자별 좌표와 크기의 차이가 각각 0.5 CSS px 이하여야 진행한다.

## 실행 근거

[Android 로그](android.log)와 [iOS 로그](ios.log)는 고정 경로 누락, 중첩과 왼쪽 동시 지정, 기본·자손·형제·하단·왼쪽·오른쪽·중첩 장면의 결과를 담았다. 두 앱에서 잘못된 옵션을 거부했고 각 장면이 통과했다. 중첩 장면은 기존 자손 검사와 중첩 검사에 모두 성공해야 `SPINON_C125_NESTED`를 남긴다. 23개 상태의 상자 161개와 입력 414곳을 확인했다. 마지막 장면의 상자는 16개, 스크롤 리비전은 22다.

| CSS 좌표 | Android PixelCopy | iOS 합성 전 Metal | RGBA |
| --- | --- | --- | --- |
| (151,124) 손자 | (397,327) | (454,373) | 51, 85, 221, 255 |
| (151,141) 자식 아래 부모 | (397,371) | (454,424) | 219, 51, 68, 255 |

마지막 화면의 [비교기](compare.mjs)는 Android PixelCopy의 945×683과 iOS 전체 화면에서 (63,921)부터 1080×780인 영역을 사용한다. 각 화면의 CSS 픽셀 중심 93,600곳이 Chrome과 일치했다. 고정 블록의 세 색상이 차지하는 10,400곳과 입력 지점 18곳도 따로 확인했다. iOS에서 합성 전에 읽은 Metal 표본은 위의 두 점이다.

## 재현

[빌드와 설치본 지문](builds.json)의 기준 커밋은 모바일 변경 직전이며 [파일 지문](sources.sha256)은 실행한 변경을 포함한다. Android APK 내부 파일과 iOS 실행 파일에서 검증 함수, 스크립트, 중첩 결과 로그, 표본, 실행 옵션, HTML 지문이 검증 빌드에만 들어가는지 확인했다. 기본 GPU 빌드는 두 `FIXTURE_TEST` 값을 모두 0으로 둔다.

```sh
export SPINON_ENABLE_C04_RUNTIME_GPU=1
export SPINON_ENABLE_C04_RUNTIME_GPU_FIXTURE_TEST=1
export SPINON_ENABLE_C12_5_STICKY_FIXTURE_TEST=1
export CARGO_BUILD_JOBS=1

mise exec -- platforms/android/gradlew -p platforms/android --offline --max-workers=1 --no-daemon :app:assembleDebug
adb -e install -r platforms/android/app/build/outputs/apk/debug/app-debug.apk
adb -e shell am start -S -n dev.spinon.bootstrap/.MainActivity --ez spinon_c125_sticky_fixture true --ez spinon_c125_nested true

mise exec -- bun run build:ios-sim
xcrun simctl install booted build/spinon/DerivedData/Build/Products/Debug-iphonesimulator/SpinonBootstrap.app
xcrun simctl launch --terminate-running-process booted dev.spinon.bootstrap --spinon-c125-sticky --spinon-c125-nested

node --test tools/css-reference/c12-5-sticky-nested-precomparison.test.mjs
node spec/internal/evidence/c12-5-sticky-nested-2026-12-20/compare.mjs
shasum -a 256 -c spec/internal/evidence/c12-5-sticky-nested-2026-12-20/sources.sha256
```

Android는 SwiftShader, iOS는 iPhone 17 Pro 시뮬레이터를 사용했다. 실제 손가락 입력, 실기기 성능, 모든 중간 화면의 색상과 물리 패널 출력은 측정하지 않았다. Android Gradle 플러그인과 SDK 호환 경고, iOS의 Swift 및 `RawWindowMetalLayer` 중복 심볼 경고가 남았다. 호스트 FFI 검사 202개가 통과했고 모바일 V8 초기화가 필요한 기존 C12.2·C12.3·C12.4 검사 3개는 기본 제외 상태로 두었다.
