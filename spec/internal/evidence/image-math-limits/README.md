# 이미지의 최소·최대 크기 계산식

[기본 HTML 계약](../../0081-c04-12-root-html-default-runtime.md#이미지-크기-제한의-계산식) · [구현 계획](../../../../plan/c14-9-image-math-limits.md) · [검사 기록](checks.log)

[첫 그림](../../../../tests/fixtures/css/c14/image-math-limits.html)은 너비 144px, 비율 2 대 1이다. 240px 행의 40%에서 24px를 뺀 값으로 너비를 제한하면 72 × 36px가 된다. [V8에서 상한을 바꾸면](../../../../tests/fixtures/css/c14/image-math-limits-update.js) 60%에서 24px를 뺀 120px까지 커진다. 같은 줄의 그림 두 개는 48px 오른쪽으로, 둘째 줄과 하단 막대는 24px 아래로 이동한다.

![이미지 너비 상한을 변경한 Chrome과 스피논의 화면 비교](compare.png)

| 원본 | 초기 화면 | 변경 화면 | 실행 기록 |
| --- | --- | --- | --- |
| Chrome 159 · 2.625배 | [초기](chrome-initial-2.625.png) | [변경](chrome-changed-2.625.png) | [좌표와 해시](../../../../tests/fixtures/css/references/image-math-limits.json) |
| Android API 37 ARM64 에뮬레이터 · GL/SwiftShader | [초기](initial/android.png) | [변경](changed/android.png) | [초기](initial/android.json) · [변경](changed/android.json) |
| Chrome 159 · 3배 | [초기](chrome-initial-3.png) | [변경](chrome-changed-3.png) | [좌표와 해시](../../../../tests/fixtures/css/references/image-math-limits.json) |
| iPhone 17 Pro · iOS 26.2 시뮬레이터 · Metal | [초기](initial/ios.png) | [변경](changed/ios.png) | [초기](initial/ios.json) · [변경](changed/ios.json) |

## 부모가 달라지면 같은 식의 결과도 달라진다

| 부모 조건 | 그림의 CSS 제한 | 결과 |
| --- | --- | --- |
| Block 너비 80px, 160px, 240px | `max-width:clamp(56px, 50% - 4px, 100px)` | 너비 56px, 76px, 100px |
| Grid 첫째 열 60px, 둘째 열 140px | `max-width:calc(50% + 4px)` | 너비 34px, 74px |
| 가로 Flex 높이 자동, 0px, 96px | `max-height:calc(10% + 4px)` | 높이 32px, 4px, 13.59375px |

각 행의 입력과 위치는 [부모 조건 22개](../../../../tests/fixtures/css/references/image-math-limits-parents.json)에 있다. 높이가 자동인 Flex에서는 자식으로부터 알아낸 높이를 자식의 상한에 다시 대입하지 않는다.

## 화면 경계를 읽는 방법

양쪽 플랫폼에서 변경 전후 각각 128개 경계를 측정했다. Android는 매번 100개가 Chrome과 같았고 28개가 1픽셀 차이였다. iOS는 120개가 같았고 8개가 1픽셀 차이였다. 별도 검사 사본에서 2픽셀 차이를 주면 두 플랫폼 모두 실패했다.

[Chrome 재측정 코드](../../../../tools/css-reference/verify-image-ratio.mjs)에서 둘째 줄 첫 그림을 63px부터 64px까지 여섯 너비로 바꿨다. 두 배율에서 네 그림의 경계 192개를 측정했다. 좌표를 바로 확대하면 25개가 1픽셀을 넘는다. 예를 들어 CSS 좌표 95.59375px에 3을 곱하면 286.78125지만 캡처에서 아래 경계는 288이다. 두 끝점을 각각 CSS px 단위로 반올림한 후 확대하면 192개가 모두 허용 범위에 든다. 이 보정은 해당 Chrome PNG와 좌표를 대조할 때만 적용한다. 두 화면의 직접 비교에는 캡처에서 읽은 실제 픽셀 경계를 쓰며 Rust 배치값을 반올림하지 않는다.

## 처음 관찰한 차이와 수정

1. [크기 조합](../../../../tests/fixtures/css/references/image-math-limits-cases.json) 1,008개와 부모 조건 22개 모두 기존 코드에서 거부됐다. 계산식이 있는 [스타일](../../../../crates/spinon-style-to-layout/src/projection/style_values.rs)과 [Grid 항목](../../../../crates/spinon-layout/src/grid.rs)을 허용하고 [이미지 크기 계산](../../../../crates/spinon-layout/src/calc_tree/replaced_sizing/constraints.rs)에서 기존 CSS 계산기를 사용한다.
2. 첫 적용 후 세로 Flex의 12개 조합에서 오차가 남았다. `min-height:calc(40% + 1px)`를 높이 96px에 적용하면 39.4px다. 그대로 두 배 하면 너비가 78.8px가 된다. Chrome은 높이를 39.390625px로 내린 뒤 78.78125px를 사용했다. [Taffy가 요청하는 계산 결과](../../../../crates/spinon-layout/src/calc_tree.rs)도 디코드된 PNG의 네 제한에 한해 같은 단위로 맞췄다.
3. Block의 `width:70%;max-width:clamp(44px, 64% - 10px, 72px)`에서 기준이 없는 시점에 제한을 보류하면 제한이 지정됐다는 정보가 사라졌다. 또 Taffy가 실제 측정 함수에 넘기는 가용 공간은 이전 호출과 달랐다. [원래 제한의 지정 여부](../../../../crates/spinon-layout/src/calc_tree/replaced_sizing.rs)를 유지하고 백분율 너비는 측정할 때마다 판단한다. 숫자 비율과 자연 비율을 모두 확인했다.

## 재현과 판정

1. `node tools/css-reference/verify-image-ratio.mjs`는 Chrome 159에서 디코드와 두 프레임을 기다린 뒤 좌표와 계산값을 다시 측정한다. [호스트 Rust 검사](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/image_ratio/math.rs)는 168개 스타일을 Block, Flex 네 방향, Flex 안의 Grid에 적용한다. 너비와 높이의 허용 오차는 각각 1/64 CSS px다. 계산된 비율과 부모 조건 22개의 크기·상대 좌표는 정확히 일치해야 한다. 비율이 있는 이미지의 계산식이 빠지거나 길이 대신 숫자가 지정된 내부 입력도 검증한다.
2. [공통 장면](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/image_ratio.rs)은 초기 → 변경 → 초기 세 문서에서 상자 29개의 크기와 좌표, PNG 20개의 자연 크기와 그리기 위치, 각 그림의 오른쪽 아래 안쪽 터치 대상을 비교한다.
3. 빌드 사본에서 `examples/bootstrap/index.html`을 공통 장면으로 교체한다. 초기 화면은 기본 `root-app.js`를 쓰고 변경 화면은 끝에 줄바꿈과 변경 코드를 붙인다. `SPINON_ENABLE_C04_RUNTIME_GPU=1`로 Android와 iOS를 순서대로 빌드한다. 두 플랫폼에서 설치된 파일의 해시를 확인하고 HTML과 번들을 대조한다. 두 플랫폼 모두 변경 전후 JavaScript 번들의 해시가 다르다. 각 상태는 앱을 새로 시작해 캡처했다. 문서와 렌더 트리 리비전은 각각 2에서 3으로 바뀌었다. 각 화면에서 상자 32개와 그림 20개를 제출했다.
4. `node --test tools/css-reference/image-ratio.test.mjs`로 [화면 검사](../../../../tools/css-reference/image-ratio-checks.mjs)를 실행한다. Android 상단 128px와 iOS 상단 186px를 제외하고 같은 배율의 Chrome과 비교한다. 그림, 테두리, 막대 경계는 1물리 픽셀 이내여야 한다. 네 사분면의 내부 표본과 지정색은 RGB 채널별 2 이내여야 한다. 초기 화면을 변경 화면으로 재사용하고 해시도 바꾼 경우 검사가 실패하는지 확인한다.
5. 예제의 두 파일을 복원한 뒤 양쪽 디버그 앱을 다시 빌드하고 기본 상자 3개를 확인한다. APK와 iOS 앱의 기본 자산을 대조하고 Android 공유 라이브러리와 iOS 실행 파일에서 검사용 HTML, 기준 JSON 세 개와 검사 함수를 찾는다. 같은 항목이 호스트 테스트 실행 파일에는 있고 디버그 앱에는 없어야 한다.

전체 조합과 부모 조건은 호스트 Rust와 Chrome에서 실행했다. 모바일은 공통 장면의 변경 전후를 비교했다. 하단 문구의 글꼴은 화면마다 다르다. 실기기 GPU, 전체 화면 픽셀 일치, 한 실행 내 연속 프레임과 디코드 전 크기 예약은 이번 범위에서 제외했다.
