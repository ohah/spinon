# 줄임 속성과 대소문자

[계획](../../../../plan/c16-5-root-html-font-shorthand.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#줄임-속성과-초기값) · [검사 기록](checks.log)

`font` 하나로 글꼴과 크기, 줄 높이를 정하고 `background` 하나로 배경을 정한다. `text-transform`은 화면의 글자만 대문자나 소문자로 바꾸고 문서의 글은 그대로 둔다. V8 코드로 안내문의 글꼴과 배경, 대소문자를 한꺼번에 바꾸면 버튼이 새 높이만큼 내려간다.

![안내문의 모양을 바꾸기 전과 후의 Chrome과 Android, iOS 화면](compare.png)

| 비교 | 조건 | 같음 |
| --- | ---: | ---: |
| 대소문자를 바꾼 문단의 글 | 834 | 834 |
| 초기값이라 받아야 하는 선언 묶음 · 스타일시트와 `style` 속성 | 36 | 36 |
| 결과를 바꾸므로 거부해야 하는 선언 · 같은 두 자리 | 24 | 24 |

- 문단에는 여러 언어의 낱말과 부호, 숫자가 있고 요소가 낱말의 가운데를 나눈다. 검사용 글꼴에 있는 글자로 된 문단은 스타일 계산부터 배치까지 이어서 비교했다. 나머지는 글꼴이 필요 없는 엔진의 단계에서 비교했다.
- Android 화면에서 글자와 곡선을 뺀 모든 픽셀이 같은 배율로 띄운 Chrome과 채널 차이 3 이하다. 줄마다 글이 시작하고 끝나는 자리도 1픽셀 안에서 같다. 기울인 줄은 Android의 기울임 글꼴과 비교용 글꼴의 너비가 달라 가로 비교에서 뺐다.
- [HTML](../../../../tests/fixtures/css/c16/root-html-font-shorthand.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c16/root-html-font-shorthand-update.js)를 실행한다. Android에서 변경 전과 후를 각각 설치해 실행했다. 두 상태 모두 상자 10개와 텍스트 7개를 그렸다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 · iOS의 글꼴 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Chrome 159 · 배율 2.625 | [화면](chrome-initial-2.625.png) | [화면](chrome-changed-2.625.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

iOS 화면은 2026-12-26에 iPhone 17 Pro 시뮬레이터(iOS 26.2)에서 확인했다. 배율 3의 Chrome은 [앱과 같은 글꼴](../../../../tools/css-reference/shoot-ios-fonts.mjs)로 배치했고, 글자의 자리는 Android와 같은 기준으로 뺐다.

## 비교와 재현

1. `node tools/css-reference/verify-text-transform.mjs`는 Chrome에서 바뀐 글을 다시 읽는다. 문단은 [생성기](../../../../tools/css-reference/text-transform-samples.mjs)로 만든다. `node tools/css-reference/verify-root-html-font-shorthand.mjs`는 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-font-shorthand.json)를 다시 잰다.
2. `cargo test --locked -p spinon-text-layout --lib -- text_transform`은 [바뀐 글과 원래 글자의 자리](../../../../crates/spinon-text-layout/src/tests/text_transform.rs)를 비교한다.
3. `cargo test --locked -p spinon-style --lib -- root_html_initial_only`는 [받는 선언과 거부하는 선언](../../../../crates/spinon-style/src/stylo_dom/cascade/runtime_layout_tests/root_html_initial_only.rs)을 확인한다.
4. `cargo test --locked -p spinon-runtime --lib -- flex_tests::text_transforms`는 [두 상태의 상자와 배경, 목록과 버튼의 글자](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/text_transforms.rs)를 비교한다.
5. `node --test tools/css-reference/root-html-font-shorthand.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-font-shorthand.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙 열여섯 가지를 하나씩 틀리게 바꾸면 모두 하나 이상의 검사가 실패한다.

## 남은 차이

- 문서의 언어(`lang`)를 쓰지 않는다. 터키어의 `i`와 `İ`, 그리스어의 강세, 네덜란드어의 `IJ`처럼 언어마다 다른 규칙은 적용하지 않는다.
- `text-transform: full-width`와 `full-size-kana`는 거부한다.
- `::before`의 `content`와 `cursor`처럼 초기값이 아닌 값은 계속 거부한다. 논리 속성은 [따로 구현했다](../root-html-logical-properties/README.md). 실기기와 하드웨어 GPU에서는 확인하지 않았다.
