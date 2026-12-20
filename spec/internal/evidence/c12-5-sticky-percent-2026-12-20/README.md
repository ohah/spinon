# C12.5 · 스크롤 영역 크기에 따른 고정 거리

[계획](../../../../plan/c12-5-sticky-percent.md) · [계약 0082](../../0082-c12-5-sticky-positioning.md) · [Chrome 관측](../../../../tests/fixtures/css/references/c12-5-sticky-percent.json) · [검증용 JavaScript](../../../../tests/fixtures/css/c12/runtime-sticky-positioning-c12-5.js)

빨간 상자의 위·왼쪽·오른쪽 거리는 25%, 아래는 50%다. 테두리 안쪽의 256×144 CSS px에서 양쪽 패딩을 빼면 기준 크기는 244×132 CSS px이다. 좌우 거리는 각각 61px, 위는 33px, 아래는 66px이다. 부모 콘텐츠 경계 때문에 처음과 끝에서는 고정 위치를 벗어날 수 있다.

| Chrome 159 | Android API 37 ARM64 에뮬레이터 | iOS 26.2 시뮬레이터 |
| --- | --- | --- |
| <img src="chrome.png" alt="Chrome 백분율 고정" width="300"> | <img src="android.png" alt="Android PixelCopy 표면" width="300"> | <img src="ios.png" alt="iPhone 17 Pro 시뮬레이터 화면" width="148"> |

## 안쪽 스크롤에 따른 위치

| 가로·세로 이동량 | 빨간 상자의 왼쪽·위쪽 | 상태 |
| --- | --- | --- |
| 0, 0 | 131, 124 | 부모 콘텐츠 시작점의 제한 |
| 17, 4 | 114, 120 | 오른쪽과 아래쪽에 고정 |
| 144, 104 | 114, 120 | 고정 해제 경계 |
| 145, 105 | 113, 119 | 일반 배치 |
| 166, 109 | 92, 115 | 왼쪽과 위쪽에 고정 |
| 293, 205 | 92, 115 | 부모 콘텐츠의 끝에 도달 |
| 294, 206 | 91, 114 | 부모를 따라 이동 |
| 241, 163 | 92, 115 | 되돌린 뒤 왼쪽과 위쪽에 다시 고정 |

단위는 CSS px다. 바깥 스크롤은 원점으로 두었다. 바깥만 (16,10)만큼 더 옮기면 마지막 위치는 (76,105)가 된다. 스크롤 위치 조합은 22개이고 되돌림을 확인하기 위해 5개를 다시 방문한다. 각 앱에서 V8으로 만든 문서를 [27개 상태로 전환](../../../../crates/spinon-ffi/src/runtime_gpu/fixtures/c12_5_sticky_host/descendants.rs)했다. 상자 216개의 위치와 크기 차이는 항목별 0.5 CSS px 이내였고 실제 이동량과 864곳의 입력 대상은 Chrome과 같았다. 추가 12개 조건과 소수 경계 입력 191곳은 Chrome과 Rust 호스트에서 비교했다.

## 두 앱의 실행 결과

[Android 로그](android.log)와 [iOS 로그](ios.log)에서 고정 경로 누락과 왼쪽 고정 장면 동시 지정이 거부됐다. 기존 10개 장면과 새 장면의 표본을 두 점씩 확인했다. `SPINON_C125_PERCENT`는 기본 자손과 백분율 검사가 모두 성공해야 기록된다. 마지막 장면의 전체 상자는 17개, 스크롤 리비전은 26이다.

| CSS 좌표 | Android PixelCopy | iOS 합성 전 Metal | RGBA |
| --- | --- | --- | --- |
| (141, 126) 손자 | (371, 332) | (424, 379) | 51, 85, 221, 255 |
| (173, 129) 고정 상자 | (455, 340) | (520, 388) | 219, 51, 68, 255 |

마지막 화면의 [비교기](compare.mjs)는 Android PixelCopy의 945×683과 iOS 전체 화면에서 (63,921)부터 1080×780인 영역을 사용한다. 각 화면의 CSS 픽셀 중심 93,600곳이 Chrome과 일치했다. 고정 블록의 네 색상이 차지하는 2,800곳과 입력 지점 32곳도 따로 확인했다. iOS에서 합성 전에 읽은 Metal 표본은 위의 두 점이다.

비교기 검증에는 원본과 분리한 사본을 사용했다. 다른 장면의 화면, 설치본 지문 교체, 기본 빌드에 남은 표본, 결과 누락, 스크롤 축 전환, 표본 뒤바뀜, 충돌 거부 누락과 기대 색상 변경은 양쪽에서 모두 거부됐다. 로그 값을 바꿀 때는 파일 지문도 함께 갱신해 내용 검사가 실제로 동작하는지 확인했다.

## 재현

[빌드와 설치본 지문](builds.json)의 기준 커밋은 모바일 변경 직전이며 [파일 지문](sources.sha256)은 실행한 변경을 포함한다. Android APK 내부 파일과 iOS 실행 파일에서 검증 함수, 스크립트, 백분율 고정 결과 로그, 표본, 실행 옵션, HTML 지문이 검증 빌드에만 들어가는지 확인했다. 기본 GPU 빌드는 두 `FIXTURE_TEST` 값을 모두 0으로 둔다.

```sh
export SPINON_ENABLE_C04_RUNTIME_GPU=1
export SPINON_ENABLE_C04_RUNTIME_GPU_FIXTURE_TEST=1
export SPINON_ENABLE_C12_5_STICKY_FIXTURE_TEST=1
export CARGO_BUILD_JOBS=1

mise exec -- platforms/android/gradlew -p platforms/android --offline --max-workers=1 --no-daemon :app:assembleDebug
adb -e install -r platforms/android/app/build/outputs/apk/debug/app-debug.apk
adb -e shell am start -S -n dev.spinon.bootstrap/.MainActivity --ez spinon_c125_sticky_fixture true --ez spinon_c125_percent true

mise exec -- bun run build:ios-sim
xcrun simctl install booted build/spinon/DerivedData/Build/Products/Debug-iphonesimulator/SpinonBootstrap.app
xcrun simctl launch --terminate-running-process booted dev.spinon.bootstrap --spinon-c125-sticky --spinon-c125-percent

node --test tools/css-reference/c12-5-sticky-percent-precomparison.test.mjs
node spec/internal/evidence/c12-5-sticky-percent-2026-12-20/compare.mjs
shasum -a 256 -c spec/internal/evidence/c12-5-sticky-percent-2026-12-20/sources.sha256
```

Android는 SwiftShader, iOS는 iPhone 17 Pro 시뮬레이터를 사용했다. 실제 손가락 입력, 실기기 성능, 모든 중간 화면의 색상과 물리 패널 출력은 측정하지 않았다. Android Gradle 플러그인과 SDK 호환 경고, iOS의 Swift 진단, `RawWindowMetalLayer` 중복 심볼과 V8 디버그 맵 중복 경고가 남았다. 호스트 FFI 검사 203개가 통과했고 모바일 V8 초기화가 필요한 기존 C12.2·C12.3·C12.4 검사 3개는 기본 제외 상태로 두었다.
