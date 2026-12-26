# 줄 안의 요소에 붙인 상자

[계획](../../../../plan/c12-11-root-html-inline-containing-block.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#줄-안의-요소에-붙인-상자) · [검사 기록](checks.log)

소식을 모아 보는 카드다. 제목 끝의 숫자와 고른 갈래의 밑줄, 이름 옆의 점, 글의 아래쪽을 칠한 형광펜, 낱말 아래의 풀이를 모두 줄 안의 요소에 맞춰 놓는다. V8 코드로 숫자를 내리고 다른 갈래를 고르고 둘째 낱말의 풀이를 열어도, 줄과 카드는 움직이지 않는다.

![처음과 변경 후의 Chrome과 Android, iOS](compare.png)

| 비교 | 조건 | 같음 |
| --- | ---: | ---: |
| [문서의 픽셀](../../../../tests/fixtures/css/references/inline-absolute-pages.json) · 배율 1 | 240 | 240 |
| [문서의 픽셀](../../../../tests/fixtures/css/references/inline-absolute-pages-2.625.json) · 배율 2.625 | 240 | 240 |
| 입력을 받는 가장 안쪽 요소 · 점 74,475개 | 240 | 240 |
| 스크롤 범위 | 240 | 240 |

- 규칙을 하나씩 담은 문서가 145가지, 무작위로 섞은 문서가 95가지다. 입력은 점 89,760개 가운데 상하좌우 1픽셀 옆에서 대상이 달라지는 점을 빼고 비교했다.
- 글자의 가장자리가 아닌 픽셀은 채널 차이가 20보다 작아야 같다고 본다. 옅은 배경이 한 픽셀 어긋난 것도 찾는다.
- 기준에 없는 무작위 문서 285가지를 마지막 코드로 두 배율에서 비교했고 모두 같았다. 만드는 동안 비교한 다른 문서에서 찾은 차이는 원인마다 가장 짧은 문서로 줄여 기준에 넣었다.
- Android 에뮬레이터의 두 화면은 글자를 뺀 68만 픽셀 가운데 둥근 모서리의 곡선 위에서 섞인 188개 이하만 채널 차이가 3보다 크다. iPhone 시뮬레이터에서는 91만 픽셀 가운데 188개다. 가장 큰 차이는 12와 10이다.
- [HTML](../../../../tests/fixtures/css/c12/root-html-inline-absolute.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c12/root-html-inline-absolute-update.js)로 자리와 클래스를 바꾼다. Android와 iOS에서 변경 전과 후를 각각 설치해 실행했다. 두 상태 모두 상자 15개를 그렸다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 · iOS의 글꼴 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Chrome 159 · 배율 2.625 | [화면](chrome-initial-2.625.png) | [화면](chrome-changed-2.625.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

## 함께 바꾼 것

- 절대 위치 상자의 거리에서 화면 픽셀의 1/64보다 작은 부분을 버린다. `right:7.3px`처럼 쓴 상자가 1픽셀 어긋날 때가 있었다.
- 위치를 정하지 않은 상자의 원래 자리를 고쳤다. 앞의 글이 줄을 넘쳤거나, 줄이 나뉘는 자리와 상자 사이에서 다른 요소가 시작하면 다음 줄에 놓는다. 글이 없는 요소의 뒤에서는 그 요소의 양쪽 여백을 모두 지나고, 줄 끝의 공백 뒤에서 끝난 요소의 여백은 한 번만 센다.
- 여백이 있는 요소가 흐름을 벗어난 상자로 끝나면, 줄에 들어가지 않은 닫는 여백만 다음 줄로 보낸다. 전에는 앞의 낱말까지 함께 넘어갔다.
- 1/16픽셀보다 넓은 상자는 아무리 가늘어도 한 픽셀을 칠한다. 배율이 1인 화면에서 `height:.2px`인 선이 사라졌다.
- 줄 안의 요소에 넣은 절대 위치 상자에도 `width:max-content` 같은 키워드를 쓸 수 있다.

## 비교와 재현

1. `node tools/css-reference/verify-inline-absolute.mjs`는 Chrome에서 문서의 픽셀과 입력, 스크롤 범위를 다시 읽는다. 문서는 [생성기](../../../../tools/css-reference/inline-absolute-samples.mjs)로 만든다. `verify-root-html-inline-absolute.mjs`는 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-inline-absolute.json)를 다시 잰다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::inline_absolute`는 [픽셀과 입력, 스크롤 범위](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/inline_absolute.rs)를 비교한다.
3. `node --test tools/css-reference/root-html-inline-absolute.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-inline-absolute.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙을 하나씩 틀리게 바꾼 결과는 검사 기록에 있다.

## 남은 차이

- 닫는 여백만 다음 줄로 가야 하는 자리 가운데 두 가지는 아직 앞의 낱말이나 상자까지 함께 넘긴다. 상자 앞에서 안쪽 요소가 먼저 끝나고 닫는 여백 뒤에 공백이 이어질 때와, 상자가 공백 뒤에 있고 닫는 여백 뒤에 글자가 바로 이어질 때다.
- 줄을 넘친 글의 뒤에 음수 바깥 여백이 있어 줄에 들어가면, 위치를 정하지 않은 상자를 Chrome은 다음 줄에 놓지만 이 화면은 같은 줄에 놓는다.
- 한 픽셀보다 가는 상자에 그러데이션이나 `box-shadow`를 쓰면 배율이 1인 화면에서 한 픽셀이 다를 수 있다.
- 인라인 요소의 `sticky`는 요소를 밝혀 거부한다.
- 실기기와 하드웨어 GPU에서는 확인하지 않았다.
