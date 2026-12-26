# 요소의 앞뒤에 상자 덧붙이기

[계획](../../../../plan/c12-8-root-html-generated-content.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#요소의-앞뒤에-상자-덧붙이기) · [검사 기록](checks.log)

배송 단계의 점과 선, 꼬리표, 제목의 머리표, 금액의 이름과 단위를 모두 `::before`와 `::after`로 그린다. V8 코드로 세 번째 단계를 끝내면 점이 채워지고 꼬리표가 생긴다. 금액의 이름은 속성에서 읽으므로 속성을 바꾸면 따라 바뀐다.

![단계를 끝내기 전과 뒤의 Chrome과 Android, iOS](compare.png)

| 비교 | 조건 | 같음 |
| --- | ---: | ---: |
| 상자를 덧붙인 카드의 픽셀 | 462 | 462 |
| 배율 2.625에서 본 픽셀 | 80 | 80 |
| 입력을 받는 요소 | 점 546,043 | 546,043 |

- 입력은 점 554,400개 가운데 상하좌우 1픽셀 옆에서 대상이 달라지는 점을 빼고 비교했다. 인라인 요소를 누르면 그것을 담은 문단이 받는 것도 같은 것으로 본다. 이 화면이 전부터 쓰던 규칙이다.
- 기준에 없는 무작위 카드 2,400가지에서 픽셀은 모두 같고 입력은 4가지가 다르다. 넷 다 `white-space:pre-wrap`에서 줄 밖으로 넘친 끝 공백이며 [C15.10](../root-html-inline-white-space/README.md)에서 고쳤다. 처음에는 픽셀도 2가지가 달라서 아래의 들여쓰기와 익명 항목을 고쳤다.
- Android 화면에서 머리표와 선, 점, 꼬리표가 제자리에 제 색으로 있는지 확인했다. 글자를 뺀 40만 픽셀 이상은 두 상태 모두 Chrome과의 채널 차이가 3 이하다. 둥근 모서리의 곡선 위에서 섞인 픽셀만 12까지 다르다.
- [HTML](../../../../tests/fixtures/css/c12/root-html-generated-content.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c12/root-html-generated-content-update.js)로 클래스와 속성을 바꾼다. Android에서 변경 전과 후를 각각 설치해 실행했다. 두 상태 모두 상자 21개를 그렸다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 · iOS의 글꼴 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Chrome 159 · 배율 2.625 | [화면](chrome-initial-2.625.png) | [화면](chrome-changed-2.625.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

iOS 화면은 2026-12-26에 iPhone 17 Pro 시뮬레이터(iOS 26.2)에서 확인했다. 배율 3의 Chrome은 [앱과 같은 글꼴](../../../../tools/css-reference/shoot-ios-fonts.mjs)로 배치했고, 글자의 자리는 Android와 같은 기준으로 뺐다.

## 함께 고친 것

- 줄바꿈으로 끝난 글의 뒤에 자리를 정하지 않은 절대 위치 상자가 있으면 `text-indent`만큼 들여 썼다. Chrome은 들여 쓰지 않는다.
- 글이 비었거나 공백뿐인 flex와 grid 상자에 익명 항목이 없어서, `padding`이나 `align-items`가 있으면 상자가 줄에 놓이는 높이가 달랐다. Chrome처럼 항목을 만든다.
- 줄 수를 정하지 않은 `display:-webkit-box`에 직접 놓인 공백을 그렸다. Chrome은 두 인라인 요소 사이의 공백만 있는 글을 버린다. [C16.7의 카드](../root-html-line-clamp/README.md)에 18가지를 더해 비교한다.
- 효과가 없는 `clear`와, 보통 요소에 쓴 `content`의 글 때문에 화면 전체가 오류로 끝나지 않는다.

## 비교와 재현

1. `node tools/css-reference/verify-generated-content.mjs`는 Chrome에서 픽셀과 입력을 다시 읽는다. 카드는 [생성기](../../../../tools/css-reference/generated-content-samples.mjs)로 만든다. `verify-root-html-generated-content.mjs`는 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-generated-content.json)를 다시 잰다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::generated_content`는 [픽셀과 입력, 두 상태, 받지 않는 상자](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/generated_content.rs)를 비교한다.
3. `cargo test --locked -p spinon-core --lib -- generated`는 [문서 사본에 넣은 노드와 번호](../../../../crates/spinon-core/src/document/generated_tests.rs)를 확인한다.
4. `node --test tools/css-reference/root-html-generated-content.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-generated-content.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙을 하나씩 틀리게 바꾼 결과는 검사 기록에 있다.

## 남은 차이

- `counter()`와 `counters()`, 따옴표, `url()` 그림은 받지 않는다. 이유를 알리며 거부한다.
- 인라인 요소 안에 만든 블록은 거부한다. 보통 요소에서도 받지 않는 조합이다. 줄 안에 놓인 상자의 `position:relative`와 `opacity`는 [C12.10](../root-html-inline-relative/README.md)부터 받는다.
- 인라인 상자에 따로 쓴 `white-space`와 `content:"\a"; white-space:pre`로 줄을 바꾸는 방법은 [C15.10](../root-html-inline-white-space/README.md)에서 지원한다.
- 실기기와 하드웨어 GPU에서는 확인하지 않았다.
