# C12.5 · 왼쪽 고정 블록과 자손의 잘림

[검증 계획](../../../../plan/c12-5-sticky-left-mobile.md) · [계약 0082](../../0082-c12-5-sticky-positioning.md) · [Chrome 관측](../../../../tests/fixtures/css/references/c12-5-sticky-left.json) · [앱에서 실행한 JavaScript](../../../../tests/fixtures/css/c12/runtime-sticky-positioning-c12-5.js)

스크롤 영역의 왼쪽 경계는 28px이다. 패딩 6px과 `left:8px`을 더한 42px에서 상자가 멈춘다. 안쪽 스크롤이 226px을 지나면 부모 콘텐츠의 오른쪽 가장자리와 함께 왼쪽으로 움직인다. 마지막 상태는 안쪽 가로 스크롤 112px, 다른 세 값은 0이다.

| Chrome 159 | Android API 37 ARM64 | iOS 26.2 시뮬레이터 |
| --- | --- | --- |
| <img src="chrome.png" alt="원본 브라우저 화면" width="300"> | <img src="android.png" alt="PixelCopy로 읽은 앱 화면" width="300"> | <img src="ios.png" alt="아이폰 시뮬레이터 전체 화면" width="148"> |

## 이동과 입력

앱에서 V8이 문서를 만든 뒤 스크롤 스냅샷에 바깥과 안쪽의 가로·세로 이동량을 지정했다. 각 앱에서 16개 상태의 실제 이동량과 7개 상자, 15개 지점을 [비교했다](../../../../crates/spinon-ffi/src/runtime_gpu/fixtures/c12_5_sticky_host/descendants.rs). 좌표와 크기는 각각 0.5 CSS px 이내, 입력 대상과 실제 이동량은 일치를 요구했다.

| 안쪽 가로 이동량 | 고정 상자의 x | 관찰 |
| --- | --- | --- |
| 51, 52, 53 | 43, 42, 42 | 고정 시작 |
| 112 | 42 | (113, 137)은 손자, (114, 137)은 고정 상자 |
| 225, 226, 227 | 42, 42, 41 | 부모의 콘텐츠 끝에 맞춰 고정 해제 |
| 352 | -84 | 내부 스크롤 영역 왼쪽 밖으로 나가 잘림 |
| 52, 0, 112 | 42, 94, 42 | 역방향 이동, 원점 복귀와 재진입 |

이 표의 바깥 스크롤은 0이다. 안쪽 이동량 (112, 12)에 바깥 이동량 (16, 10)을 조합하면 상자 왼쪽 위는 (26, 96)이다. [끝 패딩 수정](../../../../plan/c13-2-block-end-padding.md) 전에는 352px 요청이 350px에서 잘렸다. 호스트에서 최대 356px까지 확인했다.

## 표면과 캡처

[Android 실행 기록](android.log)과 [iOS 실행 기록](ios.log)은 기본·자손·형제·하단·왼쪽 장면의 표면 표본과 잘못된 옵션 두 가지를 담는다. 왼쪽 장면은 상자 16개, 스크롤 리비전 15와 마지막 안쪽 이동량 (112, 0)을 확인한 뒤 색을 비교했다.

| CSS 좌표 | Android PixelCopy | iOS 합성 전 Metal | RGBA |
| --- | --- | --- | --- |
| (96, 130) 손자 | (253, 342) | (289, 391) | 51, 85, 221, 255 |
| (120, 130) 잘림 밖 고정 상자 | (316, 342) | (361, 391) | 219, 51, 68, 255 |

[비교기](compare.mjs)는 Chrome과 각 앱의 15개 지점 및 고정 상자의 네 가지 색이 어느 쪽에라도 나타나는 2,800개 CSS 픽셀 중심을 비교했다. 모두 일치했다. Android는 945×683 PixelCopy, iOS는 1206×2622 전체 캡처에서 (63, 921)부터 1080×780인 영역을 썼다. iOS에서 합성 전 Metal로 직접 읽은 표본은 위의 두 점이다.

