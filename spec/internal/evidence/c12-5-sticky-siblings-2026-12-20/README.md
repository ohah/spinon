# C12.5 · 두 고정 블록이 겹칠 때의 이동과 입력

2026년 12월 20일 [계획](../../../../plan/c12-5-sticky-siblings.md)과 [내부 계약 0082](../../0082-c12-5-sticky-positioning.md)에 따라 [HTML](../../../../tests/fixtures/css/c12/position-sticky-siblings.html)을 Chrome 159에서 먼저 실행했다. 두 블록이 서로 다른 높이에 고정되며 겹친 부분에서는 나중에 그린 블록과 그 자손이 입력을 받았다. Android와 iOS의 검증 빌드에서 같은 결과를 확인했다.

| Chrome 159 | Android API 37 ARM64 AVD | iPhone 17 Pro · iOS 26.2 시뮬레이터 |
| --- | --- | --- |
| <img src="chrome.png" alt="Chrome의 형제 고정 블록" width="290"> | <img src="android.png" alt="Android PixelCopy의 형제 고정 블록" width="290"> | <img src="ios.png" alt="iOS 시뮬레이터 앱 전체 화면" width="150"> |

## 움직임과 입력

[Chrome 비교값](../../../../tests/fixtures/css/references/c12-5-sticky-siblings.json)은 360×260 CSS px, DPR 1에서 두 스크롤 영역에 `scrollTop`을 지정하고 애니메이션 프레임을 두 번 기다린 뒤 수집했다. 실제 스크롤 값과 `getBoundingClientRect()`, `elementFromPoint()` 결과를 저장했다. 앱에서는 [V8으로 구성한 문서](../../../../tests/fixtures/css/c12/runtime-sticky-positioning-c12-5.js)의 렌더링 스냅샷에 같은 순서로 스크롤을 적용했다.

| 바깥 스크롤 | 안쪽 스크롤 | 앞 블록의 상단 | 뒤 블록의 상단 | 관찰한 변화 |
| ---: | ---: | ---: | ---: | --- |
| 0 | 0 | 118 | 146 | 초기 상태와 원점 복귀 |
| 0 | 27, 28, 29 | 91, 90, 90 | 119, 118, 117 | 앞 블록만 고정 시작 |
| 0 | 47, 48, 49 | 90, 90, 90 | 99, 98, 98 | 뒤 블록도 고정 시작 |
| 0 | 96 | 90 | 98 | 두 블록이 겹치는 캡처 지점 |
| 24 | 96 | 66 | 74 | 두 기준선이 함께 이동 |
| 0 | 158, 159 | 90, 90 | 98, 97 | 뒤 블록이 먼저 부모 하단에 도달 |
| 0 | 162, 163 | 90, 89 | 94, 93 | 앞 블록도 부모 하단에 도달 |
| 0 | 212 | 40 | 44 | 두 블록 모두 외부 영역에 잘림 |

각 플랫폼에서 재방문을 포함한 17개 상태마다 9개 상자의 위치와 크기를 대조해 총 612개 값을 허용 오차 0.5 CSS px 이내로 확인했다. 입력 지점 10개씩 총 170개의 대상 ID가 일치했다. 추가로 Chrome과 Rust 호스트에서 앞 블록의 `z-index`를 2로 올렸을 때 (52, 109)의 대상이 앞 블록의 손자로 바뀌었다. 모바일에서는 기본 쌓임 순위를 검사했다.

## 표면과 실행 경로

[Android 로그](android.log)와 [iOS 로그](ios.log)는 각 실행의 판정과 표본을 발췌했다. 기본 장면, 자손 장면, 형제 장면에서 상자 수 13·16·18개와 스크롤 리비전 5·13·16을 각각 검사했다. GPU 검사 모드에서 sticky 경로 없이 형제 옵션을 지정하면 `missing-sticky-route`, 자손과 형제를 동시에 선택하면 `conflicting-scenes`로 거부했다. Android에서 형제 옵션만으로는 기본 앱이 열린다.

