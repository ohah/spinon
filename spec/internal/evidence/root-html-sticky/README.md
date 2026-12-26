# 스크롤해도 붙어 있는 상자

[계획](../../../../plan/c12-9-root-html-sticky.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#스크롤해도-붙어-있는-상자) · [검사 기록](checks.log)

날짜별로 나눈 주문 내역이다. 머리글과 날짜는 위에, 합계는 아래에 붙고, 목록 상자 안에서는 갈래의 이름이 목록의 위쪽에 붙는다. V8 코드로 머리글을 낮추고 마지막 주문을 늘린 문서에서도 새 자리에 붙는지 확인한다.

![처음, 문서를 끈 뒤, 목록을 끈 뒤, 끝까지 던진 뒤의 Chrome과 Android, iOS](compare.png)

| 비교 | 조건 | 같음 |
| --- | ---: | ---: |
| [스크롤한 문서의 픽셀](../../../../tests/fixtures/css/references/sticky-pages.json) · 배율 1 | 193 | 193 |
| [스크롤한 문서의 픽셀](../../../../tests/fixtures/css/references/sticky-pages-2.625.json) · 배율 2.625 | 193 | 193 |
| 스크롤한 문서에서 입력을 받는 요소 · 점 220,230개 | 193 | 193 |

- 무작위로 섞은 문서가 90가지, 규칙을 하나씩 담은 문서가 103가지다. 문서 128가지와 상자 108개를 스크롤했다. 입력은 점 231,600개 가운데 상하좌우 1픽셀 옆에서 대상이 달라지는 점을 빼고 비교했다.
- 기준에 없는 무작위 문서 900가지도 배율 1의 픽셀과 입력, 배율 2.625의 픽셀이 모두 같았다.
- Android 에뮬레이터에서 문서를 700픽셀, 목록을 500픽셀 끌면 끌기로 인정받을 때까지의 8dp를 뺀 679픽셀과 479픽셀이 움직인다. 첫 날짜는 다음 구역에 밀려 소수 픽셀 자리에 놓이고, 끝까지 던지면 셋째 날짜가 머리글 아래에 붙는다.
- iOS 시뮬레이터에서는 문서를 260pt, 목록을 180pt 끌면 10pt씩 뺀 250pt와 170pt가 움직인다.
- 기기에서 손가락으로 움직인 자리와 같은 픽셀로 Chrome을 스크롤해 비교했다. 두 상태의 여덟 화면 모두 글자를 뺀 120만 픽셀 이상이 채널 차이 3 이하다. 둥근 모서리의 곡선 위에서 섞인 픽셀 70개 이하만 8까지 다르다. 합계는 화면의 높이에 따라 자리가 달라서, 표면의 아래쪽에 붙어 있는지만 따로 보았다.
- [HTML](../../../../tests/fixtures/css/c12/root-html-sticky.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c12/root-html-sticky-update.js)로 클래스를 바꾼다. Android에서 변경 전과 후를 각각 설치해 실행했다. 두 상태 모두 상자 75개를 그렸다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 · iOS의 글꼴 | [처음](chrome-initial.png) · [문서](chrome-initial-dragged.png) · [목록](chrome-initial-list.png) · [끝](chrome-initial-end.png) | [처음](chrome-changed.png) · [문서](chrome-changed-dragged.png) · [목록](chrome-changed-list.png) · [끝](chrome-changed-end.png) |
| Chrome 159 · 배율 2.625 | [처음](chrome-initial-2.625.png) · [문서](chrome-initial-2.625-dragged.png) · [목록](chrome-initial-2.625-list.png) · [끝](chrome-initial-2.625-end.png) | [처음](chrome-changed-2.625.png) · [문서](chrome-changed-2.625-dragged.png) · [목록](chrome-changed-2.625-list.png) · [끝](chrome-changed-2.625-end.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [처음](initial/android.png) · [문서](initial/android-dragged.png) · [목록](initial/android-list.png) · [끝](initial/android-end.png) · [기록](initial/android.json) | [처음](changed/android.png) · [문서](changed/android-dragged.png) · [목록](changed/android-list.png) · [끝](changed/android-end.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [처음](initial/ios.png) · [문서](initial/ios-dragged.png) · [목록](initial/ios-list.png) · [끝](initial/ios-end.png) · [기록](initial/ios.json) | [처음](changed/ios.png) · [문서](changed/ios-dragged.png) · [목록](changed/ios-list.png) · [끝](changed/ios-end.png) · [기록](changed/ios.json) |

iOS 화면은 2026-12-26에 iPhone 17 Pro 시뮬레이터(iOS 26.2)에서 확인했다. 배율 3의 Chrome은 [앱과 같은 글꼴](../../../../tools/css-reference/shoot-ios-fonts.mjs)로 배치했고, 비교에서 뺄 글자의 자리도 그 화면에서 쟀다. 끌고 던진 자리도 Chrome에서 똑같이 맞췄다.

## 함께 바꾼 것

- `overflow:hidden`에 `overscroll-behavior:contain`이나 `none`을 쓰면 그 위에서 끌어도 바깥이 움직이지 않는다. 전에는 [C13.8](../root-html-scroll-boxes/README.md)의 남은 차이였다. Chrome에서 휠로 확인했다.
- Android에서 끈 거리를 정수로 버리지 않고 반올림한다. 전에는 첫 이동의 길이에 따라 1픽셀을 덜 움직일 때가 있었다.

## 비교와 재현

1. `node tools/css-reference/verify-sticky-pages.mjs`는 Chrome에서 스크롤한 화면의 픽셀과 입력을 다시 읽는다. 문서는 [생성기](../../../../tools/css-reference/sticky-samples.mjs)로 만든다. `verify-root-html-sticky.mjs`는 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-sticky.json)를 다시 잰다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::sticky`는 [픽셀, 입력, 주문 내역에서 붙는 순서와 거부하는 요소](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/sticky.rs)를 비교한다.
3. `cargo test --locked -p spinon-render-wgpu --lib -- sticky`와 `gradients_between_glyphs`는 WGPU로 그린 붙은 상자의 픽셀을, 처음부터 그 자리에 놓은 장면과 비교한다. 소수 픽셀 자리에서도 본다.
4. `node --test tools/css-reference/root-html-sticky.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-sticky.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점과 스크롤한 자리의 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙을 하나씩 틀리게 바꾼 결과는 검사 기록에 있다.

## 남은 차이

- 인라인 요소의 `sticky`는 요소를 밝혀 거부한다. 표는 아직 배치하지 않는다.
- Chrome은 붙었다가 떨어진 상자에 전에 그린 그림을 다시 쓸 때가 있다. 그러면 상자나 그 안의 `inline-block`이 1픽셀 달라진다. 이 화면은 언제나 지금 자리에 맞춰 그리며, 새로 그린 Chrome과 비교했다.
- 붙은 상자가 여러 겹이라 놓일 수 있는 소수 자리가 열여섯 가지를 넘으면, 나머지 자리의 글은 가까운 픽셀로 옮겨 그린다. 글자의 기준선과 밑줄이 1픽셀 다를 수 있다.
- 실기기와 하드웨어 GPU에서는 확인하지 않았다.
