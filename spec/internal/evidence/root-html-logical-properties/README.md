# 글의 방향을 따르는 크기와 여백

[계획](../../../../plan/c07-5-root-html-logical-properties.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#글의-방향을-따르는-크기와-여백) · [검사 기록](checks.log)

`margin-inline-start`처럼 글이 시작하는 쪽과 끝나는 쪽으로 여백과 테두리, 크기를 정한다. V8 코드로 글의 방향만 바꾸면 같은 스타일의 말풍선이 좌우로 뒤집힌다.

![왼쪽에서 시작하는 화면과 오른쪽에서 시작하는 화면의 Chrome과 Android, iOS](compare.png)

| 비교 | 조건 | 같음 |
| --- | ---: | ---: |
| 논리 속성과 물리 속성을 섞은 상자의 픽셀 · 배율 1 | 180 | 180 |
| 같은 상자의 픽셀 · 배율 2.625 | 180 | 180 |

- 같은 뜻의 물리 속성으로 쓴 요소와 계산한 스타일이 같은지 선언 10묶음을 두 방향에서 비교했다.
- Android 화면에서 글자를 뺀 모든 픽셀이 두 방향에서 같은 배율로 띄운 Chrome과 채널 차이 3 이하다. 화면마다 40만 픽셀이 넘는다.
- [HTML](../../../../tests/fixtures/css/c07/root-html-logical-properties.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c07/root-html-logical-properties-update.js)로 방향을 바꾼다. Android에서 변경 전과 후를 각각 설치해 실행했다. 두 상태 모두 상자 10개와 텍스트 5개를 그렸다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 · iOS의 글꼴 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Chrome 159 · 배율 2.625 | [화면](chrome-initial-2.625.png) | [화면](chrome-changed-2.625.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

iOS 화면은 2026-12-26에 iPhone 17 Pro 시뮬레이터(iOS 26.2)에서 확인했다. 배율 3의 Chrome은 [앱과 같은 글꼴](../../../../tools/css-reference/shoot-ios-fonts.mjs)로 배치했고, 글자의 자리는 Android와 같은 기준으로 뺐다.

## 비교와 재현

1. `node tools/css-reference/verify-logical-properties.mjs`는 Chrome에서 픽셀을 다시 읽는다. 상자는 [생성기](../../../../tools/css-reference/logical-property-samples.mjs)로 만든다. `node tools/css-reference/verify-root-html-logical-properties.mjs`는 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-logical-properties.json)를 다시 잰다.
2. `cargo test --locked -p spinon-style --lib -- root_html_initial_only`는 [같은 뜻의 물리 속성](../../../../crates/spinon-style/src/stylo_dom/cascade/runtime_layout_tests/root_html_initial_only.rs)과 비교한다.
3. `cargo test --locked -p spinon-runtime --lib -- flex_tests::logical_properties`는 [장면의 픽셀과 두 상태의 상자](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/logical_properties.rs)를 비교한다.
4. `node --test tools/css-reference/root-html-logical-properties.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-logical-properties.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙 다섯 가지를 하나씩 틀리게 바꾸면 모두 하나 이상의 검사가 실패한다.

## 남은 차이

- 세로쓰기는 지원하지 않는다. 그래서 `block` 방향은 언제나 위에서 아래다.
- 테두리가 만나는 대각선의 픽셀은 색을 섞는 비율이 조금 달라서 채널 차이가 60까지 났다. 실선끼리 만나는 자리는 [C28.1](../root-html-buttons/README.md)에서 맞췄다.
- 실기기와 하드웨어 GPU에서는 확인하지 않았다.
