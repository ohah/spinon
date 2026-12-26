# 줄 안의 요소 옮기기와 반투명

[계획](../../../../plan/c12-10-root-html-inline-relative.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#줄-안의-요소-옮기기) · [검사 기록](checks.log)

커피를 소개하는 카드다. 제목 옆의 표시와 첨자, 겹친 꼬리표, 막대의 손잡이를 줄 안에서 옮기고 품절된 이름을 흐리게 한다. V8 코드로 표시를 내리고 둘째 꼬리표를 앞으로 꺼내고 손잡이를 옮기고 품절을 풀어도, 앞뒤의 글은 움직이지 않는다.

![처음과 변경 후의 Chrome과 Android, iOS](compare.png)

| 비교 | 조건 | 같음 |
| --- | ---: | ---: |
| [문서의 픽셀](../../../../tests/fixtures/css/references/inline-relative-pages.json) · 배율 1 | 150 | 150 |
| [문서의 픽셀](../../../../tests/fixtures/css/references/inline-relative-pages-2.625.json) · 배율 2.625 | 150 | 150 |
| 입력을 받는 요소 · 점 46,285개 | 150 | 150 |
| 스크롤 범위 | 150 | 150 |

- 규칙을 하나씩 담은 문서가 34가지, 무작위로 섞은 문서가 116가지다. 입력은 점 56,100개 가운데 상하좌우 1픽셀 옆에서 대상이 달라지는 점을 빼고 비교했다. 인라인 요소를 누르면 그 요소를 담은 상자가 입력을 받으므로 Chrome의 대상도 상자로 바꾸어 비교했다.
- 글자의 가장자리가 아닌 픽셀은 채널 차이가 20보다 작아야 같다고 본다. 옅은 배경이 한 픽셀 어긋난 것도 찾는다.
- 기준에 없는 무작위 문서 348가지를 마지막 코드로 두 배율에서 비교했다. 347가지가 같았고, 한 가지는 둥근 테두리의 이음새에서 섞인 색만 달랐다. 인라인 요소를 옮기지 않아도 생기는 차이다.
- Android 에뮬레이터의 두 화면은 글자를 뺀 48만 픽셀 가운데 둥근 모서리의 곡선 위에서 섞인 250개 이하만 채널 차이가 3보다 크고, 가장 큰 차이는 10이다.
- [HTML](../../../../tests/fixtures/css/c12/root-html-inline-relative.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c12/root-html-inline-relative-update.js)로 자리와 불투명도를 바꾼다. Android에서 변경 전과 후를 각각 설치해 실행했다. 두 상태 모두 상자 12개를 그렸다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 · iOS의 글꼴 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Chrome 159 · 배율 2.625 | [화면](chrome-initial-2.625.png) | [화면](chrome-changed-2.625.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

iOS 화면은 2026-12-26에 iPhone 17 Pro 시뮬레이터(iOS 26.2)에서 확인했다. 배율 3의 Chrome은 [앱과 같은 글꼴](../../../../tools/css-reference/shoot-ios-fonts.mjs)로 배치했고, 비교에서 뺄 글자의 자리도 그 화면에서 쟀다.

## 함께 바꾼 것

- `line-height:0`을 받는다. 초기화 CSS가 `sub`와 `sup`에 쓴다. 높이가 0인 줄이 있는 블록은 위아래 여백을 합치지 않는다.
- 글자보다 낮은 줄에 여백이나 글이 없는 요소가 있으면 줄이 높아지던 것을 고쳤다.
- `vertical-align:middle`을 겹쳐 쓴 글이 둘째 줄에서 1픽셀 어긋나던 것을 고쳤다. Chrome은 `x` 높이의 절반을 버리지 않고 반올림한다.
- 인라인 요소의 여백에서 화면 픽셀의 1/64보다 작은 부분을 버린다. 배경이 1픽셀 어긋날 때가 있었다.
- 위치를 정하지 않은 `absolute`와 `fixed` 상자가 인라인 요소 안의 맨 앞에 있을 때의 자리를 Chrome에 맞췄다.
- 쌓임 맥락을 만든 상자에 바로 놓인 글에서는, 줄의 빈 곳보다 음수 층이 먼저 입력을 받는다.
- 문단의 왼쪽이나 위로 나간 둥근 배경의 가장자리가 매끄럽지 않던 것을 고쳤다.

## 비교와 재현

1. `node tools/css-reference/verify-inline-relative.mjs`는 Chrome에서 문서의 픽셀과 입력, 스크롤 범위를 다시 읽는다. 문서는 [생성기](../../../../tools/css-reference/inline-relative-samples.mjs)로 만든다. `verify-root-html-inline-relative.mjs`는 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-inline-relative.json)를 다시 잰다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::inline_relative`는 [픽셀과 입력, 스크롤 범위, 거부하는 요소](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/inline_relative.rs)를 비교한다.
3. `node --test tools/css-reference/root-html-inline-relative.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-inline-relative.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙을 하나씩 틀리게 바꾼 결과는 검사 기록에 있다.

## 남은 차이

- 인라인 요소의 `sticky`는 요소를 밝혀 거부한다. 인라인 요소를 기준으로 놓는 `position:absolute`는 [C12.11](../root-html-inline-absolute/README.md)에서 더했다.
- 닫는 여백 바로 앞에 `fixed` 상자가 있고 그 여백만 줄에 들어가지 않으면, Chrome은 앞의 낱말을 그 줄에 두지만 이 화면은 다음 줄로 넘겼다. [C12.11](../root-html-inline-absolute/README.md)에서 고쳤고, 거기에 적은 두 자리만 남아 있다.
- 오른쪽에서 왼쪽으로 쓰는 문단에서 줄 끝의 공백 뒤에 글이 없는 요소가 있으면, Chrome은 바깥 요소의 배경 일부까지 함께 옮긴다. 이 화면은 바깥 요소의 배경을 제자리에 둔다.
- 실기기와 하드웨어 GPU에서는 확인하지 않았다.
