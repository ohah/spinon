# 이미지 비율과 최소·최대 크기

[계약 0081](../../0081-c04-12-root-html-default-runtime.md#이미지-비율과-크기-제한) · [계획](../../../../plan/c14-7-image-ratio-limits.md) · [검사 결과](checks.log)

맨 왼쪽 위 그림은 너비가 72px이고 비율이 2 대 1이다. [기본 HTML](../../../../tests/fixtures/css/c14/image-ratio-limits.html)의 `max-height:36px`를 [변경 코드](../../../../tests/fixtures/css/c14/image-ratio-limits-update.js)로 `min-height:60px`로 바꿨다. 그림의 너비는 유지되고 높이는 36px에서 60px로 늘었다. 오른쪽 두 그림은 제자리에 있고 둘째 줄부터 아래 막대까지 24px 내려갔다.

![같은 배율로 캡처한 Chrome과 스피논의 변경 전후 화면](compare.png)

| 원본 | 초기 화면 | 변경 화면 | 실행 기록 |
| --- | --- | --- | --- |
| Chrome 159 · 2.625배 | [초기](chrome-initial-2.625.png) | [변경](chrome-changed-2.625.png) | [좌표와 해시](../../../../tests/fixtures/css/references/image-ratio-limits.json) |
| Android API 37 ARM64 에뮬레이터 · GL/SwiftShader | [초기](initial/android.png) | [변경](changed/android.png) | [초기](initial/android.json) · [변경](changed/android.json) |
| Chrome 159 · 3배 | [초기](chrome-initial-3.png) | [변경](chrome-changed-3.png) | [좌표와 해시](../../../../tests/fixtures/css/references/image-ratio-limits.json) |
| iPhone 17 Pro · iOS 26.2 시뮬레이터 · Metal | [초기](initial/ios.png) | [변경](changed/ios.png) | [초기](initial/ios.json) · [변경](changed/ios.json) |

## 발견한 문제와 수정

- 처음 비교한 660개 중 540개는 비율과 제한의 결합 때문에, 20개는 Grid 항목의 크기 제한 때문에 거부됐다. [스타일 변환](../../../../crates/spinon-style-to-layout/src/projection/style_values.rs)과 [Grid 검사](../../../../crates/spinon-layout/src/grid.rs)에서 디코드한 기본 HTML 이미지에 길이 제한을 허용했다.
- 입력을 허용한 뒤에도 96개에서 크기가 달랐다. 예를 들어 Flex에서 높이 36px, 최소 높이 60px, 최대 너비 48px, 비율 2 대 1을 지정한 이미지가 120 × 60px로 늘어났다. [부모의 비율 중복 적용](../../../../crates/spinon-layout/src/calc_tree.rs)을 막아 48 × 60px로 맞췄다. [테두리 상자 계산](../../../../crates/spinon-layout/src/calc_tree/replaced_sizing/constraints.rs)은 양쪽 여백과 테두리를 포함한 길이에 비율을 적용한다.
- 540개를 추가하자 부모 크기를 아직 모르는 상태에서 `width:50%;max-width:32px;align-self:stretch;aspect-ratio:auto 2`가 실패했다. [고유 크기를 측정하는 단계](../../../../crates/spinon-layout/src/calc_tree/replaced_sizing.rs)에서 미정 백분율을 처리했다. 이 입력의 Chrome 기준은 32 × 21.328125px다.
- [기존 Grid의 고정 영역 검사](../../../../crates/spinon-layout/src/grid_image_ratio_fixed_gutter_tests/cases.rs)에서 10px 너비를 1.5로 나눈 최소 높이가 20px로 잘못 계산됐다. 일반 측정과 기본 HTML 이미지 입력을 계산 트리까지 구분했다. 일반 측정에는 기존 비율을 유지해 최소 높이가 약 6.67px이고 최종 상자는 30 × 20px다.

## 재현 방법과 확인 범위

1. Chrome 159와 agent-browser가 설치된 환경에서 `node tools/css-reference/verify-image-ratio.mjs`를 실행한다. 실행 파일을 직접 선택하려면 `AGENT_BROWSER_BIN`을 지정한다. [재측정 도구](../../../../tools/css-reference/verify-image-ratio.mjs)는 원본 해시를 확인하고 360 × 780 CSS px에서 그림 디코드와 두 프레임을 기다린다. 브라우저에는 입력 스타일만 전달한다. [기준 1,200개](../../../../tests/fixtures/css/references/image-ratio-limits-cases.json)와 기존 288개를 비교한다.
2. `cargo test --locked -p spinon-runtime --lib -- image_ratio`로 [런타임 검사](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/image_ratio.rs)를 실행한다. Block, Flex 네 방향, Flex 안의 Grid에 각각 200개 조합을 적용한다. 테두리 상자 크기는 1/64 CSS px 이내, 계산된 비율 문자열은 정확히 같아야 한다. 별도로 초기 → 변경 → 초기의 세 문서에서 29개 상자의 좌표와 크기, 20개 그림의 자연 크기와 그리기 위치, 터치 영역을 확인한다. 측정값 누락, 미완료 이미지, 깨진 PNG, 지원하지 않는 제한도 검사한다.
3. 별도 빌드용 사본의 `examples/bootstrap/index.html`에 공통 입력을 복사한다. 초기 화면은 원래 `examples/bootstrap/root-app.js`를 사용하고 변경 화면은 파일 끝에 줄바꿈 하나와 변경 코드를 붙인다. 각각 `SPINON_ENABLE_C04_RUNTIME_GPU=1`로 Android와 iOS 앱을 순차 빌드한다. 설치 파일과 번들을 확인하고 새로 시작한 앱에서 V8이 실행된 뒤 첫 화면을 캡처한다. 두 상태 모두 상자 32개와 이미지 20개를 제출했다. 문서와 렌더 트리 리비전은 초기 2, 변경 3이다.
4. `node --test tools/css-reference/image-ratio.test.mjs`로 [화면 검사](../../../../tools/css-reference/image-ratio-checks.mjs)를 실행한다. 원본에서 Android 상단 128px와 iOS 상단 186px를 제외한다. 그림, 테두리와 하단 막대 경계의 차이는 같은 배율의 Chrome과 1물리 픽셀 이내, 그림 사분면 내부 표본의 RGB 차이는 지정색과 채널별 2 이내다. 이전 캡처로 바꿔 해시를 갱신해도 이 검사는 실패한다.
5. 두 파일을 복원하고 원래 앱을 양쪽에서 다시 빌드해 상자 3개를 표시했다. APK와 iOS 번들의 기본 자산을 대조했다. Android 공유 라이브러리와 iOS 실행 파일에서 시험용 HTML, 기준 JSON 두 개, 테스트 함수가 검출되지 않았다. 런타임 테스트 실행 파일에서는 같은 항목을 확인했다.

1,200개 조합은 호스트 Rust와 Chrome에서 실행했다. 모바일에서는 그림 20개가 있는 공통 장면을 비교했다. 글꼴, 화면 전체의 픽셀 일치, 실기기 GPU, 한 실행 내 연속 프레임, 로딩 전 동작은 검증 범위에서 제외했다. 이 시점에서 거부하던 숫자 비율과 백분율 최소·최대 크기의 결합은 [C14.8](../image-percent-limits/README.md)에서 지원한다.
