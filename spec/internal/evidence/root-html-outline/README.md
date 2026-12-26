# 상자를 두르는 아우트라인

[계획](../../../../plan/c22-6-root-html-outline.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#요소를-두르는-선) · [검사 기록](checks.log)

고른 요금제를 굵은 `outline`으로 두른다. V8 코드로 다른 요금제를 고르면 선만 옮겨 가고 상자와 글은 움직이지 않는다. 두 줄에 걸친 글과, 상자의 안쪽에 그린 점선도 함께 확인한다.

![고른 요금제를 바꾸기 전과 뒤의 Chrome과 Android, iOS](compare.png)

| 비교 | 조건 | 같음 |
| --- | ---: | ---: |
| [상자의 모양](../../../../tests/fixtures/css/references/outline-shapes.json) · 너비, 거리, 모서리 | 260 | 260 |
| [그리는 순서](../../../../tests/fixtures/css/references/outline-orders.json) · 겹친 상자와 글, 층, 자르기 | 200 | 200 |
| [줄 안의 요소](../../../../tests/fixtures/css/references/outline-lines.json) · 여러 줄, 겹친 요소, 상자를 품은 요소 | 200 | 200 |
| [쓰는 방법](../../../../tests/fixtures/css/references/outline-uses.json) · 줄임 속성, 버튼, 목록, 줄임표 | 37 | 37 |
| 배율 2.625에서 본 모양, 줄, 쓰는 방법 | 237 | 237 |

- 기준에 없는 무작위 카드도 660가지씩 일곱 묶음 비교했다. 4,620가지 가운데 9가지가 달랐고, 원인은 모두 남은 차이에 적었다.
- 색이 섞이지 않은 픽셀은 차이가 9보다 작고, 배율 2.625에서는 10보다 작다. 곡선과 점선의 끝에서 섞인 픽셀은 C22.5의 테두리와 같은 만큼 다르다.
- 너비와 거리, 모서리, 모양이 다른 72가지 상자에서 아우트라인이 바깥 상자가 같은 테두리와 똑같이 나뉘는지 확인했다.
- 선을 켜도 상자의 자리와 점 12,000개의 입력이 그대로인지 확인했다.
- Android 화면은 글자를 뺀 68만 픽셀을 Chrome과 비교했다. 둥근 모서리의 곡선과 점선의 끝을 뺀 모든 픽셀이 채널 차이 3 이하다.
- [HTML](../../../../tests/fixtures/css/c22/root-html-outline.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c22/root-html-outline-update.js)로 두 요금제의 선을 바꾼다. Android에서 변경 전과 후를 각각 설치해 실행했다. 두 상태 모두 상자 12개, 텍스트 7개를 제출했다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 · iOS의 글꼴 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Chrome 159 · 배율 2.625 | [화면](chrome-initial-2.625.png) | [화면](chrome-changed-2.625.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

iOS 화면은 2026-12-26에 iPhone 17 Pro 시뮬레이터(iOS 26.2)에서 확인했다. 배율 3의 Chrome은 [앱과 같은 글꼴](../../../../tools/css-reference/shoot-ios-fonts.mjs)로 배치했고, 비교에서 뺄 글자의 자리도 그 화면에서 쟀다.

## 비교와 재현

1. `node tools/css-reference/verify-outlines.mjs`는 Chrome에서 카드의 픽셀을 다시 읽는다. 카드는 [생성기](../../../../tools/css-reference/outline-samples.mjs)로 만든다. `verify-root-html-outline.mjs`는 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-outline.json)를 다시 잰다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::outlines`는 [픽셀과 입력, 두 상태, 받지 않는 값, 요소 4,501개를 두른 문서](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/outlines.rs)를 비교한다.
3. `cargo test --locked -p spinon-render -p spinon-render-wgpu --lib -- outline`은 [테두리와 같은지, 합친 영역의 띠가 맞는지](../../../../crates/spinon-render/src/runtime/outline_tests.rs) 확인하고, WGPU로 그린 픽셀을 읽어 뒤에 오는 상자 위에 놓이는지 본다.
4. `node --test tools/css-reference/root-html-outline.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-outline.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙을 하나씩 틀리게 바꾼 결과는 검사 기록에 있다.

## 남은 차이

- 여러 줄에 걸치거나 상자를 품은 요소를 점선이나 입체 선, 둥근 선으로 두르지 못한다. 이유를 알리며 거부한다. `auto`도 거부한다.
- 오른쪽에서 왼쪽으로 쓰는 줄에서, 배경이나 여백이 있는 요소 안의 요소가 이미지나 글이 없는 요소로 끝나면 Chrome은 그 요소의 선을 안쪽 요소의 선보다 먼저 그린다. 이 화면은 다른 줄처럼 나중에 그린다. 무작위 카드에서 세 가지가 이 경우였다.
- `opacity` 묶음의 맨 끝에 놓인 작은 상자의 안쪽 선이 상자 밖으로 나오면, Chrome은 나온 부분을 자른다. 이 화면은 자르지 않는다. 무작위 카드에서 두 가지가 이 경우였다.
- 줄 끝에서 글이 없는 요소를 앞줄과 다음 줄 가운데 어디에 두는지가 Chrome과 다른 문단이 있다. 무작위 카드에서 세 가지가 이 경우였다. 아우트라인이 없어도 생기는 차이다.
- 글자 위에 상자가 겹친 자리에서 macOS의 Chrome이 글자를 한 픽셀 번지게 칠한 카드가 한 가지 있었다.
- 실기기와 하드웨어 GPU에서는 확인하지 않았다.
