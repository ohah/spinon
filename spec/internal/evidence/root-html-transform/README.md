# 옮기고 키운 상자

[계획](../../../../plan/c23-1-root-html-transform.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#옮기고-키운-상자) · [검사 기록](checks.log)

장바구니 화면이다. 제목 옆의 숫자와 스위치의 손잡이, 진행 막대는 옮기고, 액자 안의 그림은 키우고, 누른 항목은 줄인다. 창은 틀의 한가운데에 놓고 받는 곳을 고르는 판은 틀 아래에 숨긴다. V8 코드로 다른 항목을 누르고 스위치를 끄고 창을 뒤로 물리고 판을 열어도, 앞뒤의 상자는 움직이지 않는다.

![처음과 변경 후의 Chrome과 Android, iOS](compare.png)

| 비교 | 조건 | 같음 |
| --- | ---: | ---: |
| [문서의 픽셀](../../../../tests/fixtures/css/references/transform-pages.json) · 배율 1 | 299 | 299 |
| [문서의 픽셀](../../../../tests/fixtures/css/references/transform-pages-2.625.json) · 배율 2.625 | 299 | 299 |
| 입력을 받는 가장 안쪽 요소 · 점 102,463개 | 299 | 299 |
| 스크롤 범위 | 299 | 299 |
| [스크롤한 문서의 픽셀](../../../../tests/fixtures/css/references/transform-scrolled.json) · 배율 1 | 79 | 79 |
| [스크롤한 문서의 픽셀](../../../../tests/fixtures/css/references/transform-scrolled-2.625.json) · 배율 2.625 | 79 | 79 |
| 스크롤한 문서에서 입력을 받는 요소 · 점 28,309개 | 79 | 79 |

- 규칙을 하나씩 담은 문서가 164가지, 무작위로 섞은 문서가 135가지다. 스크롤한 문서에는 스크롤 상자와 `sticky`, 화면에 고정한 상자를 섞었다. 입력은 상하좌우 1픽셀 옆에서 대상이 달라지는 점을 빼고 비교했다.
- 글자와 곡선, 색이 다른 테두리의 가장자리가 아닌 픽셀은 채널 차이가 20보다 작아야 같다고 본다. 스크롤한 문서에서는 섞인 픽셀에 130까지 허용한다.
- 기준에 없는 무작위 문서 405가지를 마지막 코드로 두 배율에서 비교했고 399가지가 같았다. 다른 여섯은 아래의 남은 차이다. 넷은 가려진 부모의 배경과 기준선, 하나는 자르는 가장자리의 글이고, 하나는 한쪽 변에만 테두리를 두른 낮은 상자의 둥근 귀퉁이로 변환과 관계없다.
- Android 에뮬레이터의 두 화면은 글자를 뺀 114만 픽셀 이상에서 둥근 모서리의 곡선 위에서 섞인 905개 이하만 채널 차이가 3보다 크다. iPhone 시뮬레이터에서는 168만 픽셀 이상 가운데 737개 이하다. 가장 큰 차이는 18과 16이다.
- [HTML](../../../../tests/fixtures/css/c23/root-html-transform.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c23/root-html-transform-update.js)로 클래스와 `transform`을 바꾼다. Android와 iOS에서 변경 전과 후를 각각 설치해 실행했다. 두 상태 모두 상자 24개를 그렸다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 · iOS의 글꼴 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Chrome 159 · 배율 2.625 | [화면](chrome-initial-2.625.png) | [화면](chrome-changed-2.625.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

## 함께 바꾼 것

- 크기와 여백, 위치에 쓴 px 길이에서 화면 픽셀의 1/64보다 작은 부분을 버린다. 배율이 2.625인 화면에서 `left:3.3px`인 상자가 1픽셀 어긋날 때가 있었다.
- 스크롤 상자를 정수 픽셀이 아닌 자리로 옮기면 그 안의 내용을 가장 가까운 픽셀에 맞춘다. 글이 흐려지지 않는다.
- 화면에 고정한 상자를 변환한 조상 안에 놓으면 그 조상에 붙인다. 스크롤하면 함께 움직인다.
- 상자의 자리를 재는 [검사 도구](../../../../tools/css-reference/box-baseline-browser.mjs)는 키운 상자 안의 기준선을 원래 크기에서 반올림한 다음 키운다.

## 비교와 재현

1. `node tools/css-reference/verify-transforms.mjs`는 Chrome에서 문서의 픽셀과 입력, 스크롤 범위를 다시 읽는다. 문서는 [생성기](../../../../tools/css-reference/transform-samples.mjs)로 만든다. `verify-root-html-transform.mjs`는 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-transform.json)를 다시 잰다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::transforms`는 [픽셀과 입력, 스크롤 범위](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/transforms.rs)와 거부하는 값을 비교한다. `cargo test --locked -p spinon-render-wgpu --lib -- wgpu_readback`은 [GPU로 그린 결과](../../../../crates/spinon-render-wgpu/src/readback_tests.rs)를 읽는다.
3. `node --test tools/css-reference/root-html-transform.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-transform.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙을 하나씩 틀리게 바꾼 결과는 검사 기록에 있다.

## 남은 차이

- 자식이 부모의 배경을 빈틈없이 덮으면 Chrome은 부모의 배경을 칠하지 않는다. 이 화면은 칠하므로, 정수 픽셀이 아닌 자리로 옮긴 상자의 가장자리 한 줄에 부모의 색이 옅게 비친다.
- 정수 픽셀이 아닌 자리에서 글을 자르면, 잘리는 가장자리 한 픽셀에서 글 밑의 배경이 Chrome보다 조금 더 비친다.
- 글의 기준선이 정확히 반 픽셀에 놓이면 Chrome은 화면의 자리에 따라 올리거나 내린다. 이 화면은 언제나 올린다.
- 키운 점선 테두리의 조각은 양 끝의 옅은 픽셀이 조금 다르다. 색이 다른 테두리가 만나는 귀퉁이도 한두 픽셀이 다르다.
- 스크롤 상자나 `sticky` 상자를 정수가 아닌 크기로 키우면 Chrome은 층의 크기를 올려서 오른쪽과 아래 끝을 한 픽셀 더 칠한다. 이 화면은 정확한 크기로 칠한다.
- 배율이 정수가 아닌 화면에서 밑줄을 소수 픽셀만큼 아래로 옮기면, 획을 피한 자리의 맨 아랫줄에 Chrome은 밑줄을 옅게 남기고 이 화면은 비운다.
- 실행 중에 배율을 바꾸면 Chrome은 전에 계산한 소수 자리를 남겨 1픽셀 좁거나 넓게 그릴 때가 있다. 이 화면은 문서를 처음부터 연 결과와 같다.
- 이 검사 당시 거부했던 돌리기와 기울이기, 뒤집기, 가로와 세로를 다르게 키우기는 [C23.2](../root-html-turned/README.md)에서 추가했다. 원근은 여전히 거부한다.
- 실기기와 하드웨어 GPU에서는 확인하지 않았다.
