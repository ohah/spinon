# 글 사이의 이미지와 상자

[계획](../../../../plan/c15-7-root-html-inline-boxes.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#글-사이의-이미지와-상자) · [검사 기록](checks.log)

제목 옆의 개수, 글 앞의 그림, 꼬리표, 색 견본, 단추를 글과 같은 줄에 놓는다. V8 코드로 숨긴 꼬리표를 보이게 하면 줄에 들어가지 않는 꼬리표가 다음 줄로 넘어가고 아래의 카드가 내려간다.

![꼬리표를 보이게 하기 전과 뒤의 Chrome과 Android, iOS](compare.png)

| 비교 | 조건 | 같음 |
| --- | ---: | ---: |
| 문단의 크기와 상자의 자리, 글줄 | 문단 779 · 상자 3,221 | 779 |
| 글과 겹친 상자의 픽셀 | 260 | 260 |
| 배율 2.625에서 본 픽셀 | 80 | 80 |
| 배율 2.625에서 밑줄이 덮는 행 | 12 | 12 |
| 입력을 받는 요소 | 점 289,160 | 289,160 |

- 자리는 0.12px까지 같은 것으로 본다. Chrome은 길이를 1/64px 단위로 자른다.
- 입력은 점 312,000개 가운데 상하좌우 1픽셀 옆에서 대상이 달라지는 점과, 요소가 자신의 상자와 글자 밖에서 입력을 받는 점을 빼고 비교했다.
- Android 화면에서 글자를 뺀 65만 픽셀 이상이 두 상태 모두 채널 차이 3 이하다. 둥근 모서리의 곡선 위에서 섞인 픽셀만 12까지 다르다.
- [HTML](../../../../tests/fixtures/css/c15/root-html-inline-block.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c15/root-html-inline-block-update.js)로 클래스와 스타일을 바꾼다. Android에서 변경 전과 후를 각각 설치해 실행했다. 상자는 20개와 21개를 그렸다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 · iOS의 글꼴 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Chrome 159 · 배율 2.625 | [화면](chrome-initial-2.625.png) | [화면](chrome-changed-2.625.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

iOS 화면은 2026-12-26에 iPhone 17 Pro 시뮬레이터(iOS 26.2)에서 확인했다. 배율 3의 Chrome은 [앱과 같은 글꼴](../../../../tools/css-reference/shoot-ios-fonts.mjs)로 배치했고, 비교에서 뺄 글자의 자리도 그 화면에서 쟀다.

## 함께 고친 것

- 줄 상자의 빈 곳도 글을 담은 요소가 입력을 받는다. 전에는 글자가 차지하는 높이만 입력을 받아서, 줄 높이가 큰 글이 뒤의 상자와 겹치면 대상이 Chrome과 달랐다.
- `button`의 기본 `box-sizing`을 Chrome과 같은 `border-box`로 바꿨다. 너비를 정한 단추가 안쪽 여백만큼 넓었다.
- 바깥 요소의 밑줄을 절대 위치 상자 안의 글에 잇지 않는다.
- 배율이 있는 화면에서 안쪽 여백이 있는 인라인 요소의 글자가 Chrome보다 1픽셀 아래에 놓이던 것을 고쳤다.

## 비교와 재현

1. `node tools/css-reference/verify-inline-atoms.mjs`와 `verify-inline-atom-pixels.mjs`는 Chrome에서 자리와 픽셀, 입력을 다시 읽는다. 문서는 [생성기](../../../../tools/css-reference/inline-atom-samples.mjs)로 만든다. `verify-root-html-inline-block.mjs`는 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-inline-block.json)를 다시 잰다.
2. `cargo test --locked -p spinon-text-layout -- paragraph_boxes`는 [글 사이의 상자를 놓는 줄](../../../../crates/spinon-text-layout/src/tests/paragraph_boxes.rs)을 검사한다.
3. `cargo test --locked -p spinon-runtime --lib -- flex_tests::inline_atoms`는 [자리와 픽셀, 입력, 밑줄, 두 상태, 60단계로 겹친 상자](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/inline_atoms.rs)를 비교한다.
4. `node --test tools/css-reference/root-html-inline-block.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-inline-block.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙을 하나씩 틀리게 바꾼 결과는 검사 기록에 있다.

## 남은 차이

- 바깥 여백이 음수여서 너비가 0보다 작아진 상자는 줄을 나누는 자리가 Chrome과 다를 수 있다.
- 줄이 높이를 정한 상자의 위아래로 넘치면 Chrome은 글자가 없는 곳에서도 입력을 받는 경우가 있다. 이 화면은 글자와 상자만 입력을 받는다.
- 실기기와 하드웨어 GPU에서는 확인하지 않았다.
