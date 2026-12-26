# 그러데이션 배경

[계획](../../../../plan/c22-7-root-html-gradients.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#그러데이션-배경) · [검사 기록](checks.log)

데이터 사용량을 보여 주는 화면이다. 페이지와 카드, 막대, 원 그래프, 두 줄에 걸친 글의 배경에 그러데이션을 쓴다. V8 코드로 저녁의 색과 늘어난 사용량으로 바꾸면 색만 바뀌고 상자와 글은 움직이지 않는다.

![사용량을 바꾸기 전과 뒤의 Chrome과 Android, iOS](compare.png)

| 비교 | 조건 | 배율 2.625 |
| --- | ---: | ---: |
| [모양](../../../../tests/fixtures/css/references/gradient-shapes.json) · 방향, 원의 크기와 중심, 색의 자리 | 240 | 60 |
| [자리](../../../../tests/fixtures/css/references/gradient-places.json) · 크기와 되풀이, 겹친 층, 테두리와 모서리 | 240 | 60 |
| [줄 안의 요소](../../../../tests/fixtures/css/references/gradient-inlines.json) · 여러 줄, 겹친 요소, 오른쪽에서 쓰는 글 | 120 | 60 |
| [쓰는 방법](../../../../tests/fixtures/css/references/gradient-uses.json) · 점무늬, 격자, 테두리, 색 공간, 드문 크기 | 65 | 65 |
| [페이지](../../../../tests/fixtures/css/references/gradient-pages.json) · `html`과 `body`의 배경, 스크롤 | 85 | 40 |

- 모두 Chrome과 같다. 색의 차이는 2.1 이하다. Chrome은 그러데이션에 한 단계의 점묘를 섞는다. 색이 갑자기 바뀌는 곳에서는 이웃한 픽셀의 색 사이에 있으면 같다고 본다. 둥근 곡선이나 소수 크기로 되풀이하는 그림에서는 카드마다 픽셀의 0.13퍼센트까지 조금 더 다를 수 있다.
- 저장한 기준은 몇 행과 몇 열마다 한 픽셀만 담는다. 기준에 없는 무작위 카드와 문서는 895가지씩 일곱 묶음, 모두 6,265가지의 모든 픽셀을 비교했다. 29가지가 허용한 범위를 벗어났다. 하나는 높이가 없는 상자에서 `round`로 되풀이하는 규칙이 틀린 것이어서 고쳤다. 나머지 28가지는 곡선과 글자의 가장자리, 소수 크기 그림의 경계에 있는 픽셀이고 화면의 0.7퍼센트보다 적다.
- 셰이더로 칠한 픽셀은 검사용 식과 비교했다. 스크롤, 화면에 고정한 상자, 글자 사이에 놓은 그림, 선형으로 바꾼 색을 받는 표면도 확인했다.
- Android 화면은 글자를 뺀 703,752픽셀을 Chrome과 비교했다. 둥근 상자와 원의 곡선을 뺀 모든 픽셀이 채널 차이 2 이하다.
- [HTML](../../../../tests/fixtures/css/c22/root-html-gradients.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c22/root-html-gradients-update.js)로 세 요소의 배경을 바꾼다. Android에서 변경 전과 후를 각각 설치해 실행했다. 두 상태 모두 상자 12개, 텍스트 5개를 제출했다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 · iOS의 글꼴 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Chrome 159 · 배율 2.625 | [화면](chrome-initial-2.625.png) | [화면](chrome-changed-2.625.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

iOS 화면은 2026-12-26에 iPhone 17 Pro 시뮬레이터(iOS 26.2)에서 확인했다. 배율 3의 Chrome은 [앱과 같은 글꼴](../../../../tools/css-reference/shoot-ios-fonts.mjs)로 배치했고, 글자의 자리는 Android와 같은 기준으로 뺐다.

## 비교와 재현

1. `node tools/css-reference/verify-gradients.mjs`는 Chrome에서 카드와 문서의 픽셀을 다시 읽는다. 카드는 [생성기](../../../../tools/css-reference/gradient-samples.mjs)로 만들고, 저장할 폴더와 씨앗을 주면 다른 카드의 모든 픽셀을 읽는다. `verify-root-html-gradients.mjs`는 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-gradients.json)를 다시 잰다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::gradients`는 [픽셀과 두 상태, 받지 않는 값, 요소 4,000개에 그러데이션을 놓은 문서](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/gradients.rs)를 비교한다.
3. `cargo test --locked -p spinon-render-wgpu --lib -- background`는 WGPU로 그린 픽셀을 읽어 [같은 식의 결과](../../../../crates/spinon-render-wgpu/src/background_readback_tests.rs)와 비교한다.
4. `node --test tools/css-reference/root-html-gradients.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-gradients.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건과 픽셀을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙을 하나씩 틀리게 바꾼 결과는 검사 기록에 있다.

## 남은 차이

- 배경 그림(`url()`)과 `background-attachment:fixed`, `background-clip:border-area`, `background-blend-mode`, `box-decoration-break:clone`은 받지 않는다. 이유를 알리며 거부한다.
- 옛 문법 `-webkit-gradient()`에 좌표를 쓰면 스타일 엔진이 방향만 남긴다. 좌표 사이가 아니라 상자 전체에 걸쳐 그려진다.
- `longer hue`로 섞으면서 가운데 색의 자리를 정하면, Chrome은 나눈 구간마다 먼 길로 돌아 색상환을 여러 번 지난다. 이 화면은 한 번만 돈다.
- 왼쪽에만 테두리가 있는 타원 모양의 상자와 둥근 점선 테두리는 곡선의 가장자리에서 섞인 픽셀이 다르다. 그러데이션이 없어도 생기는 차이다.
- 실기기와 하드웨어 GPU에서는 확인하지 않았다.
