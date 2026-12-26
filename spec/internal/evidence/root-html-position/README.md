# 옮긴 상자와 겹치는 순서

[계획](../../../../plan/c12-6-root-html-position.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#옮긴-상자와-겹치는-순서) · [검사 기록](checks.log)

`position: relative`로 상자를 제자리에서 옮기고 `z-index`로 위아래를 정한다. V8 코드로 가운데 카드를 왼쪽으로 옮기고 맨 위로 올리면, 원래 자리는 비어 있고 다음 카드를 덮는다.

![가운데 카드를 올리기 전과 뒤의 Chrome과 Android, iOS](compare.png)

| 비교 | 조건 | 같음 |
| --- | ---: | ---: |
| 겹친 상자의 픽셀 | 274 | 274 |
| 입력을 받는 요소 | 점 328,800 | 328,800 |

- Android 화면에서 글자를 뺀 모든 픽셀이 두 상태에서 같은 배율로 띄운 Chrome과 채널 차이 3 이하다. 화면마다 50만 픽셀이 넘는다.
- [HTML](../../../../tests/fixtures/css/c12/root-html-position.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c12/root-html-position-update.js)로 카드를 올린다. Android에서 변경 전과 후를 각각 설치해 실행했다. 두 상태 모두 상자 13개와 텍스트 6개를 그렸다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 · iOS의 글꼴 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Chrome 159 · 배율 2.625 | [화면](chrome-initial-2.625.png) | [화면](chrome-changed-2.625.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

iOS 화면은 2026-12-26에 iPhone 17 Pro 시뮬레이터(iOS 26.2)에서 확인했다. 배율 3의 Chrome은 [앱과 같은 글꼴](../../../../tools/css-reference/shoot-ios-fonts.mjs)로 배치했고, 글자의 자리는 Android와 같은 기준으로 뺐다.

## 비교와 재현

1. `node tools/css-reference/verify-stacking.mjs`는 Chrome에서 픽셀과 입력을 받는 요소를 다시 읽는다. 문서는 [생성기](../../../../tools/css-reference/stacking-samples.mjs)로 만든다. `node tools/css-reference/verify-root-html-position.mjs`는 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-position.json)를 다시 잰다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::stacking`은 [장면의 픽셀과 입력, 두 상태의 상자, 거부하는 위치](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/stacking.rs)를 비교한다.
3. `node --test tools/css-reference/root-html-position.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-position.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙 열여섯 가지를 하나씩 틀리게 바꾸면 모두 하나 이상의 검사가 실패한다.

## 남은 차이

- 인라인 요소의 `position: relative`는 [C12.10](../root-html-inline-relative/README.md), `absolute`와 `fixed`는 [C12.7](../root-html-absolute/README.md), `sticky`는 [C12.9](../root-html-sticky/README.md)에서 다룬다.
- 상자의 변이 정확히 반 픽셀에 놓이면 Chrome과 한 픽셀 다를 수 있다. Chrome은 백분율을 계산할 때마다 1/64픽셀 단위로 내린다.
- macOS의 Chrome은 글자 옆의 한 픽셀을 5%쯤 번지게 칠한다. 이 픽셀은 채널 차이 15까지 같은 것으로 보았다.
- 실기기와 하드웨어 GPU에서는 확인하지 않았다.
