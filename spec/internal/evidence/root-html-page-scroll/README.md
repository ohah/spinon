# 화면보다 긴 문서 스크롤

[계획](../../../../plan/c13-7-root-html-page-scroll.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#화면보다-긴-문서) · [검사 기록](checks.log)

소식 열 개를 담은 HTML을 손가락으로 끌고 던진다. 머리글과 오른쪽 아래의 단추는 화면에 붙어 있고 소식만 움직인다. V8 코드로 첫 소식을 접고 마지막 소식을 늘린 문서에서도 새 끝까지 움직이는지 확인한다.

![처음, 끈 뒤, 끝까지 던진 뒤의 Chrome과 Android, iOS](compare.png)

| 비교 | 조건 | 같음 |
| --- | ---: | ---: |
| [스크롤할 수 있는 범위](../../../../tests/fixtures/css/references/page-scroll-extents.json) · 넘친 글과 상자, 위치, 자르기, `html`과 `body`의 값 | 305 | 305 |
| [스크롤한 화면의 픽셀](../../../../tests/fixtures/css/references/scrolled-pages.json) · 배율 1 | 60 | 60 |
| [스크롤한 화면의 픽셀](../../../../tests/fixtures/css/references/scrolled-pages-2.625.json) · 배율 2.625 | 60 | 60 |
| 스크롤한 화면에서 입력을 받는 요소 · 점 65,120개 | 60 | 60 |
| [줄의 빈 곳에서 입력을 받는 요소](../../../../tests/fixtures/css/references/line-hits.json) · 점 25,245개 | 17 | 17 |

- Android 에뮬레이터에서 600픽셀을 끌면 579픽셀 움직인다. 끌기로 인정받을 때까지의 8dp는 움직이지 않는다. 던지면 끝에서 멈추고, 끝에서 더 끌어도 다시 그리지 않는다.
- iOS 시뮬레이터에서는 220pt를 끌면 끌기로 인정받을 때까지의 10pt를 뺀 210pt가 움직인다.
- 기기에서 손가락으로 움직인 자리와 같은 픽셀로 Chrome을 스크롤해 비교했다. 처음, 끈 뒤, 끝까지 던진 뒤를 두 상태에서 본 여섯 화면 모두 글자를 뺀 88만 픽셀 이상이 채널 차이 3 이하다. 둥근 모서리와 흐린 그림자도 같다.
- `html`과 `body`에 `overflow`를 준 여덟 가지에서, Chrome의 휠로 움직이는 축과 손가락으로 움직일 수 있는 축이 같다.
- 스크롤한 화면은 처음 화면의 같은 구간과 글자까지 픽셀이 같다.
- 스크롤한 채로 어두운 화면으로 바꾸거나 앱을 나갔다 돌아와도 자리가 그대로였다. 마우스 휠로도 움직였다. 이 세 가지는 손으로 실행해 그리기 기록에서 자리를 읽었다.
- 기준에 없는 무작위 문서도 비교했다. 범위 2,400가지는 모두 같다. 스크롤한 화면 480가지에서는 배율 2.625의 한 가지가 달랐다. 납작한 타원 테두리의 곡선에서 한 픽셀의 차이가 허용한 10보다 1 컸고, 스크롤과는 관계없다.
- [HTML](../../../../tests/fixtures/css/c13/root-html-page-scroll.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c13/root-html-page-scroll-update.js)로 두 소식의 높이를 바꾼다. 두 상태 모두 상자 37개, 텍스트 22개를 제출했다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 · iOS의 글꼴 | [처음](chrome-initial.png) · [끈 뒤](chrome-initial-dragged.png) · [끝](chrome-initial-end.png) | [처음](chrome-changed.png) · [끈 뒤](chrome-changed-dragged.png) · [끝](chrome-changed-end.png) |
| Chrome 159 · 배율 2.625 | [처음](chrome-initial-2.625.png) · [끈 뒤](chrome-initial-2.625-dragged.png) · [끝](chrome-initial-2.625-end.png) | [처음](chrome-changed-2.625.png) · [끈 뒤](chrome-changed-2.625-dragged.png) · [끝](chrome-changed-2.625-end.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [처음](initial/android.png) · [끈 뒤](initial/android-dragged.png) · [끝](initial/android-end.png) · [기록](initial/android.json) | [처음](changed/android.png) · [끈 뒤](changed/android-dragged.png) · [끝](changed/android-end.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [처음](initial/ios.png) · [끈 뒤](initial/ios-dragged.png) · [끝](initial/ios-end.png) · [기록](initial/ios.json) | [처음](changed/ios.png) · [끈 뒤](changed/ios-dragged.png) · [끝](changed/ios-end.png) · [기록](changed/ios.json) |

iOS 화면은 2026-12-26에 iPhone 17 Pro 시뮬레이터(iOS 26.2)에서 확인했다. 배율 3의 Chrome은 [앱과 같은 글꼴](../../../../tools/css-reference/shoot-ios-fonts.mjs)로 배치했고, 비교에서 뺄 글자의 자리도 그 화면에서 쟀다. 끌고 던진 자리도 Chrome에서 똑같이 맞췄다.

## 함께 고친 것

- `html`이나 `body`에 `overflow-x:hidden`만 쓰면 다른 축이 `auto`가 되어 화면 전체가 오류로 끝났다. 화면에 적용되는 값은 스크롤하는 방법만 정하도록 고쳤다.
- 내용이 없는 블록 바로 뒤에 놓인 절대 위치 상자가 그 블록의 아래 여백만큼 위에 놓였다.
- 글자가 없는 줄의 빈 곳이 상자의 둥근 모서리 밖에서도 입력을 받았다. 상자 밖으로 넘친 줄의 빈 곳은 반대로 받지 않았다. 이제 둘 다 Chrome과 같아서, 전에는 빼고 비교하던 점을 [글 사이의 상자](../root-html-inline-block/README.md)와 [세로 정렬](../root-html-vertical-align/README.md)의 기준에 넣었다.

## 비교와 재현

1. `node tools/css-reference/verify-page-scroll.mjs`는 Chrome에서 범위를, `verify-scrolled-pages.mjs`는 스크롤한 화면의 픽셀과 입력을, `verify-line-hits.mjs`는 줄의 빈 곳을 다시 읽는다. 문서는 [생성기](../../../../tools/css-reference/page-scroll-samples.mjs)로 만든다. `verify-root-html-page-scroll.mjs`는 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-page-scroll.json)를 다시 잰다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::page_scroll flex_tests::line_hits`는 [범위, 픽셀, 입력, 움직일 수 있는 축](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/page_scroll.rs)을 비교한다.
3. `cargo test --locked -p spinon-render-wgpu --lib -- scrolls_the_page`는 WGPU로 그린 픽셀을 읽어, 스크롤한 작은 화면이 큰 화면에 통째로 그린 문서의 같은 구간과 같은지 본다.
4. `cargo test --locked -p spinon-ffi --features c04-runtime-gpu-fixture-test --lib -- a_page_keeps users_cannot`는 문서가 바뀔 때의 자리와 움직일 수 없는 축을 확인한다.
5. `node --test tools/css-reference/root-html-page-scroll.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-page-scroll.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점과 스크롤한 자리의 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙을 하나씩 틀리게 바꾼 결과는 검사 기록에 있다.

## 남은 차이

- Android의 스크롤 막대, 끝에서 늘어나는 효과, 스크롤 스냅, `scroll` 이벤트와 `scrollTo()`는 아직 없다. `position:sticky`는 [C12.9](../root-html-sticky/README.md)에서 다룬다.
- 대각선에 가깝게 끌면 두 축이 함께 움직인다. 한 방향으로 뚜렷하게 끌면 그 축으로만 움직인다. [스크롤 상자](../root-html-scroll-boxes/README.md)를 넣으면서 고쳤다.
- 기기의 배율이 바뀌면 자리를 새 배율로 환산하지 않는다.
- 위치를 정한 상자가 넘친 내용을 자르면, Chrome에서는 테두리 위에서도 안쪽 요소가 입력을 받는다. 이 화면은 자르는 상자가 받는다. [C13.1](../../0060-c13-1-overflow-clip.md)에서 관찰한 동작이고 스크롤과 관계없다.
- `text-overflow`로 가린 상자 가까이의 빈 곳에서 입력을 받는 요소가 Chrome과 다른 카드가 있다. 줄임표 자리를 누르면 Chrome은 가린 상자에 입력을 주기도 한다.
- 화면 낭독기의 스크롤 동작은 연결하지 않았다.
- 실기기와 하드웨어 GPU에서는 확인하지 않았다.
