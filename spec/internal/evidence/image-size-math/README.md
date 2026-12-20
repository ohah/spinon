# 이미지 너비와 높이의 계산식

[기본 HTML 계약](../../0081-c04-12-root-html-default-runtime.md#이미지-너비와-높이의-계산식) · [구현 계획](../../../../plan/c14-10-image-size-math.md) · [검사 기록](checks.log)

[첫 그림](../../../../tests/fixtures/css/c14/image-size-math.html)은 비율이 2 대 1이다. 240px 행의 40%에서 24px를 뺀 값으로 너비를 정하면 72 × 36px가 된다. [V8에서 식을 바꾸면](../../../../tests/fixtures/css/c14/image-size-math-update.js) 60%에서 24px를 뺀 120px까지 커진다. 같은 줄의 그림 두 개는 48px 오른쪽으로, 둘째 줄과 하단 막대는 24px 아래로 이동한다.

![이미지 너비를 변경한 Chrome과 스피논의 화면 비교](compare.png)

| 원본 | 초기 화면 | 변경 화면 | 실행 기록 |
| --- | --- | --- | --- |
| Chrome 159 · 2.625배 | [초기](chrome-initial-2.625.png) | [변경](chrome-changed-2.625.png) | [좌표와 해시](../../../../tests/fixtures/css/references/image-size-math.json) |
| Android API 37 ARM64 에뮬레이터 · GL/SwiftShader | [초기](initial/android.png) | [변경](changed/android.png) | [초기](initial/android.json) · [변경](changed/android.json) |
| Chrome 159 · 3배 | [초기](chrome-initial-3.png) | [변경](chrome-changed-3.png) | [좌표와 해시](../../../../tests/fixtures/css/references/image-size-math.json) |
| iPhone 17 Pro · iOS 26.2 시뮬레이터 · Metal | [초기](initial/ios.png) | [변경](changed/ios.png) | [초기](initial/ios.json) · [변경](changed/ios.json) |

## 부모가 달라지면 같은 식의 결과도 달라진다

| 부모 조건 | 그림의 CSS | 결과 |
| --- | --- | --- |
| Block 너비 80px, 160px, 240px | `width:clamp(56px, 50% - 4px, 100px)` | 너비 56px, 76px, 100px |
| Grid 열 60px, 140px, 160px | `width:calc(75% - 2px)` | 너비 43px, 103px, 118px |
| 가로 Flex 높이 자동, 0px, 96px | `height:calc(10% + 4px)` | 높이 32px, 4px, 13.59375px |

각 행의 입력과 위치는 [부모 조건 22개](../../../../tests/fixtures/css/references/image-size-math-parents.json)에 있다. 높이가 자동인 Flex에서는 자식으로부터 알아낸 높이를 자식의 식에 다시 대입하지 않는다.

## 수정 전후의 차이

1. [크기 조합](../../../../tests/fixtures/css/references/image-size-math-cases.json) 중 Block 168개와 Grid 168개가 거부됐고 Flex 네 방향에서 58개가 달랐다. 부모 조건 22개 중 16개는 거부되고 3개는 크기가 달랐다. [계산식 핸들](../../../../crates/spinon-layout/src/calc_tree.rs)을 기존 계산기에 연결하고 [디코드가 끝난 이미지](../../../../crates/spinon-style-to-layout/src/projection/style_values/root_html_grid_images.rs)에 한해 Grid 검사 범위를 넓혔다.
2. 가로 Flex의 자동 높이가 32px일 때 자식의 `height:calc(10% + 4px)`가 7.1875px로 다시 계산됐다. [Flex의 크기 기준](../../../../vendor/taffy/src/compute/flexbox.rs)을 수정해 자식의 높이에서 얻은 값을 백분율 기준으로 다시 쓰지 않는다.
3. 96px의 10%에서 24px를 뺀 높이는 0으로 제한된다. 이때 테두리와 안쪽 여백을 합친 세로 길이가 10px이고 숫자 비율이 2 대 1인 `border-box`의 너비가 16px로 줄었다. [이미지 측정](../../../../crates/spinon-layout/src/calc_tree/replaced_sizing.rs)에서 외곽 크기를 먼저 확정해 Flex 양방향과 Grid에서 20 × 10px를 확인했다.

## 재현과 판정

1. `node tools/css-reference/verify-image-ratio.mjs`는 Chrome 159에서 디코드와 두 프레임을 기다린 뒤 좌표와 계산값을 다시 측정한다. [호스트 Rust 검사](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/image_ratio/math.rs)는 168개 스타일을 Block, Flex 네 방향, Flex 안의 Grid에 적용한다. 너비와 높이의 허용 오차는 각각 1/64 CSS px다. 계산된 비율과 부모 조건 22개의 크기·상대 좌표는 정확히 일치해야 한다. 비율이 있는 이미지의 계산식이 빠지거나 길이 대신 숫자가 지정된 내부 입력도 검증한다.
2. [공통 장면](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/image_ratio.rs)은 초기 → 변경 → 초기 세 문서에서 상자 29개의 크기와 좌표, PNG 20개의 자연 크기와 그리기 위치, 각 그림의 오른쪽 아래 안쪽 터치 대상을 비교한다.
3. 빌드 사본에서 `examples/bootstrap/index.html`을 공통 장면으로 교체한다. 초기 화면은 기본 `root-app.js`를 쓰고 변경 화면은 끝에 줄바꿈과 변경 코드를 붙인다. `SPINON_ENABLE_C04_RUNTIME_GPU=1`로 Android와 iOS를 순서대로 빌드한다. 두 플랫폼에서 설치된 파일의 해시를 확인하고 HTML과 번들을 대조한다. iOS는 실행 파일이 같아도 JavaScript 번들의 해시가 다르다. 각 상태는 앱을 새로 시작해 캡처했다. 문서와 렌더 트리 리비전은 각각 2에서 3으로 바뀌었다. 각 화면에서 상자 32개와 그림 20개를 제출했다.
4. `node --test tools/css-reference/image-ratio.test.mjs`로 [화면 검사](../../../../tools/css-reference/image-ratio-checks.mjs)를 실행한다. Android 상단 128px와 iOS 상단 186px를 제외하고 같은 배율의 Chrome과 비교한다. 그림, 테두리, 막대 경계는 1물리 픽셀 이내여야 한다. 네 사분면의 내부 표본과 지정색은 RGB 채널별 2 이내여야 한다. 초기 화면을 변경 화면으로 재사용하고 해시도 바꾼 경우 검사가 실패하는지 확인한다.
5. 예제의 두 파일을 복원한 뒤 양쪽 디버그 앱을 다시 빌드하고 기본 상자 3개를 확인한다. APK와 iOS 앱의 기본 자산을 대조하고 Android 공유 라이브러리와 iOS 실행 파일에서 검사용 HTML, 기준 JSON 세 개와 검사 함수를 찾는다. 같은 항목이 호스트 테스트 실행 파일에는 있고 디버그 앱에는 없어야 한다.

전체 조합과 부모 조건은 호스트 Rust와 Chrome에서 실행했다. 모바일은 공통 장면의 변경 전후를 비교했다. 하단 문구의 글꼴은 화면마다 다르다. 실기기 GPU, 전체 화면 픽셀 일치, 한 실행 내 연속 프레임과 디코드 전 크기 예약은 이번 범위에서 제외했다.
