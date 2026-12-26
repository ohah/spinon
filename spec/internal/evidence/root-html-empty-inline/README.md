# 글이 없는 인라인 요소

[계획](../../../../plan/c15-9-root-html-empty-inlines.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#글이-없는-인라인-요소) · [검사 기록](checks.log)

도시 사이의 선과 막대, 색인의 색 표시를 글 없는 `span`으로 그린다. V8 코드로 첫 구간의 선을 늘이면 마지막 도시가 다음 줄로 넘어가고 아래의 카드가 28px 내려간다. 전에는 이 화면 전체가 오류로 끝났다.

![선을 늘이기 전과 뒤의 Chrome과 Android, iOS](compare.png)

| 비교 | 조건 | 같음 |
| --- | ---: | ---: |
| 문단의 크기와 요소의 상자, 글줄 | 문단 1,239 · 요소 2,506 | 1,239 |
| 앞뒤와 겹친 카드의 픽셀 | 203 | 203 |
| 배율 2.625에서 본 픽셀 | 80 | 80 |
| 입력을 받는 요소 | 점 233,174 | 233,174 |

- 자리는 0.12px까지 같은 것으로 본다. Chrome은 길이를 1/64px 단위로 자른다.
- 입력은 점 243,600개 가운데 상하좌우 1픽셀 옆에서 대상이 달라지는 점과, 요소가 자신의 상자와 글자 밖에서 입력을 받는 점을 빼고 비교했다.
- Android 화면에서 글자를 뺀 50만 픽셀 이상이 두 상태 모두 채널 차이 3 이하다. 둥근 모서리의 곡선 위에서 섞인 픽셀만 12까지 다르다.
- [HTML](../../../../tests/fixtures/css/c15/root-html-empty-inline.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c15/root-html-empty-inline-update.js)로 스타일을 바꾼다. Android에서 변경 전과 후를 각각 설치해 실행했다. 두 상태 모두 상자 10개를 그렸다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 · iOS의 글꼴 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Chrome 159 · 배율 2.625 | [화면](chrome-initial-2.625.png) | [화면](chrome-changed-2.625.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

iOS 화면은 2026-12-26에 iPhone 17 Pro 시뮬레이터(iOS 26.2)에서 확인했다. 배율 3의 Chrome은 [앱과 같은 글꼴](../../../../tools/css-reference/shoot-ios-fonts.mjs)로 배치했고, 비교에서 뺄 글자의 자리도 그 화면에서 쟀다.

## 함께 고친 것

비교할 문단을 늘리면서 글이 없는 요소와 관계없이 전부터 있던 오류를 찾았다.

- 이미지만 든 요소의 그리는 순서가 틀려서, 뒤에 있는 요소의 배경이 자기 글자를 덮었다.
- `white-space:nowrap`인 문단에서 인라인 요소의 여백이 줄을 넘으면 비정상 종료했다.
- 여백으로 끝나거나 `br` 앞에서 시작하는 요소가 있으면 `min-content`가 Chrome보다 좁거나 넓었다.
- 줄의 끝에 있는 공백뿐인 요소가 오른쪽 여백을 잃었다. 그 여백이 줄을 넘으면 앞의 낱말과 함께 다음 줄로 보낸다.
- 이미지의 바로 뒤에서 끝나는 음수 여백을 세지 않아 이미지가 일찍 다음 줄로 넘어갔다.
- `top`이나 `bottom`에 맞춘 줄의 높이에 요소의 위아래 테두리를 넣지 않았다.
- 음수 여백 때문에 줄의 밖으로 나간 글자가 입력을 받지 못했다.

## 비교와 재현

1. `node tools/css-reference/verify-empty-inlines.mjs`와 `verify-empty-inline-pixels.mjs`는 Chrome에서 자리와 픽셀, 입력을 다시 읽는다. 문서는 [생성기](../../../../tools/css-reference/empty-inline-samples.mjs)로 만든다. `verify-root-html-empty-inline.mjs`는 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-empty-inline.json)를 다시 잰다.
2. `cargo test --locked -p spinon-text-layout -- text_indent`는 [글이 없는 문단의 들여쓰기](../../../../crates/spinon-text-layout/src/tests/c11_4_text_indent_flags.rs)를 검사한다.
3. `cargo test --locked -p spinon-runtime --lib -- flex_tests::empty_inlines`는 [자리와 픽셀, 입력, 두 상태, 200단계로 겹친 요소](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/empty_inlines.rs)를 비교한다.
4. `node --test tools/css-reference/root-html-empty-inline.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-empty-inline.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙을 하나씩 틀리게 바꾼 결과는 검사 기록에 있다.

## 남은 차이

기준에 없는 무작위 문단 5,427개 가운데 3개, 카드 600가지 가운데 2가지가 Chrome과 달랐다. 줄보다 넓은 상자와 음수 여백을 일부러 늘린 문단 7,000개에서는 58개가 달랐다. 확인한 원인은 다음과 같다.

- 상자 뒤에서 줄이 넘친 다음에 공백과 글이 없는 요소로 시작하는 요소는 Chrome에서 다음 줄에 있고, 이 화면에서는 앞줄에서 시작한다. 글이 없는 요소가 공백보다 앞에 있으면 다음 줄의 처음에 공백이 남는다.
- 붙임표로 끝난 낱말이 혼자서 줄을 넘으면, 바로 뒤에서 글이 없는 요소로 시작하는 요소를 Chrome은 그 줄에 두고 이 화면은 다음 줄로 보낸다.
- `overflow-wrap:anywhere`나 `word-break:break-all`에서 줄을 넘은 요소가 `br`로 시작하거나 `br` 앞에 있으면 나누는 자리가 다를 수 있다.
- 내용에 맞춘 너비를 잴 때 글 뒤에 음수 여백이 여러 겹으로 이어지면 너비가 다를 수 있다.
- 오른쪽에서 왼쪽으로 쓰는 줄에서 두 겹 이상의 요소가 음수 여백이 있는 글이 없는 요소로 함께 끝나면, Chrome은 안쪽 요소의 상자에서만 그 여백을 빼지 않는다. 여러 조각으로 나뉜 요소의 밑줄은 Chrome이 위쪽 여백을 빼먹은 자리에 그어서 비교하지 않았다.
- 실기기와 하드웨어 GPU에서는 확인하지 않았다.
