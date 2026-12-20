# C12.5 · 움직이는 스크롤 영역 안의 고정 요소

[비교 계획](../../../../plan/c12-5-sticky-inner.md) · [계약 0082](../../0082-c12-5-sticky-positioning.md) · [Chrome 관측](../../../../tests/fixtures/css/references/c12-5-sticky-inner.json) · [검증용 JavaScript](../../../../tests/fixtures/css/c12/runtime-sticky-positioning-c12-5.js)

빨간 블록이 화면 위쪽에 고정된 뒤 파란 영역을 위로 스크롤했다. 보라색 요소는 파란 영역의 상단에서 출발해 y=102에 멈춘다. 부모인 파란 영역의 아래쪽 경계에 닿으면 다시 함께 올라간다. 초록색 자손은 보라색 요소의 경계에서 잘린다.

| Chrome 159 | Android API 37 ARM64 에뮬레이터 | iOS 26.2 시뮬레이터 |
| --- | --- | --- |
| <img src="chrome.png" alt="Chrome 안쪽 고정" width="300"> | <img src="android.png" alt="Android PixelCopy 표면" width="300"> | <img src="ios.png" alt="iPhone 17 Pro 시뮬레이터 화면" width="148"> |

## 스크롤과 고정 위치

| 바깥 y | 안쪽 y | 자식 x, y | 빨간 블록 상단 | 파란 부모 x, y | 보라색 고정 요소 x, y |
| --- | --- | --- | --- | --- | --- |
| 0 | 0 | 0, 0 | 118 | 58, 138 | 58, 138 |
| 0 | 96 | 0, 7 | 90 | 58, 103 | 58, 103 |
| 0 | 96 | 0, 8 | 90 | 58, 102 | 58, 102 |
| 0 | 96 | 0, 9 | 90 | 58, 101 | 58, 102 |
| 0 | 96 | 58, 74 | 90 | 0, 36 | 0, 102 |
| 0 | 96 | 58, 75 | 90 | 0, 35 | 0, 101 |
| 12 | 96 | 36, 30 | 78 | 22, 68 | 22, 90 |
| 0 | 96 | 36, 30 | 90 | 22, 80 | 22, 102 |

표의 단위는 CSS px다. 두 앱에서 V8으로 만든 문서에 [스크롤 검사](../../../../crates/spinon-ffi/src/runtime_gpu/fixtures/c12_5_sticky_host/descendants.rs)를 적용했다. 앱마다 27개 상태에서 상자 270개의 좌표와 크기를 항목별 0.5 CSS px 이내로 대조했다. 스크롤 이동량과 756곳의 입력 대상은 Chrome과 정확히 일치했다. 마지막 상태에서 (52, 121)은 초록 자손, (52, 122)는 파란 부모, (149, 114)는 보라색 요소, (150, 114)는 파란 부모다.

## 두 앱의 실행 결과

[Android 로그](android.log)와 [iOS 로그](ios.log)에서 고정 경로 누락과 왼쪽 고정 장면의 동시 지정이 각각 거부됐다. 기존 8개 장면과 새 장면에서 표본을 두 점씩 확인했다. 안쪽 고정의 성공 로그 `SPINON_C125_INNER`는 기본 자손 검사와 새 장면의 검사가 모두 성공해야 기록된다. 마지막 장면의 전체 상자는 19개, 스크롤 리비전은 26이다.

| CSS 좌표 | Android PixelCopy | iOS 합성 전 Metal | RGBA |
| --- | --- | --- | --- |
| (52, 115) 초록 자손 | (137, 303) | (157, 346) | 18, 170, 136, 255 |
| (52, 129) 파란 부모 | (137, 340) | (157, 388) | 51, 85, 221, 255 |

마지막 화면의 [비교기](compare.mjs)는 Android PixelCopy의 945×683과 iOS 전체 화면에서 (63,921)부터 1080×780인 영역을 사용한다. 각 화면의 CSS 픽셀 중심 93,600곳이 Chrome과 일치했다. 고정 블록의 여섯 색상이 차지하는 10,400곳과 입력 지점 28곳도 따로 확인했다. iOS에서 합성 전에 읽은 Metal 표본은 위의 두 점이다.

비교기 검증에는 원본과 분리한 사본을 사용했다. 다른 장면의 화면, 설치본 지문 교체, 기본 빌드에 남은 표본, 결과 누락, 스크롤 축 전환, 표본 뒤바뀜, 충돌 거부 누락과 기대 색상 변경은 양쪽에서 모두 거부됐다. 로그 값을 바꿀 때는 파일 지문도 함께 갱신해 내용 검사가 실제로 동작하는지 확인했다.

## 재현

[빌드와 설치본 지문](builds.json)의 기준 커밋은 모바일 변경 직전이며 [파일 지문](sources.sha256)은 실행한 변경을 포함한다. Android APK 내부 파일과 iOS 실행 파일에서 검증 함수, 스크립트, 안쪽 고정 결과 로그, 표본, 실행 옵션, HTML 지문이 검증 빌드에만 들어가는지 확인했다. 기본 GPU 빌드는 두 `FIXTURE_TEST` 값을 모두 0으로 둔다.

```sh
export SPINON_ENABLE_C04_RUNTIME_GPU=1
export SPINON_ENABLE_C04_RUNTIME_GPU_FIXTURE_TEST=1
export SPINON_ENABLE_C12_5_STICKY_FIXTURE_TEST=1
export CARGO_BUILD_JOBS=1

mise exec -- platforms/android/gradlew -p platforms/android --offline --max-workers=1 --no-daemon :app:assembleDebug
adb -e install -r platforms/android/app/build/outputs/apk/debug/app-debug.apk
adb -e shell am start -S -n dev.spinon.bootstrap/.MainActivity --ez spinon_c125_sticky_fixture true --ez spinon_c125_inner true

mise exec -- bun run build:ios-sim
xcrun simctl install booted build/spinon/DerivedData/Build/Products/Debug-iphonesimulator/SpinonBootstrap.app
xcrun simctl launch --terminate-running-process booted dev.spinon.bootstrap --spinon-c125-sticky --spinon-c125-inner

node --test tools/css-reference/c12-5-sticky-inner-precomparison.test.mjs
node spec/internal/evidence/c12-5-sticky-inner-2026-12-20/compare.mjs
shasum -a 256 -c spec/internal/evidence/c12-5-sticky-inner-2026-12-20/sources.sha256
```

Android는 SwiftShader, iOS는 iPhone 17 Pro 시뮬레이터를 사용했다. 실제 손가락 입력, 실기기 성능, 모든 중간 화면의 색상과 물리 패널 출력은 측정하지 않았다. Android Gradle 플러그인과 SDK 호환 경고, iOS의 Swift 진단, `RawWindowMetalLayer` 중복 심볼과 V8 디버그 맵 중복 경고가 남았다. 호스트 FFI 검사 203개가 통과했고 모바일 V8 초기화가 필요한 기존 C12.2·C12.3·C12.4 검사 3개는 기본 제외 상태로 두었다.
