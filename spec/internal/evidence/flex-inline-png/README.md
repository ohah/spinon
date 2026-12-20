# Flex에서 PNG와 글자의 기준선 비교

[입력 HTML](../../../../tests/fixtures/css/c10/flex-inline-png.html) · [Chrome 측정값](../../../../tests/fixtures/css/references/flex-inline-png.json) · [계획과 허용 오차](../../../../plan/c10-3-flex-inline-png.md) · [지원 계약](../../0081-c04-12-root-html-default-runtime.md)

각 행에서 이미지 아래 경계와 큰 글자 H의 아래쪽을 비교한다. 둘째 행은 작은 글자의 첫 줄, 셋째 행은 마지막 줄이 같은 높이에 와야 한다. 마지막 행은 왼쪽 이미지 위의 여백과 오른쪽 이미지의 잘림을 함께 확인한다.

| Chrome 159 · Ahem | Android API 37 · ARM64 AVD | iOS 26.2 · iPhone 17 Pro 시뮬레이터 |
| --- | --- | --- |
| ![Chrome의 네 행](chrome.png) | ![Android의 네 행](android.png) | ![iOS의 네 행](ios.png) |
| 360 × 650, DPR 1 | [OpenGL ES · ANGLE SwiftShader 기록](android.json) | [Metal 기록](ios.json) |

## 고정 글꼴에서의 위치

Chrome에서 Ahem을 불러오고 표시할 이미지의 디코드가 끝난 뒤 너비를 72 → 108 → 72px로 변경했다. 글자의 앞뒤에 높이와 너비가 0인 인라인 블록을 두어 기준선을 읽었다. 표식이 전체 좌표를 바꾸지 않았고 너비를 복원하자 같은 측정값이 나왔다. [Rust 비교](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/images.rs)는 너비마다 기본 HTML 장면을 새로 만든다. 이 시험으로 살아 있는 앱의 동적인 크기 변경까지 판정하지 않는다.

| CSS px | 72px | 108px |
| --- | --- | --- |
| 네 행에서 선택한 기준선 y | 52, 124, 214, 310 | 52, 148, 262, 358 |
| 작은 글자 두 줄의 y, 둘째 행 | 124, 148 | 148, 172 |
| 작은 글자 두 줄의 y, 셋째 행 | 190, 214 | 238, 262 |
| 다섯 이미지의 상자 높이 | 16, 48, 48, 72, 72 | 16, 72, 72, 72, 72 |
| 다음 블록의 위쪽 y | 334 | 382 |

두 너비에서 보이는 요소 16개의 사각형, 문단 6개의 첫 글자와 마지막 글자 기준선, 이미지 5개의 원본 크기가 일치했다. `contain`은 96 × 72 상자 안에 96 × 48로 그려 위쪽을 24px 비운다. `cover`는 48 × 72 상자 오른쪽 끝에 108 × 72를 맞춰 왼쪽 60px을 자른다.

## 모바일 화면

두 앱 모두 같은 HTML을 기본 진입점으로 읽었다. 설치한 APK 또는 앱 실행 파일을 빌드 결과와 대조했다. 두 실행 모두 상자 19개, 이미지 5개, 텍스트 7개를 제출했고 이미지 그리기 5회와 글리프 묶음 그리기 7회를 기록했다. 화면은 72px 조건에서 캡처했다.

| 화면 측정값 | Android | iOS |
| --- | ---: | ---: |
| 배율 | 2.625 | 3 |
| 큰 H와 이미지 하단 차이의 최댓값 | 0px | 0px |
| 둘째 행의 작은 H 첫 줄과 이미지 하단 차이 | +1px | 0px |
| 셋째 행의 작은 H 마지막 줄과 이미지 하단 차이 | 0px | 0px |
| 마지막 행 왼쪽 이미지 위 여백 | 63px | 72px |
| Chrome과 RGB가 일치한 표본 | 17/17 | 17/17 |

그림과 글자의 경계는 물리 픽셀로 측정했다. 시스템 글꼴에서는 H의 잉크 하단을 비교하며 전체 문서 높이는 Android 377 CSS px, iOS 380 CSS px이었다. 불투명 영역의 표본과 정렬만 판정했다. 전체 화면의 픽셀 일치, 반투명 합성, 실기기 성능은 확인 범위 밖이다. iOS 빌드에서 `RawWindowMetalLayer` 심볼과 V8 디버그 맵 중복 경고가 있었고 빌드와 실행은 성공했다.

## 다시 확인하는 방법

```sh
cargo test --locked --lib -p spinon-image -p spinon-runtime inline_png
node --test tools/css-reference/flex-inline-png.test.mjs
```

[화면 검사](../../../../tools/css-reference/flex-inline-png.test.mjs)는 위에 저장된 캡처와 실행 기록을 검사한다. 새로 캡처하려면 테스트 빌드에서만 입력 HTML을 기본 진입점으로 사용한다. 비교용 글꼴과 캡처는 앱에 포함하지 않는다. 손상된 PNG가 섞인 장면의 게시 거부, 중복 노드, 숨긴 이미지와 너비가 0인 이미지는 Rust에서 확인한다.
