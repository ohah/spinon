# C12.5 · 패딩과 테두리가 있는 고정 블록

[계획](../../../../plan/c12-5-sticky-box-edges.md) · [계약 0082](../../0082-c12-5-sticky-positioning.md) · [Chrome 관측](../../../../tests/fixtures/css/references/c12-5-sticky-box-edges.json) · [검증용 JavaScript](../../../../tests/fixtures/css/c12/runtime-sticky-positioning-c12-5.js)

고정 블록의 바깥 크기는 120×48 CSS px이다. 안쪽 스크롤을 (241,163)으로 옮기면 상자의 왼쪽 위가 (39,90)에 놓인다. 왼쪽 테두리 2px와 패딩 8px, 위 테두리 2px와 패딩 4px를 지나 (49,96)에서 자식이 시작된다. 오른쪽과 아래 테두리 두께는 4px이다.

| Chrome 159 | Android API 37 ARM64 에뮬레이터 | iOS 26.2 시뮬레이터 |
| --- | --- | --- |
| <img src="chrome.png" alt="Chrome 테두리 고정" width="300"> | <img src="android.png" alt="Android PixelCopy 표면" width="300"> | <img src="ios.png" alt="iPhone 17 Pro 시뮬레이터 화면" width="148"> |

## 스크롤과 입력

각 앱에서 V8으로 만든 문서를 [27개 상태로 전환](../../../../crates/spinon-ffi/src/runtime_gpu/fixtures/c12_5_sticky_host/descendants.rs)했다. 상자 216개의 위치와 크기 차이는 항목별 0.5 CSS px 이내였고 실제 이동량과 864곳의 입력 대상은 Chrome과 같았다. 마지막에 (39,100)과 (48,96)은 고정 상자, (49,96)은 자식, (107,106)은 손자였다. 주 장면 이외의 10개 조건은 Chrome과 Rust 호스트에서 비교했다.

## 두 앱의 실행 결과

[Android 로그](android.log)와 [iOS 로그](ios.log)에서 고정 경로 누락과 왼쪽 고정 장면 동시 지정이 거부됐다. 기존 12개 장면과 새 장면의 표본을 두 점씩 확인했다. `SPINON_C125_EDGES`는 기본 자손과 테두리 고정 검사가 모두 성공해야 기록된다. 마지막 장면의 전체 상자는 17개, 스크롤 리비전은 26이다.

| CSS 좌표 | Android PixelCopy | iOS 합성 전 Metal | RGBA |
| --- | --- | --- | --- |
| (39, 100) 왼쪽 테두리 | (103, 264) | (118, 301) | 98, 52, 182, 255 |
| (107, 106) 손자 | (282, 279) | (322, 319) | 51, 85, 221, 255 |

마지막 화면의 [비교기](compare.mjs)는 Android PixelCopy의 945×683과 iOS 전체 화면에서 (63,921)부터 1080×780인 영역을 사용한다. 각 화면의 CSS 픽셀 중심 93,600곳이 Chrome과 일치했다. 고정 블록의 다섯 색상이 차지하는 5,760곳과 입력 지점 32곳도 따로 확인했다. iOS에서 합성 전에 읽은 Metal 표본은 위의 두 점이다.

비교기 검증에는 원본과 분리한 사본을 사용했다. 다른 장면의 화면, 설치본 지문 교체, 기본 빌드에 남은 표본, 결과 누락, 스크롤 축 전환, 표본 뒤바뀜, 충돌 거부 누락과 기대 색상 변경은 양쪽에서 모두 거부됐다. 로그 값을 바꿀 때는 파일 지문도 함께 갱신해 내용 검사가 실제로 동작하는지 확인했다.

## iOS에서 제출이 취소된 경우

첫 실행의 내부 스크롤 장면에서 새 화면이 요청되자 wgpu가 이전 프레임의 표본 요청을 폐기했다. Swift에 요청이 남아 다음 그리기에서 표본을 받지 못했다. [그리기 결과](../../../../crates/spinon-ffi/src/runtime_gpu/renderer.rs)에 폐기 여부를 표시하고 [iOS 검증 경로](../../../../platforms/ios/Sources/C0410RuntimeGpuDemo.swift)에서만 재요청을 처리한다.

