# 초기화 CSS와 규칙 묶기

[계획](../../../../plan/c04-13-root-html-resets.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#초기화-css와-규칙-묶기) · [검사 기록](checks.log)

알림 설정 화면이다. Tailwind 4의 [`preflight.css`](../../../../tests/fixtures/css/resets/tailwind-4-preflight.css)를 `@layer base`에 그대로 넣고, 카드와 버튼은 다른 층의 중첩 규칙으로 꾸민다. V8 코드로 새 소식을 켜고 문자 메시지의 잠금을 풀어도 상자는 움직이지 않는다.

![처음과 변경 후의 Chrome과 Android, iOS](compare.png)

구현 전에는 초기화 CSS 아홉 가지 가운데 `normalize.css`와 `modern-normalize`만 화면을 그렸다. 나머지 일곱 가지는 `cursor:pointer`나 `prefers-reduced-motion`, `resize`에서 오류로 끝났다.

| 비교 | 조건 | 같음 |
| --- | ---: | ---: |
| [초기화 CSS를 넣은 문서](../../../../tests/fixtures/css/references/reset-pages.json)의 픽셀 · 배율 1 | 54 | 54 |
| [초기화 CSS를 넣은 문서](../../../../tests/fixtures/css/references/reset-pages-2.625.json)의 픽셀 · 배율 2.625 | 54 | 54 |
| [규칙을 섞은 문서](../../../../tests/fixtures/css/references/reset-rule-pages.json)의 픽셀 · 배율 1 | 120 | 120 |
| [규칙을 섞은 문서](../../../../tests/fixtures/css/references/reset-rule-pages-2.625.json)의 픽셀 · 배율 2.625 | 120 | 120 |
| 입력을 받는 가장 안쪽 요소와 그 요소의 `cursor` · 점 38,048개 | 120 | 120 |

- 초기화 CSS마다 문서가 여섯 가지다. 제목과 문단, 목록, 인용문, 그림, 버튼을 무작위로 늘어놓았다. 규칙을 섞은 문서는 직접 정한 22가지와 무작위 98가지다. `@layer`는 87가지, 중첩 규칙은 81가지, `@media`는 67가지, `@supports`는 56가지에 있다.
- 글자의 가장자리가 아닌 픽셀은 채널 차이가 20보다 작아야 같다고 본다. Bootstrap의 초기화 CSS와 `kbd`가 함께 있는 문서에서는 90보다 작아야 한다. `kbd`의 모서리가 둥근데, Chrome은 돌출된 테두리처럼 복잡한 경로가 많은 화면에서 곡선을 픽셀마다 네 점만 찍어 칠한다.
- 입력은 점 44,880개 가운데 상하좌우 1픽셀 옆에서 대상이 달라지는 점을 빼고 비교했다. 2,316개는 줄 안의 요소가 받는다.
- 기준에 없는 무작위 문서로도 비교했다. 규칙을 섞은 문서는 490가지의 픽셀이 두 배율에서 모두 같고, 그 가운데 294가지에서 점 115,832개의 입력도 같다. 초기화 CSS를 넣은 문서 270가지에서는 네 가지가 두 배율 가운데 한쪽에서 달랐다. 버튼이나 글의 배경 끝이 한 픽셀 옮겨 갔다.
- 스타일 엔진이 읽지 못하는 [속성 219가지에 선언 1,302개](../../../../tests/fixtures/css/references/unread-properties.json)를 넣어 Chrome의 화면이 달라지는지 확인했다. 화면을 바꾸는 값이 있는 이름은 받는 값을 따로 정해 두었고, 그 값들은 모두 화면이 같다.
- Android 에뮬레이터의 두 화면은 글자를 뺀 98만 픽셀 가운데 둥근 모서리의 곡선 위에서 섞인 336개 이하만 채널 차이가 3보다 크다. 가장 큰 차이는 9이다.
- [HTML](../../../../tests/fixtures/css/c04/root-html-resets.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c04/root-html-resets-update.js)로 클래스를 바꾼다. Android에서 변경 전과 후를 각각 설치해 실행했다. 두 상태 모두 상자 18개를 그렸다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 · iOS의 글꼴 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Chrome 159 · 배율 2.625 | [화면](chrome-initial-2.625.png) | [화면](chrome-changed-2.625.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |
| 움직임 줄이기를 켬 | [Android](initial/android-reduced-motion.png) · [iOS](initial/ios-reduced-motion.png) | |

iOS 화면은 2026-12-26에 iPhone 17 Pro 시뮬레이터(iOS 26.2)에서 확인했다. 배율 3의 Chrome은 [앱과 같은 글꼴](../../../../tools/css-reference/shoot-ios-fonts.mjs)로 배치했고, 글자의 자리는 Android와 같은 기준으로 뺐다.

## 마우스와 움직임 줄이기

Android 에뮬레이터에 가상 마우스를 붙여 세 곳에 올렸다. 위는 변경 전, 아래는 변경 후다.

![도움말 글자와 받기 버튼, 잠근 버튼 위의 포인터](pointers.png)

- 문단 안의 "도움말" 글자에서는 `help`, 버튼에서는 `pointer`가 보인다. 잠근 줄의 버튼은 `pointer-events:none`이라 줄에 정한 `not-allowed`가 보이고, 잠금을 풀면 `pointer`로 바뀐다.
- 앱이 떠 있을 때 Android의 "애니메이션 삭제"와 iOS의 "동작 줄이기"를 켜자 "화면 움직임" 줄만 분홍색이 됐다. 끄자 처음과 모든 픽셀이 같아졌다.

## 함께 바꾼 것

- 입력을 받는 요소를 문단까지만 찾던 것을 줄 안의 가장 안쪽 요소까지 찾는다.
- 측정에 쓰는 Chrome이 이 Mac의 어두운 화면 설정을 따라가던 것을 밝은 화면으로 고정했다.

## 비교와 재현

1. `node tools/css-reference/verify-reset-pages.mjs`와 `verify-reset-rules.mjs`는 Chrome에서 문서의 픽셀과 입력을 다시 읽는다. 문서는 [두](../../../../tools/css-reference/reset-samples.mjs) [생성기](../../../../tools/css-reference/reset-rule-samples.mjs)로 만든다. `verify-unread-properties.mjs`는 속성마다 화면이 달라지는지, `verify-root-html-resets.mjs`는 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-resets.json)를 다시 잰다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::reset`는 [초기화 CSS](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/resets.rs)와 [규칙](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/reset_rules.rs)을, `cargo test --locked -p spinon-style --lib`는 받거나 거부하는 규칙과 속성을 확인한다.
3. `node --test tools/css-reference/root-html-resets.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-resets.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙을 하나씩 틀리게 바꾼 결과는 검사 기록에 있다.

## 남은 차이

- `cursor:auto`는 글자 위에서도 화살표다. Chrome은 글을 고를 수 있는 자리에서 막대 모양을 보여 준다. 이 화면에서는 글을 고를 수 없다.
- 글꼴의 ascent나 descent가 정확히 반 픽셀이면 줄 높이가 1픽셀 다르다. 글의 너비가 1/64픽셀 다를 때 상자의 끝이 한 픽셀 옮겨 가기도 한다. 모두 시험용 글꼴 `Ahem`으로 비교하면서 찾았다.
- `text-wrap:balance`와 `pretty`, `@container`, `@font-face`는 아직 거부한다.
- 웹 앱이 화면 전체로 떠 있는지 묻는 `display-mode`에 앱에서 어떻게 답할지 정하지 않았다.
- iOS에서는 포인터의 모양이 바뀌지 않는다. 실기기와 하드웨어 GPU에서는 확인하지 않았다.
