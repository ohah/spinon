# 버튼의 기본 모양

[계획](../../../../plan/c28-1-root-html-buttons.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#버튼의-기본-모양) · [검사 기록](checks.log)

주문을 바꾸는 화면이다. 크기만 정한 버튼과 배경이나 테두리를 정한 버튼, 못 쓰는 버튼, 어두운 카드 안의 버튼을 놓는다. V8 코드로 두 버튼을 잠그고 결제 버튼을 꾸며도 상자는 움직이지 않는다.

![처음과 변경 후의 Chrome과 Android, iOS](compare.png)

구현 전에는 꾸미지 않은 버튼이 배경과 테두리, 안쪽 여백 없이 글자만 보였다.

| 비교 | 조건 | 같음 |
| --- | ---: | ---: |
| [문서의 픽셀](../../../../tests/fixtures/css/references/button-pages.json) · 배율 1 | 150 | 150 |
| [문서의 픽셀](../../../../tests/fixtures/css/references/button-pages-2.625.json) · 배율 2.625 | 150 | 150 |
| 입력을 받는 요소 · 점 47,284개 | 150 | 150 |
| 스크롤 범위 | 150 | 150 |
| `:disabled`와 `:enabled`에 맞는 요소 | 46 | 46 |

- 속성을 하나씩 정한 문서가 61가지, 무작위로 섞은 문서가 89가지다. 입력은 점 56,100개 가운데 상하좌우 1픽셀 옆에서 대상이 달라지는 점을 빼고 비교했다.
- 글자의 가장자리가 아닌 픽셀은 채널 차이가 20보다 작아야 같다고 본다. `border-radius`를 쓴 문서 50가지에서는 60보다 작아야 한다. Chrome은 돌출된 테두리처럼 복잡한 경로가 많은 화면에서 곡선을 픽셀마다 네 점만 찍어 칠한다. 같은 상자도 문서에 따라 가장자리가 다르다.
- 기준에 없는 무작위 문서 356가지를 두 배율에서 비교했다. 배율 1에서는 모두 같았고, 2.625에서는 일곱 가지가 달랐다. 여섯 가지는 Chrome이 단추의 모서리를 네 점으로 칠한 문서로 모서리의 픽셀만 다르다. 단추만 놓으면 같다. 한 가지는 밑줄이 글자를 피해 끊기는 자리가 한 픽셀 다르다.
- Android 에뮬레이터의 두 화면은 글자를 뺀 92만 픽셀 가운데 둥근 모서리의 곡선 위에서 섞인 350개 이하만 채널 차이가 3보다 크다. 어두운 카드의 왼쪽 위 곡선에서 가장 큰 차이는 78이고 다른 곳에서는 26이다. 이 카드의 위쪽 두 곡선은 Chrome에서 서로 다르고 Android에서는 같다.
- [HTML](../../../../tests/fixtures/css/c28/root-html-buttons.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c28/root-html-buttons-update.js)로 버튼을 잠그고 꾸민다. Android에서 변경 전과 후를 각각 설치해 실행했다. 두 상태 모두 상자 26개를 그렸다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 · iOS의 글꼴 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Chrome 159 · 배율 2.625 | [화면](chrome-initial-2.625.png) | [화면](chrome-changed-2.625.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

iOS 화면은 2026-12-26에 iPhone 17 Pro 시뮬레이터(iOS 26.2)에서 확인했다. 배율 3의 Chrome은 [앱과 같은 글꼴](../../../../tools/css-reference/shoot-ios-fonts.mjs)로 배치했고, 비교에서 뺄 글자의 자리도 그 화면에서 쟀다.

## 함께 바꾼 것

- 글자 크기를 적힌 그대로 쓴다. Stylo는 `13.3333px`를 `13.328125px`로, `40.3px`를 `40.3125px`로 줄인다. 배율이 2.625이면 버튼이 1픽셀 좁아질 때가 있었다. `em`으로 적은 길이와 `var()`로 정한 크기도 적힌 크기를 따른다. [요소의 조합 2,102개](../root-html-elements/README.md) 가운데 652개에 걸어 둔 허용 오차를 없앴다.
- 배율을 곱한 글자 크기를 Chrome처럼 1/64픽셀로 반올림해 글자와 줄 높이에 쓴다. 글에 맞춘 상자의 너비는 이 단위로 올린다.
- 색이 다른 두 테두리가 만나는 픽셀을 Chrome처럼 네 점을 찍어 섞는다. [실선만 있는 상자 557개](../root-html-border-shapes/README.md)에서는 대각선까지 같아졌다. 둥근 상자 640가지에서 채널 차이가 40보다 큰 픽셀은 972개에서 882개로 줄었다.
- `border-width:revert`처럼 테두리 너비를 기본값으로 되돌리면 배율이 2.625일 때 한 픽셀 좁아지던 것을 고쳤다.
- `:disabled`가 `disabled` 속성을 보지 않아 언제나 맞지 않던 것을 고쳤다. `:enabled`도 받는다.

## 비교와 재현

1. `node tools/css-reference/verify-buttons.mjs`는 Chrome에서 문서의 픽셀과 입력, 스크롤 범위를 다시 읽는다. 문서는 [생성기](../../../../tools/css-reference/button-samples.mjs)로 만들고, 문서마다 층을 따로 둔다. `verify-root-html-buttons.mjs`는 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-buttons.json)를 다시 잰다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::buttons`는 [픽셀과 입력, 기본 모양을 없애는 속성, 못 쓰는 요소, 글자 크기](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/buttons.rs)를, `cargo test --locked -p spinon-render-wgpu --lib -- native_buttons`는 GPU로 그린 모서리의 픽셀을 비교한다.
3. `node --test tools/css-reference/root-html-buttons.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-buttons.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙을 하나씩 틀리게 바꾼 결과는 검사 기록에 있다.

## 남은 차이

- 누르고 있거나 포커스가 있을 때의 모양은 그리지 않는다. `:active`와 `:focus`가 앱의 입력을 아직 따르지 않는다.
- `background-color:var(--none, revert)`처럼 변수의 대체값으로 되돌리면 Chrome은 기본 모양을 그리지만 이 화면은 꾸민 버튼으로 본다.
- 글꼴의 ascent나 descent가 정확히 반 픽셀이면 Chrome은 버리고 이 화면은 올려서 줄 높이가 1픽셀 다르다. 시험용 글꼴 `Ahem`의 20px 글자를 배율 2.625로 그릴 때 생긴다.
- `disabled` 속성을 지우는 `removeAttribute()`는 DOM에 아직 없다.
- 실기기와 하드웨어 GPU에서는 확인하지 않았다.
