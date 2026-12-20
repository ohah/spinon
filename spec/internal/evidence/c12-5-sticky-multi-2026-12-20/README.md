# C12.5 · 한 요소의 네 방향 고정

[비교 계획](../../../../plan/c12-5-sticky-multi.md) · [계약 0082](../../0082-c12-5-sticky-positioning.md) · [Chrome 관측](../../../../tests/fixtures/css/references/c12-5-sticky-multi.json) · [검증용 JavaScript](../../../../tests/fixtures/css/c12/runtime-sticky-positioning-c12-5.js)

빨간 상자는 왼쪽과 오른쪽에 각각 8px, 위쪽에 8px, 아래쪽에 12px의 거리를 지정했다. 가로는 좌우 자동 여백으로 정렬했다. 처음에는 오른쪽 아래, 마지막 장면에서는 왼쪽 위에 붙는다. 파란 손자가 초록 자식의 오른쪽 밖으로 나간 부분에는 빨간 상자가 보인다.

| Chrome 159 | Android API 37 ARM64 에뮬레이터 | iOS 26.2 시뮬레이터 |
| --- | --- | --- |
| <img src="chrome.png" alt="Chrome 네 방향 고정" width="300"> | <img src="android.png" alt="Android PixelCopy 표면" width="300"> | <img src="ios.png" alt="iPhone 17 Pro 시뮬레이터 화면" width="148"> |

## 안쪽 스크롤에 따른 위치

| 가로·세로 이동량 | 빨간 상자의 왼쪽·위쪽 | 상태 |
| --- | --- | --- |
| 0, 0 | 167, 174 | 오른쪽과 아래쪽에 고정 |
| 91, 50 | 167, 174 | 고정 해제 경계 |
| 92, 51 | 166, 173 | 일반 배치 |
| 219, 134 | 39, 90 | 왼쪽과 위쪽에 고정 |
| 346, 230 | 39, 90 | 부모 콘텐츠의 끝에 도달 |
| 347, 231 | 38, 89 | 부모를 따라 이동 |
| 241, 0 | 39, 174 | 왼쪽과 아래쪽에 고정 |
| 0, 163 | 167, 90 | 오른쪽과 위쪽에 고정 |
| 241, 163 | 39, 90 | 왼쪽과 위쪽에 다시 고정 |

단위는 CSS px다. 표에서는 바깥 스크롤 영역이 원점이다. 바깥을 (16,10)만큼 옮기면 마지막 위치는 (23,80)이 된다. 각 앱에서 V8으로 만든 문서를 [27개 상태로 전환](../../../../crates/spinon-ffi/src/runtime_gpu/fixtures/c12_5_sticky_host/descendants.rs)했다. 상자 216개의 위치와 크기 차이는 항목별 0.5 CSS px 이내였고 실제 이동량과 864곳의 입력 대상은 Chrome과 같았다. 마지막 화면에서 (110,109)는 파란 손자, (111,109)는 빨간 상자, (39,110)은 주황색 형제다. 별도 15개 조합과 경계 충돌은 Chrome과 Rust 호스트에서 비교했다.

## 두 앱의 실행 결과

[Android 로그](android.log)와 [iOS 로그](ios.log)에서 고정 경로 누락과 왼쪽 고정 장면 동시 지정이 거부됐다. 기존 9개 장면과 새 장면의 표본을 두 점씩 확인했다. `SPINON_C125_MULTI`는 기본 자손과 네 방향 검사가 모두 성공해야 기록된다. 마지막 장면의 전체 상자는 17개, 스크롤 리비전은 26이다.

| CSS 좌표 | Android PixelCopy | iOS 합성 전 Metal | RGBA |
| --- | --- | --- | --- |
| (85, 100) 손자 | (224, 264) | (256, 301) | 51, 85, 221, 255 |
| (119, 102) 고정 상자 | (313, 269) | (358, 307) | 219, 51, 68, 255 |

마지막 화면의 [비교기](compare.mjs)는 Android PixelCopy의 945×683과 iOS 전체 화면에서 (63,921)부터 1080×780인 영역을 사용한다. 각 화면의 CSS 픽셀 중심 93,600곳이 Chrome과 일치했다. 고정 블록의 네 색상이 차지하는 2,800곳과 입력 지점 32곳도 따로 확인했다. iOS에서 합성 전에 읽은 Metal 표본은 위의 두 점이다.

비교기 검증에는 원본과 분리한 사본을 사용했다. 다른 장면의 화면, 설치본 지문 교체, 기본 빌드에 남은 표본, 결과 누락, 스크롤 축 전환, 표본 뒤바뀜, 충돌 거부 누락과 기대 색상 변경은 양쪽에서 모두 거부됐다. 로그 값을 바꿀 때는 파일 지문도 함께 갱신해 내용 검사가 실제로 동작하는지 확인했다.

## 재현

[빌드와 설치본 지문](builds.json)의 기준 커밋은 모바일 변경 직전이며 [파일 지문](sources.sha256)은 실행한 변경을 포함한다. Android APK 내부 파일과 iOS 실행 파일에서 검증 함수, 스크립트, 네 방향 고정 결과 로그, 표본, 실행 옵션, HTML 지문이 검증 빌드에만 들어가는지 확인했다. 기본 GPU 빌드는 두 `FIXTURE_TEST` 값을 모두 0으로 둔다.

```sh
export SPINON_ENABLE_C04_RUNTIME_GPU=1
export SPINON_ENABLE_C04_RUNTIME_GPU_FIXTURE_TEST=1
export SPINON_ENABLE_C12_5_STICKY_FIXTURE_TEST=1
export CARGO_BUILD_JOBS=1

mise exec -- platforms/android/gradlew -p platforms/android --offline --max-workers=1 --no-daemon :app:assembleDebug
adb -e install -r platforms/android/app/build/outputs/apk/debug/app-debug.apk
adb -e shell am start -S -n dev.spinon.bootstrap/.MainActivity --ez spinon_c125_sticky_fixture true --ez spinon_c125_multi true

mise exec -- bun run build:ios-sim
xcrun simctl install booted build/spinon/DerivedData/Build/Products/Debug-iphonesimulator/SpinonBootstrap.app
xcrun simctl launch --terminate-running-process booted dev.spinon.bootstrap --spinon-c125-sticky --spinon-c125-multi

node --test tools/css-reference/c12-5-sticky-multi-precomparison.test.mjs
node spec/internal/evidence/c12-5-sticky-multi-2026-12-20/compare.mjs
shasum -a 256 -c spec/internal/evidence/c12-5-sticky-multi-2026-12-20/sources.sha256
```

Android는 SwiftShader, iOS는 iPhone 17 Pro 시뮬레이터를 사용했다. 실제 손가락 입력, 실기기 성능, 모든 중간 화면의 색상과 물리 패널 출력은 측정하지 않았다. Android Gradle 플러그인과 SDK 호환 경고, iOS의 Swift 진단, `RawWindowMetalLayer` 중복 심볼과 V8 디버그 맵 중복 경고가 남았다. 호스트 FFI 검사 203개가 통과했고 모바일 V8 초기화가 필요한 기존 C12.2·C12.3·C12.4 검사 3개는 기본 제외 상태로 두었다.
