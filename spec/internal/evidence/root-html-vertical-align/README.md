# 줄 안에서 위아래로 맞추기

[계획](../../../../plan/c15-8-root-html-vertical-align.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#줄-안에서-위아래로-맞추기) · [검사 기록](checks.log)

글과 그림의 가운데를 맞추고, 꼬리표와 막대를 줄의 위와 아래에 붙이고, 첨자를 쓴다. V8 코드로 물의 양을 16px 올리면 그 줄이 높아지고 아래의 카드가 내려간다.

![글을 옮기기 전과 뒤의 Chrome과 Android, iOS](compare.png)

| 비교 | 조건 | 같음 |
| --- | ---: | ---: |
| 문단의 크기와 상자의 자리, 글줄 | 문단 477 · 상자 2,080 | 477 |
| 위아래로 옮겨 겹친 카드의 픽셀 | 240 | 240 |
| 배율 2.625에서 본 픽셀 | 80 | 80 |
| 입력을 받는 요소 | 점 267,038 | 267,038 |

- 자리는 0.12px까지 같은 것으로 본다. Chrome은 길이를 1/64px 단위로 자른다.
- 입력은 점 288,000개 가운데 상하좌우 1픽셀 옆에서 대상이 달라지는 점과, 요소가 자신의 상자와 글자 밖에서 입력을 받는 점을 빼고 비교했다.
- Android 화면에서 글자를 뺀 60만 픽셀 이상이 두 상태 모두 채널 차이 3 이하다. 둥근 모서리의 곡선 위에서 섞인 픽셀만 12까지 다르다.
- [HTML](../../../../tests/fixtures/css/c15/root-html-vertical-align.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c15/root-html-vertical-align-update.js)로 스타일을 바꾼다. Android에서 변경 전과 후를 각각 설치해 실행했다. 두 상태 모두 상자 16개를 그렸다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 · iOS의 글꼴 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Chrome 159 · 배율 2.625 | [화면](chrome-initial-2.625.png) | [화면](chrome-changed-2.625.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

iOS 화면은 2026-12-26에 iPhone 17 Pro 시뮬레이터(iOS 26.2)에서 확인했다. 배율 3의 Chrome은 [앱과 같은 글꼴](../../../../tools/css-reference/shoot-ios-fonts.mjs)로 배치했고, 비교에서 뺄 글자의 자리도 그 화면에서 쟀다.

## 함께 고친 것

비교할 문단을 늘리면서 [글 사이의 이미지와 상자](../root-html-inline-block/README.md)에서 놓친 규칙을 찾았다. 그 검사의 문단도 늘렸다.

- 상자의 바로 앞에 줄바꿈 없는 공백이나 여는 괄호, 따옴표가 있으면 너비를 잴 때 상자와 떼지 않는다. 정해진 너비에 글을 놓을 때는 전처럼 나눌 수 있다. `min-content`와 내용에 맞춘 너비가 Chrome보다 좁게 나왔다.
- 여백 때문에 비어 있는 상자만 다음 줄로 넘어갈 때 그 앞의 상자까지 함께 넘어가지 않는다.
- 낱말 하나뿐인 줄에서 여백이 있는 요소가 공백으로 시작하고 바로 뒤에 다른 요소가 오면, 여백은 넘친 채로 그 줄에 남는다.
- `word-break:break-all`에서 공백으로 끝나는 요소의 여백을 가장 넓은 글자 묶음에 더해 너비를 잰다.
- 윗줄과 취소선의 자리는 픽셀에 맞추기 전의 기준선에서 재고, 밑줄이 피할 획도 그 자리에서 찾는다.
- 자리와 여백을 정하는 `img`의 오래된 속성 `align`, `border`, `hspace`, `vspace`를 무시하지 않고 오류로 알린다.

## 비교와 재현

1. `node tools/css-reference/verify-inline-atoms.mjs`와 `verify-inline-atom-pixels.mjs`는 Chrome에서 자리와 픽셀, 입력을 다시 읽는다. 문서는 [생성기](../../../../tools/css-reference/inline-atom-samples.mjs)로 만든다. `verify-root-html-vertical-align.mjs`는 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-vertical-align.json)를 다시 잰다.
2. `cargo test --locked -p spinon-text-layout -- vertical_align`은 [기준선만 쓰는 문단의 줄 높이와, 배율마다 옮기는 거리](../../../../crates/spinon-text-layout/src/tests/vertical_align.rs)를 검사한다.
3. `cargo test --locked -p spinon-runtime --lib -- flex_tests::vertical_align`은 [자리와 픽셀, 입력, 첨자, 받지 않는 값, 두 상태, 200단계로 겹친 요소](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/vertical_align.rs)를 비교한다.
4. `node --test tools/css-reference/root-html-vertical-align.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-vertical-align.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙을 하나씩 틀리게 바꾼 결과는 검사 기록에 있다.

## 남은 차이

- 글꼴의 위아래 크기가 정확히 반 픽셀이면 Chrome보다 1px 클 수 있다. 15px 글의 첨자가 그렇다.
- `white-space:pre-wrap`에서 문단보다 넓은 상자 뒤에 보존한 공백이 있고 바로 줄을 바꾸면 Chrome보다 한 줄 적다.
- 실기기와 하드웨어 GPU에서는 확인하지 않았다.
