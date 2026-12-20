# 이미지의 백분율 최소·최대 크기

[계약 0081](../../0081-c04-12-root-html-default-runtime.md#이미지의-백분율-크기-제한) · [계획](../../../../plan/c14-8-image-percent-limits.md) · [검사 결과](checks.log)

[초기 화면](../../../../tests/fixtures/css/c14/image-percent-limits.html)에서 첫 그림의 너비는 144px로 지정했지만 240px 행의 30%까지만 커질 수 있다. [V8에서 상한을 50%로 변경](../../../../tests/fixtures/css/c14/image-percent-limits-update.js)하면 그림이 72 × 36px에서 120 × 60px로 커진다. 오른쪽 그림 두 개의 시작점은 각각 100px에서 148px, 160px에서 208px로 이동한다. 둘째 줄과 하단 막대는 각각 64px에서 88px, 490px에서 514px로 내려간다.

![Chrome과 스피논의 초기 화면과 상한을 높인 화면](compare.png)

| 원본 | 초기 화면 | 변경 화면 | 실행 기록 |
| --- | --- | --- | --- |
| Chrome 159 · 2.625배 | [초기](chrome-initial-2.625.png) | [변경](chrome-changed-2.625.png) | [좌표와 해시](../../../../tests/fixtures/css/references/image-percent-limits.json) |
| Android API 37 ARM64 에뮬레이터 · GL/SwiftShader | [초기](initial/android.png) | [변경](changed/android.png) | [초기](initial/android.json) · [변경](changed/android.json) |
| Chrome 159 · 3배 | [초기](chrome-initial-3.png) | [변경](chrome-changed-3.png) | [좌표와 해시](../../../../tests/fixtures/css/references/image-percent-limits.json) |
| iPhone 17 Pro · iOS 26.2 시뮬레이터 · Metal | [초기](initial/ios.png) | [변경](changed/ios.png) | [초기](initial/ios.json) · [변경](changed/ios.json) |

## 발견한 문제와 수정

- 최초 1,224개 입력이 모두 거부됐다. 비율과 크기 제한의 결합 780개, 내재 크기 관련 제한 370개, Grid 항목 제한 74개였다. 디코드된 정적 PNG의 [스타일 변환](../../../../crates/spinon-style-to-layout/src/projection/style_values.rs)과 [Grid 항목 검사](../../../../crates/spinon-layout/src/grid.rs)에서 이 조합을 허용하고 [축별 크기 제한](../../../../crates/spinon-layout/src/calc_tree/replaced_sizing/constraints.rs)을 계산한다.
- 허용한 뒤에도 59개에서 크기 차이가 남았다. 예를 들어 높이 96px의 40%를 38.4px로 그대로 사용하면 비율이 2 대 1일 때 너비는 76.8px가 된다. Chrome은 높이를 1/64 CSS px 단위로 내려 38.390625px로 만들고 너비를 76.78125px로 계산했다. 백분율을 길이로 변환할 때 같은 순서를 적용했다.
- 가로 Flex가 그림을 배치한 뒤 정해진 행 높이를 백분율의 기준으로 다시 쓰면 높이 32px인 그림이 `max-height:10%`에서 3.1875px, `min-height:150%`에서 48px가 됐다. [Taffy의 가로 Flex 처리](../../../../vendor/taffy/src/compute/flexbox.rs)에서 부모 높이가 미정일 때 이 순환을 끊었다. 두 경우 모두 32px를 유지한다. 부모 높이를 0으로 지정한 경우에는 10% 상한이 0px가 된다.

## 재현 및 검증 범위

1. `node tools/css-reference/verify-image-ratio.mjs`로 Chrome 159에서 [크기 조합](../../../../tests/fixtures/css/references/image-percent-limits-cases.json), [부모별 사례](../../../../tests/fixtures/css/references/image-percent-limits-parents.json)와 변경 전후 좌표를 다시 측정한다.
2. [런타임 검사](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/image_ratio.rs)에서 Block, Flex 네 방향, Flex 안의 Grid에 각각 252개 입력을 적용한다. 1,512개 조합의 너비와 높이 허용 오차는 각각 1/64 CSS px다. 계산된 비율 문자열과 부모 조건 16개의 상대 위치 및 크기는 정확히 일치해야 한다. 공통 장면은 초기 → 변경 → 초기의 세 문서에서 상자 29개의 위치와 크기, 그림 20개의 자연 크기와 그리기 위치, 오른쪽 아래 안쪽의 터치 대상을 검사한다.
3. 빌드용 사본에서 공통 HTML을 `examples/bootstrap/index.html`로 사용한다. 초기 화면은 원래 `root-app.js`를 사용하고, 변경 화면은 그 끝에 줄바꿈 하나와 변경 코드를 붙인다. `SPINON_ENABLE_C04_RUNTIME_GPU=1`로 Android와 iOS를 순차 빌드한다. 설치된 APK와 iOS 실행 파일의 해시를 확인하고 HTML과 번들을 대조한다. iOS에서는 실행 파일 해시가 두 상태에서 같은 반면 JavaScript 번들 해시는 다르다. 두 상태는 각각 앱을 새로 시작해 캡처했다. 문서와 렌더 트리 리비전은 초기 2, 변경 3이다. 각 화면에서 상자 32개와 그림 20개를 제출했다.
4. `node --test tools/css-reference/image-ratio.test.mjs`로 [화면 검사](../../../../tools/css-reference/image-ratio-checks.mjs)를 실행한다. Android 상단 128px와 iOS 상단 186px를 제외하고 같은 배율의 Chrome과 비교한다. 그림, 테두리와 막대 경계는 1물리 픽셀 이내, 그림 사분면 내부 표본과 지정색의 RGB 차이는 채널별 2 이내여야 한다. 변경 후 캡처를 초기 캡처로 바꾸고 해시를 갱신한 사본도 검사에서 걸러진다.
5. 원래 HTML과 JavaScript를 복원해 두 앱을 다시 빌드하고 기본 상자 3개가 표시되는지 확인한다. APK와 iOS 앱의 기본 자산을 대조한다. Android 공유 라이브러리와 iOS 실행 파일에 검사용 HTML, 기준 JSON 세 개, 검사 함수가 없는지 확인하고 호스트 테스트 실행 파일에서 같은 항목을 찾는다.

1,512개 조합과 부모 조건 16개는 Chrome과 호스트 Rust에서 비교했다. 모바일에서는 공통 장면의 변경 전후를 확인했다. 하단 문구의 글꼴은 화면마다 다르다. 실기기 GPU, 글꼴, 전체 화면 픽셀 일치, 한 실행 내 연속 프레임, 디코드 전 공간 예약은 이번 검사 범위에서 제외했다.