전체 화면을 비교하면 93,600개 CSS 픽셀 중심 중 34,388곳에서 배경색이 달랐다. 원본 HTML의 배경은 투명하며 Chrome은 흰색으로, [앱의 GPU 경로](../../../../crates/spinon-ffi/src/runtime_gpu/renderer.rs)는 검은색으로 시작한다. 같은 Chrome 문서에서 `document.documentElement.style.backgroundColor = 'black'`만 적용해 [대조 화면](chrome-black.png)을 얻었다. 이전과 같은 16개 상태의 위치와 입력 대상을 확인했고, 이 대조 화면과 두 앱의 마지막 화면을 비교하니 각각 93,600곳이 모두 일치했다. 원본과 대조 화면은 별도로 보관한다. 앱의 배경 동작은 변경하지 않았다.

iOS 시스템 로그에는 긴 평가 문자열 끝이 생략됐다. [Swift 검사](../../../../platforms/ios/Sources/C0410RuntimeGpuDemo.swift)는 메모리의 반환값에서 `left_matrix`와 `descendant_matrix`가 모두 `passed`인지 확인한 뒤에만 성공 요약을 남긴다. 보관한 로그는 장면별 옵션 오류, 성공 요약 및 두 표본을 추린 것이다. 왼쪽 장면에는 실제 그리기 기록에서 발췌한 상자 수와 이동량도 포함했다.

## 재현

[빌드와 설치본 해시](builds.json)를 대조했다. Android는 APK 내부 각 파일에서, iOS는 시뮬레이터 앱 실행 파일에서 검증 함수 이름, 장면 스크립트 이름, HTML 해시, 실행 옵션과 색상 표본 이름을 찾았다. 다섯 표식 모두 두 검증 옵션이 꺼져 있으면 빠지고 켜져 있으면 나타났다. 기본 빌드에서는 아래의 두 `FIXTURE_TEST` 값을 모두 0으로 둔다.

```sh
export SPINON_ENABLE_C04_RUNTIME_GPU=1
export SPINON_ENABLE_C04_RUNTIME_GPU_FIXTURE_TEST=1
export SPINON_ENABLE_C12_5_STICKY_FIXTURE_TEST=1
export CARGO_BUILD_JOBS=1

mise exec -- platforms/android/gradlew -p platforms/android --offline --max-workers=1 --no-daemon :app:assembleDebug
adb install -r platforms/android/app/build/outputs/apk/debug/app-debug.apk
adb shell am start -S -n dev.spinon.bootstrap/.MainActivity --ez spinon_c125_sticky_fixture true --ez spinon_c125_left true

mise exec -- bun run build:ios-sim
xcrun simctl install booted build/spinon/DerivedData/Build/Products/Debug-iphonesimulator/SpinonBootstrap.app
xcrun simctl launch --terminate-running-process booted dev.spinon.bootstrap --spinon-c125-sticky --spinon-c125-left

node --test tools/css-reference/c12-5-sticky-left-precomparison.test.mjs
node spec/internal/evidence/c12-5-sticky-left-2026-12-20/compare.mjs
shasum -a 256 -c spec/internal/evidence/c12-5-sticky-left-2026-12-20/sources.sha256
```

Android는 SwiftShader, iOS는 iPhone 17 Pro 시뮬레이터를 썼다. 실기기 성능, 실제 손가락 입력, 전체 상태의 매 프레임 픽셀 및 물리 패널 출력은 측정하지 않았다. Android의 SDK 호환 경고와 iOS의 기존 Swift 경고, `RawWindowMetalLayer` 중복 심볼 경고가 남았다. 호스트 FFI 검사 202개가 통과했다. V8 초기화가 필요한 기존 C12.2·C12.3·C12.4 검사 3개는 기본 제외 상태다.
