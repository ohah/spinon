# C12.5 · 스크롤 영역 아래쪽에 고정되는 블록

2026년 12월 20일 [구현 계획](../../../../plan/c12-5-sticky-bottom.md)과 [내부 계약 0082](../../0082-c12-5-sticky-positioning.md)에 따라 [비교 장면](../../../../tests/fixtures/css/c12/position-sticky-bottom.html)을 먼저 Chrome 159에서 실행했다. 부모의 위쪽 콘텐츠 경계와 스크롤 영역의 아래쪽 제약 중 어느 쪽이 블록 위치를 결정하는지 Android와 iOS 검증 앱에서 확인했다.

| Chrome 159 | Android API 37 ARM64 AVD | iPhone 17 Pro · iOS 26.2 시뮬레이터 |
| --- | --- | --- |
| <img src="chrome.png" alt="Chrome 하단 고정" width="290"> | <img src="android.png" alt="Android PixelCopy 하단 고정" width="290"> | <img src="ios.png" alt="iOS 하단 고정 전체 화면" width="150"> |

## 동작

[Chrome의 14개 상태](../../../../tests/fixtures/css/references/c12-5-sticky-bottom.json)는 360×260 CSS px, DPR 1에서 두 스크롤 영역의 `scrollTop`을 지정하고 애니메이션 프레임을 두 번 기다린 뒤 관측했다. 앱에서는 V8이 [문서](../../../../tests/fixtures/css/c12/runtime-sticky-positioning-c12-5.js)를 구성한 뒤 스냅샷에 같은 스크롤 값을 지정했다. 플랫폼마다 상자 8개의 위치와 크기 총 448개 값이 Chrome의 `getBoundingClientRect()`와 0.5 CSS px 이내로 일치했다. 지점 9개씩 총 126개 입력 대상이 `elementFromPoint()`와 일치했다.

| 바깥 스크롤 | 안쪽 스크롤 | 블록의 상단 (CSS px) | 관찰 |
| ---: | ---: | ---: | --- |
| 0 | 0 | 218 | 부모 상단의 테두리와 패딩 아래에서 2px만 보임 |
| 0 | 39, 40, 41 | 179, 178, 178 | 부모 상단 제약에서 벗어남 |
| 0 | 96 | 178 | 고정 해제 대조군인 Chrome의 `position:static`에서는 222 |
| 24 | 96 | 154 | 바깥 스크롤과 함께 이동 |
| 0 | 139, 140, 141 | 178, 178, 177 | 고정 해제 후 정상 위치를 따름 |
| 0 | 212, 300 | 106, 18 | 위로 이동한 뒤 스크롤 영역 밖에서 잘림 |
| 0 | 40, 0, 96 | 178, 218, 178 | 복귀 후에도 같은 좌표와 입력 대상 유지 |

상하 패딩이 같으면 방향이 뒤바뀌어도 같은 값이 나온다. 추가로 Chrome과 Rust 호스트에서 위쪽 패딩을 3px, 아래쪽 패딩을 13px로 바꾸고 안쪽 스크롤을 96으로 맞췄다. 블록 상단은 171, 손자 상단은 175였다. 이 추가 호스트 검사는 앱 빌드 도중 테스트 모듈에만 반영했다. 모바일 장면은 위아래 패딩이 각각 6px이다.

## 화면 확인

[Android 기록](android.log)과 [iOS 기록](ios.log)에서 기존 기본·자손·형제 장면과 새 하단 장면의 표본을 각각 확인했다. 새 장면은 상자 17개, 스크롤 리비전 13, 최종 안쪽 스크롤 96이다. GPU 실행 경로에서 sticky 옵션 누락과 형제·하단 동시 선택도 각각 거부했다.

| CSS 좌표 | 대상 | Android PixelCopy 945×683 | iOS Metal drawable 1080×780 | RGBA |
| --- | --- | --- | --- | --- |
| (52, 184) | 고정 블록의 손자 | (137, 484) | (157, 553) | 51, 85, 221, 255 |
| (200, 190) | 고정 블록 | (526, 500) | (601, 571) | 219, 51, 68, 255 |

[비교기](compare.mjs)는 마지막 화면의 9개 지점과 고정 블록 색이 Chrome 또는 앱에 보이는 CSS 픽셀 중심 5,040개를 각각 대조했다. Android는 SwiftShader의 PixelCopy, iOS는 시뮬레이터 전체 캡처의 (63, 921)부터 1080×780 영역을 사용했다. 이전 자손 장면 캡처로 바꾸면 양쪽 모두 (52, 184)에서 실패했다. Metal에서 합성 전에 직접 읽은 표본은 위의 두 점이다. 실기기, 손가락 입력, 모든 프레임의 픽셀 일치나 전체 CSS 지원은 측정하지 않았다.

## 재현과 남은 문제

[빌드 기록](builds.json)은 앱과 설치본 및 캡처의 해시를 담는다. 두 플랫폼에서 검증용 표식 5개는 기본 빌드에서 빠지고 옵션을 켠 앱에서만 나타났다. 다음 명령은 저장소 루트에서 [변경 파일 해시](sources.sha256)와 캡처를 검사한다.

```sh
node spec/internal/evidence/c12-5-sticky-bottom-2026-12-20/compare.mjs
shasum -a 256 -c spec/internal/evidence/c12-5-sticky-bottom-2026-12-20/sources.sha256
```

기존 SDK와 V8을 준비하고 플랫폼별로 한 번에 하나씩 빌드한다. 각 빌드 결과를 설치한 후 해당 명령으로 실행한다.

```sh
export SPINON_ENABLE_C04_RUNTIME_GPU=1
export SPINON_ENABLE_C04_RUNTIME_GPU_FIXTURE_TEST=1
export SPINON_ENABLE_C12_5_STICKY_FIXTURE_TEST=1
export CARGO_BUILD_JOBS=1

mise exec -- platforms/android/gradlew -p platforms/android --offline --max-workers=1 --no-daemon :app:assembleDebug
adb shell am start -S -n dev.spinon.bootstrap/.MainActivity --ez spinon_c125_sticky_fixture true --ez spinon_c125_bottom true

mise exec -- bun run build:ios-sim
xcrun simctl launch --terminate-running-process booted dev.spinon.bootstrap --spinon-c125-sticky --spinon-c125-bottom
```

- 기본 렌더러·스타일 변환 233개와 검증 옵션 249개, FFI 200개, 빌드 옵션 및 모듈 경계 51개가 통과했다. 호스트 V8 초기화에 의존하는 기존 FFI 3개는 제외됐다.
- `spinon-style-to-layout`은 497개 중 494개가 통과했다. 종횡비 소수점 자릿수, Grid 부분 배치의 거부 기대값, Grid의 `row-gap:calc(5px + 7px)`에서 실패했다. [기준 커밋](https://github.com/ohah/spinon/commit/bc0eed4ae803515a76bd06e3b25b6f82900c42c9)의 관련 소스로 실패한 세 검사만 다시 실행했다. [실패 위치와 값](layout-failures.json)이 같았다. 1만 트랙 경계 검사는 통과했다.
- Rust 포맷은 통과했다. 경고를 오류로 처리한 Clippy는 기존 `grid_placement_values/named_line/implicit.rs:59`에서 중단됐다. iOS 빌드에는 기존 Swift 경고와 `RawWindowMetalLayer` 중복 심볼 경고가 남았다.
- 가로축, 상하 동시 지정과 중첩 고정은 [미완료](../../../STATUS.md)로 유지한다.
