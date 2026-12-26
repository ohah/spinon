# 문서 안의 스크롤 상자

[계획](../../../../plan/c13-8-root-html-scroll-boxes.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#문서-안의-스크롤-상자) · [검사 기록](checks.log)

카페의 메뉴를 옆으로 넘기고, 가격 목록을 상자 안에서 위아래로 움직인다. V8 코드로 목록을 낮추고 마지막 메뉴를 늘린 문서에서도 새 끝까지 움직이는지 확인한다.

![처음, 메뉴를 끈 뒤, 목록을 끈 뒤, 끝까지 던진 뒤의 Chrome과 Android, iOS](compare.png)

| 비교 | 조건 | 같음 |
| --- | ---: | ---: |
| [상자를 움직일 수 있는 범위](../../../../tests/fixtures/css/references/scroll-boxes.json) · 배율 1과 2.625 | 상자 564 | 564 |
| [스크롤한 화면의 픽셀](../../../../tests/fixtures/css/references/scrolled-boxes.json) · 배율 1 | 98 | 98 |
| [스크롤한 화면의 픽셀](../../../../tests/fixtures/css/references/scrolled-boxes-2.625.json) · 배율 2.625 | 98 | 98 |
| 스크롤한 화면에서 입력을 받는 요소 · 점 110,435개 | 98 | 98 |
| 끝에 닿은 상자에서 휠을 돌렸을 때 움직이는 대상 | 24 | 24 |

- 범위는 사용자가 움직일 수 있는 축만 비교한다. 상자 564개 가운데 365개에 넘친 내용이 있고, 46개는 왼쪽이나 위로 움직인다.
- 화면 98가지에서는 상자 130개와 문서 17개를 움직였다. 입력은 점 117,600개 가운데 상하좌우 1픽셀 옆에서 대상이 달라지는 점을 빼고 비교했다.
- 기준에 없는 무작위 문서도 비교했다. 1,200가지에 놓은 상자의 범위는 모두 같다. 스크롤한 화면 360가지에서는 배율 2.625의 한 가지가 달랐다. 남은 차이에 적은, 오른쪽에서 왼쪽으로 쓰는 상자다.
- Android 에뮬레이터에서 메뉴를 옆으로 400픽셀 끌면 379픽셀 움직인다. 끌기로 인정받을 때까지의 8dp는 움직이지 않는다. 메뉴에서 위로 끌면 문서가 움직이고, 목록에서 위로 던지면 목록이 끝까지 움직인 뒤 새로 던질 때부터 문서가 움직인다.
- iOS 시뮬레이터에서는 150pt를 끌면 끌기로 인정받을 때까지의 10pt를 뺀 140pt가 움직인다. 처음 확인했을 때는 메뉴가 옆으로 끌리지 않았다. UIKit은 손가락이 닿은 순간의 내용 크기를 보고 끌 수 있는 방향을 정하는데, 그때는 아직 문서의 크기였다. 닿아 있는 동안 두 방향을 모두 열어 두게 고쳤다.
- 기기에서 손가락으로 움직인 자리와 같은 픽셀로 Chrome을 스크롤해 비교했다. 처음, 메뉴를 끈 뒤, 목록을 끈 뒤, 끝까지 던진 뒤를 두 상태에서 본 여덟 화면 모두 글자를 뺀 95만 픽셀 이상이 채널 차이 3 이하다. 둥근 모서리의 곡선 위에서 섞인 픽셀만 18까지 다르다.
- 마우스 휠로도 목록이 움직였다. 손으로 실행해 그리기 기록에서 자리를 읽었다.
- [HTML](../../../../tests/fixtures/css/c13/root-html-scroll-boxes.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c13/root-html-scroll-boxes-update.js)로 클래스를 바꾼다. Android에서 변경 전과 후를 각각 설치해 실행했다. 두 상태 모두 상자 56개를 그렸다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 · iOS의 글꼴 | [처음](chrome-initial.png) · [메뉴](chrome-initial-across.png) · [목록](chrome-initial-dragged.png) · [끝](chrome-initial-end.png) | [처음](chrome-changed.png) · [메뉴](chrome-changed-across.png) · [목록](chrome-changed-dragged.png) · [끝](chrome-changed-end.png) |
| Chrome 159 · 배율 2.625 | [처음](chrome-initial-2.625.png) · [메뉴](chrome-initial-2.625-across.png) · [목록](chrome-initial-2.625-dragged.png) · [끝](chrome-initial-2.625-end.png) | [처음](chrome-changed-2.625.png) · [메뉴](chrome-changed-2.625-across.png) · [목록](chrome-changed-2.625-dragged.png) · [끝](chrome-changed-2.625-end.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [처음](initial/android.png) · [메뉴](initial/android-across.png) · [목록](initial/android-dragged.png) · [끝](initial/android-end.png) · [기록](initial/android.json) | [처음](changed/android.png) · [메뉴](changed/android-across.png) · [목록](changed/android-dragged.png) · [끝](changed/android-end.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [처음](initial/ios.png) · [메뉴](initial/ios-across.png) · [목록](initial/ios-dragged.png) · [끝](initial/ios-end.png) · [기록](initial/ios.json) | [처음](changed/ios.png) · [메뉴](changed/ios-across.png) · [목록](changed/ios-dragged.png) · [끝](changed/ios-end.png) · [기록](changed/ios.json) |

iOS 화면은 2026-12-26에 iPhone 17 Pro 시뮬레이터(iOS 26.2)에서 확인했다. 배율 3의 Chrome은 [앱과 같은 글꼴](../../../../tools/css-reference/shoot-ios-fonts.mjs)로 배치했고, 비교에서 뺄 글자의 자리도 그 화면에서 쟀다. 끌고 던진 자리도 Chrome에서 똑같이 맞췄다.

## 함께 바꾼 것

- 한 방향으로 뚜렷하게 끌면 손을 뗄 때까지 그 축으로만 움직인다. 전에는 두 축이 함께 움직였다.
- 기본 문서만 스크롤하던 C 함수 `spinon_runtime_gpu_host_scroll_page_by`를, 대상을 찾는 `spinon_runtime_gpu_host_scroll_target_at`과 대상을 옮기는 `spinon_runtime_gpu_host_scroll_by`로 바꿨다.
- 스크롤 막대를 숨기기만 하는 `::-webkit-scrollbar` 규칙을 받는다. 전에는 화면 전체가 오류로 끝났다.

## 비교와 재현

1. `node tools/css-reference/verify-scroll-boxes.mjs`는 Chrome에서 범위를, `verify-scrolled-boxes.mjs`는 스크롤한 화면의 픽셀과 입력을 다시 읽는다. 문서는 [생성기](../../../../tools/css-reference/scroll-box-samples.mjs)로 만든다. `verify-root-html-scroll-boxes.mjs`는 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-scroll-boxes.json)를 다시 잰다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::scroll_boxes`는 [범위, 픽셀, 입력, 움직일 대상, 문서를 바꾼 뒤의 자리](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/scroll_boxes.rs)를 비교한다.
3. `cargo test --locked -p spinon-render-wgpu --lib -- scrolls_the_page`는 WGPU로 그린 픽셀을 읽어, 상자의 창에 스크롤한 만큼 옮긴 내용이 보이고 창 밖에는 아무것도 없는지 본다.
4. `cargo test --locked -p spinon-ffi --features c04-runtime-gpu-fixture-test --lib -- a_removed_scroll_box`는 문서에서 없어진 상자를 움직이려 할 때를 확인한다.
5. `node --test tools/css-reference/root-html-scroll-boxes.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-scroll-boxes.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점과 스크롤한 자리의 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙을 하나씩 틀리게 바꾼 결과는 검사 기록에 있다.

## 남은 차이

- 상자의 스크롤 막대, 끝에서 늘어나는 효과, 스크롤 스냅, `scroll` 이벤트와 `scrollTop`, `scrollTo()`는 아직 없다. `position:sticky`는 [C12.9](../root-html-sticky/README.md)에서 다룬다.
- iOS의 문서 스크롤 막대는 `scrollbar-width:none`이나 `::-webkit-scrollbar { display:none }`을 써도 보인다.
- 대상을 고를 때 끝에 닿은 상자를 누르면, 움직인 것이 없어도 한 번 다시 그린다.
- 위치나 불투명도를 정한 상자의 테두리 위에서는 Chrome이 안쪽 요소에 입력을 준다. 이 화면은 자르는 상자가 받는다. [C13.1](../../0060-c13-1-overflow-clip.md)에서 관찰한 동작이고 스크롤과 관계없다.
- 오른쪽에서 왼쪽으로 쓰는 상자의 폭이 소수 픽셀이면, 배율 2.625에서 글자나 상자의 끝이 1픽셀 다를 때가 있다.
- 화면 낭독기의 스크롤 동작은 연결하지 않았다.
- 실기기와 하드웨어 GPU에서는 확인하지 않았다.