[기록](superseded.log)의 `initial`은 처음 관측한 실패다. 아래 세 경우는 별도 시뮬레이터 빌드에서 내부 스크롤 장면의 표본이 요청된 뒤 취소를 강제로 유발했다. 발생 빈도를 추정하는 자료로 사용할 수 없다.

| 구간 | 재현 조건 | 결과 |
| --- | --- | --- |
| `before` | 그리기 전에 한 번 중단 | 대기 요청 1개를 유지해 두 점 일치 |
| `once` | wgpu가 현재 프레임인지 확인할 때 한 번 거부 | 폐기 후 한 번 새로 요청해 두 점 일치 |
| `limit` | 제출 취소 반복 | 최초 시도와 재시도 세 번 후 오류로 종료 |

취소 유발 코드를 뺀 [첫 빌드의 실행 기록](environment.log)에서 새 장면의 환경 요청 순번 8이 10으로 교체돼 이전 요청이 거부됐다. 색상은 일치했지만 이전 요청이 큐 실패로 기록됐다. 활성 요청과 같은 순번의 오류를 숨기지 않도록 고정 검증 경로에서 교체 여부를 확인한다. [Swift 분기 검사](../../../../tools/css-reference/c12-5-sticky-ios-readback.test.mjs)는 현재 요청의 실패, 다른 오류 코드, 표면 교체와 재시도 한도를 검사한다. 최종 빌드에서 전체 장면을 다시 실행했다. 각 로그는 요청·그리기·표본과 결과를 발췌했다. 로그의 파일 지문은 발췌 전 원본을 기준으로 한다.

## 재현

[빌드와 설치본 지문](builds.json)의 기준 커밋은 모바일 변경 직전이며 [파일 지문](sources.sha256)은 실행한 변경을 포함한다. Android APK 내부 파일과 iOS 실행 파일에서 검증 함수, 스크립트, 테두리 고정 결과 로그, 표본, 실행 옵션, HTML 지문이 검증 빌드에만 들어가는지 확인했다. 기본 GPU 빌드는 두 `FIXTURE_TEST` 값을 모두 0으로 둔다.

```sh
export SPINON_ENABLE_C04_RUNTIME_GPU=1
export SPINON_ENABLE_C04_RUNTIME_GPU_FIXTURE_TEST=1
export SPINON_ENABLE_C12_5_STICKY_FIXTURE_TEST=1
export CARGO_BUILD_JOBS=1

mise exec -- platforms/android/gradlew -p platforms/android --offline --max-workers=1 --no-daemon :app:assembleDebug
adb -e install -r platforms/android/app/build/outputs/apk/debug/app-debug.apk
adb -e shell am start -S -n dev.spinon.bootstrap/.MainActivity --ez spinon_c125_sticky_fixture true --ez spinon_c125_edges true

mise exec -- bun run build:ios-sim
xcrun simctl install booted build/spinon/DerivedData/Build/Products/Debug-iphonesimulator/SpinonBootstrap.app
xcrun simctl launch --terminate-running-process booted dev.spinon.bootstrap --spinon-c125-sticky --spinon-c125-edges

node --test tools/css-reference/c12-5-sticky-ios-readback.test.mjs tools/css-reference/c12-5-sticky-box-edges-precomparison.test.mjs
node spec/internal/evidence/c12-5-sticky-box-edges-2026-12-20/compare.mjs
shasum -a 256 -c spec/internal/evidence/c12-5-sticky-box-edges-2026-12-20/sources.sha256
```

Android는 SwiftShader, iOS는 iPhone 17 Pro 시뮬레이터를 사용했다. 실제 손가락 입력, 실기기 성능, 모든 중간 화면의 색상과 물리 패널 출력은 측정하지 않았다. Android Gradle 플러그인과 SDK 호환 경고, iOS의 Swift 진단, `RawWindowMetalLayer` 중복 심볼과 V8 디버그 맵 중복 경고가 남았다. 호스트 FFI 검사 203개가 통과했고 모바일 V8 초기화가 필요한 기존 C12.2·C12.3·C12.4 검사 3개는 기본 제외 상태로 두었다.