| CSS 좌표 | 대상 | Android PixelCopy 945×683 | iOS Metal drawable 1080×780 | RGBA |
| --- | --- | --- | --- | --- |
| (52, 100) | 두 번째 블록 | (137, 264) | (157, 301) | 112, 36, 190, 255 |
| (52, 109) | 두 번째 블록의 자손 | (137, 287) | (157, 328) | 18, 170, 136, 255 |

[캡처 비교기](compare.mjs)는 마지막 장면에서 지점 10개와 두 블록에 쓰인 색이 Chrome이나 앱 중 한쪽에라도 보이는 CSS 픽셀 중심 5,488개를 각각 대조했다. 첫 블록 하단의 주황색 띠는 두 번째 블록에 완전히 가려졌다. Android는 SwiftShader의 PixelCopy, iOS는 전체 화면에서 (63, 921)부터 시작하는 1080×780 영역을 썼다. Metal 표면에서 직접 읽은 값은 위의 두 점이다. 두 플랫폼 모두 이전 자손 전용 장면을 넣으면 (52, 100)에서 비교가 실패했다. 배경색 등 전체 화면의 일치나 중간 프레임의 색, 실기기 성능, 실제 손가락 입력은 판정하지 않았다.

## 재현

저장소 루트에서 다음과 같이 캡처와 [변경 소스 목록](sources.sha256)을 확인한다. [빌드 기록](builds.json)에는 앱과 설치본, 캡처 해시를 기록했다. 두 플랫폼 모두 검증 옵션을 끈 앱에는 형제 전용 표식 5개가 빠졌고 켠 앱에는 모두 포함됐다.

```sh
node spec/internal/evidence/c12-5-sticky-siblings-2026-12-20/compare.mjs
shasum -a 256 -c spec/internal/evidence/c12-5-sticky-siblings-2026-12-20/sources.sha256
```

기존 V8 빌드 및 SDK를 준비하고 아래 환경에서 한 플랫폼씩 빌드한다. 각 앱을 가상 기기에 설치한 뒤 해당 실행 명령을 사용한다. 형제 옵션을 빼면 기존 기본 장면이 열린다. 형제 옵션의 `siblings`를 `descendants`로 바꾸면 자손만 있는 장면을 검사한다.

```sh
export SPINON_ENABLE_C04_RUNTIME_GPU=1
export SPINON_ENABLE_C04_RUNTIME_GPU_FIXTURE_TEST=1
export SPINON_ENABLE_C12_5_STICKY_FIXTURE_TEST=1
export CARGO_BUILD_JOBS=1

mise exec -- platforms/android/gradlew -p platforms/android --offline --max-workers=1 --no-daemon :app:assembleDebug
adb shell am start -S -n dev.spinon.bootstrap/.MainActivity --ez spinon_c125_sticky_fixture true --ez spinon_c125_siblings true

mise exec -- bun run build:ios-sim
xcrun simctl launch --terminate-running-process booted dev.spinon.bootstrap --spinon-c125-sticky --spinon-c125-siblings
```

## 회귀 검사와 범위

- 렌더러·스타일 변환은 기본 233개, 검증 옵션 246개가 통과했다. 32 MiB 테스트 스택에서 깊은 트리도 포함했다. FFI는 200개가 통과했고 호스트 V8 초기화가 필요한 기존 3개는 제외됐다. 빌드 옵션 및 모듈 경계 검사는 51개가 통과했다.
- Rust 포맷과 렌더러·스타일 변환의 Clippy가 통과했다. 모바일 실행 뒤 테스트의 불필요한 복제를 제거하고 호스트 검사를 다시 실행했다. 앱에 포함되는 코드는 바뀌지 않았다.
- 경고를 오류로 처리한 전체 Clippy는 기존 `raw_style.rs:75`, FFI 검사는 `c13_2_surface_pixels.rs:78,98`에서 실패했다. iOS 빌드에서 기존 Swift 사용 중단 경고와 `RawWindowMetalLayer` 중복 심볼 경고 등이 남았다.
- 이 결과는 세로 상단 고정 검증 빌드에 한정한다. 중첩 sticky, 가로축 및 하단 고정과 [C12.5 전체](../../../STATUS.md)는 미완료다.
