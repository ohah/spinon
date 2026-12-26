# 방향이 섞인 글의 순서

[계획](../../../../plan/c17-1-root-html-bidi-text.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#방향이-섞인-글) · [검사 기록](checks.log)

정류장 안내판에 영문과 아랍어, 숫자를 쓴다. V8 코드로 안내판의 `dir`을 `rtl`로 바꾸면 줄 앞의 막대는 오른쪽 끝으로, 글 뒤의 점은 글의 왼쪽으로 간다. 고치기 전에는 첫 두 줄의 점과 둘째, 셋째 줄의 막대가 반대쪽에 있었다.

![방향을 바꾸기 전과 뒤의 Chrome과 Android, iOS](compare.png)

| 비교 | 조건 | 같음 | 고치기 전 |
| --- | ---: | ---: | ---: |
| 글자와 상자가 왼쪽부터 놓인 순서 | 문단 832 · 줄 1,565 | 832 | 774 |

- 영문 8자와 아랍 글자 6자, 두 가지 숫자, 문장 부호 16자, 보이지 않는 방향 문자(U+200F)를 `br`과 섞었다. 히브리 글자는 검사용 글꼴에 없어서 넣지 않았다.
- 순서만 비교하고 너비는 비교하지 않는다. 글줄의 자리와 너비는 [글 사이의 상자](../root-html-inline-block/README.md), [위아래로 옮긴 문단](../root-html-vertical-align/README.md), [글이 없는 요소](../root-html-empty-inline/README.md)에서 비교한다. 그 검사들에서 빼 두었던, 오른쪽에서 왼쪽으로 쓰면서 줄을 바꾸는 문단을 다시 넣었고 모두 Chrome과 같다.
- Android 화면에서 줄마다 막대와 글자, 점의 순서를 색으로 확인했다. 글자와 점이 있는 자리를 뺀 40만 픽셀 이상은 두 상태 모두 Chrome과의 채널 차이가 3 이하다. 둥근 모서리의 곡선 위에서 섞인 픽셀만 12까지 다르다.
- 아랍 글자는 기기의 글꼴로 그린다. 글자의 모양은 Chrome의 화면과 다르다.
- [HTML](../../../../tests/fixtures/css/c17/root-html-bidi-text.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c17/root-html-bidi-text-update.js)로 방향을 바꾼다. Android에서 변경 전과 후를 각각 설치해 실행했다. 두 상태 모두 상자 15개를 그렸다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 · iOS의 글꼴 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Chrome 159 · 배율 2.625 | [화면](chrome-initial-2.625.png) | [화면](chrome-changed-2.625.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

iOS 화면은 2026-12-26에 iPhone 17 Pro 시뮬레이터(iOS 26.2)에서 확인했다. 배율 3의 Chrome은 [앱과 같은 글꼴](../../../../tools/css-reference/shoot-ios-fonts.mjs)로 배치했고, 비교에서 뺄 글자의 자리도 그 화면에서 쟀다.

## 함께 고친 것

무작위 문단을 비교하다가 화면 전체가 오류로 끝나는 경우를 두 가지 찾았다. 방향과 관계없이 생긴다.

- 앞줄의 끝에서 시작할 수 있는 요소에 끝나는 쪽의 여백만 있고 안쪽에 다른 요소가 있으면 배치가 비정상 종료했다. [글 사이의 상자](../root-html-inline-block/README.md)를 넣은 때부터 있던 오류다.
- 줄보다 넓은 상자 뒤에서 글이 없는 요소와 공백으로 시작하는 요소가 다음 줄로 넘어가면 배치가 비정상 종료했다.

## 요소의 방향과 여백

인라인 요소에 문단과 다른 `direction`을 쓰면 Chrome은 글자의 차례를 바꾸지 않고, 여러 줄에 걸친 요소의 시작과 끝을 요소의 방향으로 정한다. 전에는 문단의 방향으로 놓으면서 알리지 않았다. 기준 커밋은 `87d1d4933`이다.

| 비교 | 조건 | 같음 |
| --- | ---: | ---: |
| 요소의 방향이 다른 카드의 픽셀 | 499 | 499 |
| 배율 2.625에서 본 픽셀 | 82 | 82 |
| 입력을 받는 요소 | 점 583,026 | 583,026 |

- 기준에 없는 무작위 카드 800가지의 픽셀이 모두 같고, 요소를 세 겹까지 겹친 800가지에서는 하나가 다르다. 고치기 전에는 앞의 카드 400가지 가운데 108가지가 달랐다.
- 규칙을 하나씩 틀리게 바꾸면 달라지는 카드는 다음과 같다. 줄을 나눌 때의 너비 39, 여백을 놓는 쪽 166, 줄바꿈 뒤의 빈 줄을 남길지 8, 앞줄에 남은 여백의 너비 20, 그 여백의 쪽 7, 그 바깥 여백 4가지다.
- `node tools/css-reference/verify-inline-direction.mjs`로 Chrome에서 다시 읽고, `cargo test --locked -p spinon-runtime --lib -- flex_tests::inline_direction`으로 비교한다. 카드는 [생성기](../../../../tools/css-reference/inline-direction-samples.mjs)로 만든다.
- 모바일 화면은 따로 찍지 않았다. 배치한 자리만 바뀌고 그리는 방법은 그대로다.

## 비교와 재현

1. `node tools/css-reference/verify-bidi-text.mjs`는 Chrome에서 글자의 순서를 다시 읽는다. 문서는 [생성기](../../../../tools/css-reference/bidi-text-samples.mjs)로 만든다. `verify-root-html-bidi-text.mjs`는 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-bidi-text.json)를 다시 잰다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::bidi_text`는 [글자의 순서와 두 상태](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/bidi_text.rs)를 비교한다.
3. `node --test tools/css-reference/root-html-bidi-text.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-bidi-text.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

방향을 계산하는 코드는 [Parley Engine의 사본](../../../../vendor/parley_engine/PATCHES.md)에 있다. 규칙을 하나씩 틀리게 바꾼 결과는 검사 기록에 있다.

## 남은 차이

- 인라인 요소의 `dir`과 `bdi`, `bdo`, `unicode-bidi`, `dir="auto"`는 지원하지 않는다. 쓰면 오류로 보고한다.
- 오른쪽에서 왼쪽으로 쓰는 줄의 끝에 `pre-wrap`의 공백이 남아 둥근 인라인 요소가 한 줄에서 둘로 나뉘면, Chrome은 배경의 모서리를 둥글리지 않는다. 스피논은 둥글린다.
- 실기기와 하드웨어 GPU에서는 확인하지 않았다.
