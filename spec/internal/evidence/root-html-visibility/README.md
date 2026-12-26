# 숨긴 글과 상자

[계획](../../../../plan/c08-2-root-html-visibility.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#숨긴-요소) · [검사 기록](checks.log)

`visibility:hidden`을 쓴 요소는 자리만 차지한다. 안에서 `visible`로 되돌린 자손은 보인다. V8 코드로 상자를 보이게 해도 아무것도 움직이지 않는다.

![숨긴 상자를 보이게 하기 전과 후의 Chrome과 Android, iOS 화면](compare.png)

고치기 전에는 글이 있는 블록을 숨기면 화면 전체가 `root_html_paint_failed`로 끝났고, 숨긴 `span`의 글자는 그대로 보였다.

| 비교 | 조건 | 같음 |
| --- | ---: | ---: |
| 숨김과 보임을 겹친 문서의 픽셀 | 26 | 26 |
| 같은 문서에서 입력을 받는 요소 | 19,656 | 19,656 |

- Android 화면에서 글자와 곡선을 뺀 모든 픽셀이 같은 배율로 띄운 Chrome과 채널 차이 3 이하다. 화면마다 36만 픽셀이 넘는다. 숨긴 상자의 테두리와 배경, 첫 줄, 빈칸에 숨긴 낱말의 자리는 바탕색이다.
- [HTML](../../../../tests/fixtures/css/c08/root-html-visibility.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c08/root-html-visibility-update.js)로 상자를 보이게 한다. Android에서 변경 전과 후를 각각 설치해 실행했다. 상자는 두 상태 모두 11개이고, 텍스트는 5개에서 6개로 늘었다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 · iOS의 글꼴 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Chrome 159 · 배율 2.625 | [화면](chrome-initial-2.625.png) | [화면](chrome-changed-2.625.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

iOS 화면은 2026-12-26에 iPhone 17 Pro 시뮬레이터(iOS 26.2)에서 확인했다. 배율 3의 Chrome은 [앱과 같은 글꼴](../../../../tools/css-reference/shoot-ios-fonts.mjs)로 배치했고, 글자의 자리는 Android와 같은 기준으로 뺐다.

## 비교와 재현

1. `node tools/css-reference/verify-visibility.mjs`는 Chrome에서 픽셀과 입력을 받는 요소를 다시 읽는다. 조건은 [생성기](../../../../tools/css-reference/visibility-samples.mjs)로 만든다. `node tools/css-reference/verify-root-html-visibility.mjs`는 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-visibility.json)를 다시 잰다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::visibility`는 [장면의 픽셀과 입력](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/visibility.rs), 두 상태의 상자를 비교한다.
3. `node --test tools/css-reference/root-html-visibility.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-visibility.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙 아홉 가지를 하나씩 틀리게 바꾸면 모두 하나 이상의 검사가 실패한다.

## 남은 차이

- 장면은 `mark` 같은 인라인 요소가 받은 입력을 문단에 전달한다. 숨기지 않은 인라인 요소도 같다.
- 표의 행과 열을 없애는 `collapse`는 표를 지원하지 않아 확인하지 않았다. 실기기와 하드웨어 GPU에서는 확인하지 않았다.
