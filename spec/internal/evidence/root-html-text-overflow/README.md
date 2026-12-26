# 넘친 글을 줄임표로 줄이기

[계획](../../../../plan/c16-6-root-html-text-overflow.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#넘친-글-줄이기) · [검사 기록](checks.log)

재생 목록에서 긴 제목을 한 줄로 줄인다. V8 코드로 목록을 좁히면 긴 제목이 더 줄고, 마지막 제목의 뒤에 있는 표시가 숨는다. 줄임표만 다른 색으로 그려 자리를 구별했다.

![목록을 좁히기 전과 뒤의 Chrome과 Android, iOS](compare.png)

| 비교 | 조건 | 같음 |
| --- | ---: | ---: |
| 넘친 줄을 줄인 카드의 픽셀 | 375 | 375 |
| 배율 2.625에서 본 픽셀 | 80 | 80 |
| 입력을 받는 요소 | 점 435,507 | 435,507 |

- 입력은 점 450,000개 가운데 상하좌우 1픽셀 옆에서 대상이 달라지는 점과, 아래의 카드 3가지를 빼고 비교했다.
- Android 화면에서 긴 제목만 줄임표로 끝나고, 줄임표가 글자의 뒤에 있으며 제목의 너비를 넘지 않는지 색으로 확인했다. 글자를 뺀 30만 픽셀 이상은 두 상태 모두 Chrome과의 채널 차이가 3 이하다. 둥근 모서리의 곡선 위에서 섞인 픽셀만 12까지 다르다.
- 새로 읽는 속성 가운데 `appearance`, `backdrop-filter`, `scroll-behavior` 등 10가지에 초기값이 아닌 값을 써서 거부하는지 확인했다.
- [HTML](../../../../tests/fixtures/css/c16/root-html-text-overflow.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c16/root-html-text-overflow-update.js)로 목록의 너비를 바꾼다. Android에서 변경 전과 후를 각각 설치해 실행했다. 두 상태 모두 상자 18개를 그렸다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 · iOS의 글꼴 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Chrome 159 · 배율 2.625 | [화면](chrome-initial-2.625.png) | [화면](chrome-changed-2.625.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

iOS 화면은 2026-12-26에 iPhone 17 Pro 시뮬레이터(iOS 26.2)에서 확인했다. 배율 3의 Chrome은 [앱과 같은 글꼴](../../../../tools/css-reference/shoot-ios-fonts.mjs)로 배치했고, 글자의 자리는 Android와 같은 기준으로 뺐다.

## 함께 고친 것

오른쪽에서 왼쪽으로 쓰는 줄에서 배경이 있는 요소가 줄바꿈 문자나 줄 끝에서 접힌 공백을 품으면, 배경이 자기 글자를 덮었다. 넘치지 않은 줄에서도 생기던 오류다.

## 비교와 재현

1. `node tools/css-reference/verify-text-overflow.mjs`는 Chrome에서 픽셀과 입력을 다시 읽는다. 카드는 [생성기](../../../../tools/css-reference/text-overflow-samples.mjs)로 만든다. `verify-root-html-text-overflow.mjs`는 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-text-overflow.json)를 다시 잰다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::text_overflow`는 [픽셀과 입력, 두 상태, 받지 않는 값, 페이지에 직접 쓴 글, 요소 1만 2천 개가 있는 줄](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/text_overflow.rs)을 비교한다.
3. `cargo test --locked -p spinon-style --lib -- root_html_initial_only`는 [지원하지 않는 속성을 거부하는지](../../../../crates/spinon-style/src/stylo_dom/cascade/runtime_layout_tests/root_html_initial_only.rs) 확인한다.
4. `node --test tools/css-reference/root-html-text-overflow.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-text-overflow.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙을 하나씩 틀리게 바꾼 결과는 검사 기록에 있다.

## 남은 차이

- Chrome은 숨긴 상자가 층이거나 넘친 내용을 자르면, 그 안의 보이지 않는 글자에도 입력을 준다. 이 화면은 숨긴 상자에 입력을 주지 않는다. 이런 카드 3가지의 입력은 비교하지 않았다.
- 낱말 하나만 있는 줄의 바로 뒤에서 여백이 있는 요소가 공백으로 시작하면, Chrome은 다음 줄로 넘어간 여백까지 세어 앞줄에 줄임표를 놓는다. 이 화면은 놓지 않는다.
- 줄을 나누는 문단에서 상자나 공백까지 줄이 꽉 찬 뒤 여백이 있는 요소가 바로 줄바꿈을 품으면, Chrome은 그 줄바꿈을 다음 줄로 넘긴다. 이 화면은 앞줄에 둔다. 줄임표를 쓰지 않아도 생기는 차이다.
- 방향이 다른 글이 한 줄에 섞이면 잘리는 쪽이 다를 수 있다. 비교하지 않았다.
- 글꼴에 `…`가 없으면 마침표 셋을 쓰게 했지만, 시험할 글꼴이 없어서 확인하지 못했다.
- 실기기와 하드웨어 GPU에서는 확인하지 않았다.
