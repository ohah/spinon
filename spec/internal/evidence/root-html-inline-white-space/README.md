# 요소마다 다른 줄바꿈

[계획](../../../../plan/c15-10-root-html-inline-white-space.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#요소마다-다른-줄바꿈) · [검사 기록](checks.log)

주문 안내의 날짜는 `nowrap`으로 묶어 통째로 다음 줄에 놓고, 가게의 주소는 `keep-all`로 띄어쓰기에서만 나눈다. 받는 사람의 이름은 `::after`에 넣은 줄바꿈으로 다음 줄에 놓고, 쿠폰에 적은 공백 세 칸은 `pre`로 지킨다. V8 코드로 날짜를 풀면 첫 줄부터 채워지고, 상자에서 잘리던 확인 번호를 글자 사이에서 나누면 마지막 상자가 한 줄 높아진다.

![줄바꿈을 바꾸기 전과 뒤의 Chrome과 Android, iOS](compare.png)

| 비교 | 조건 | 같음 |
| --- | ---: | ---: |
| 요소마다 규칙이 다른 카드의 픽셀 | 778 | 778 |
| 배율 2.625에서 본 픽셀 | 80 | 80 |
| 입력을 받는 요소 | 점 912,292 | 912,292 |

- 입력은 점 933,600개 가운데 상하좌우 1픽셀 옆에서 대상이 달라지는 점을 빼고 비교했다. 인라인 요소를 누르면 그것을 담은 문단이 받는 것도 같은 것으로 본다. 이 화면이 전부터 쓰던 규칙이다.
- 기준에 없는 무작위 카드 1,800가지의 픽셀과 입력이 모두 같다. 배율 2.625의 무작위 카드 200가지도 픽셀이 같다.
- 요소를 세 겹까지 겹치고 음수 여백까지 쓴 무작위 카드 1,500가지에서는 17가지의 픽셀이 다르다. 종류는 아래의 남은 차이에 적었다. 이런 카드 7,500가지와 보통 카드 2,500가지를 배치만 해 보았을 때 실패한 것은 없다.
- Android 화면에서 날짜와 쿠폰의 바탕, 번호의 글자가 있는 줄과 가로 범위를 두 상태에서 확인했다. 글자가 있는 문단을 뺀 40만 픽셀 이상은 Chrome과의 채널 차이가 3 이하다. 둥근 모서리의 곡선 위에서 섞인 픽셀만 12까지 다르다.
- [HTML](../../../../tests/fixtures/css/c15/root-html-inline-white-space.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c15/root-html-inline-white-space-update.js)로 클래스를 바꾼다. Android에서 변경 전과 후를 각각 설치해 실행했다. 두 상태 모두 상자 14개를 그렸다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 · iOS의 글꼴 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Chrome 159 · 배율 2.625 | [화면](chrome-initial-2.625.png) | [화면](chrome-changed-2.625.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

iOS 화면은 2026-12-26에 iPhone 17 Pro 시뮬레이터(iOS 26.2)에서 확인했다. 배율 3의 Chrome은 [앱과 같은 글꼴](../../../../tools/css-reference/shoot-ios-fonts.mjs)로 배치했고, 글자의 자리는 Android와 같은 기준으로 뺐다.

## 함께 고친 것

- `pre-wrap`에서 줄 밖으로 넘친 끝 공백을 눌러도 문단이 입력을 받지 못했다.
- 오른쪽에서 왼쪽으로 쓰는 문단을 양쪽으로 맞추면, 한자가 있거나 공백으로 시작하는 줄에서 넓히는 곳이 달랐다.
- 오른쪽에서 왼쪽으로 쓰는 줄의 끝에 `break-spaces`의 공백이 따로 있으면 글자의 반대쪽에 놓였다.
- 글꼴이 다른 요소가 앞줄의 끝에 있는 공백에서 시작하면 앞줄의 높이가 달랐다.

## 비교와 재현

1. `node tools/css-reference/verify-inline-white-space.mjs`는 Chrome에서 픽셀과 입력을 다시 읽는다. 카드는 [생성기](../../../../tools/css-reference/inline-white-space-samples.mjs)로 만든다. `verify-root-html-inline-white-space.mjs`는 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-inline-white-space.json)를 다시 잰다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::inline_white_space`는 [픽셀과 입력, 두 상태, 받지 않는 값](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/inline_white_space.rs)을 비교한다.
3. `cargo test --locked -p spinon-text-layout --lib -- inline_white_space justify`는 [접은 글과 나눈 줄](../../../../crates/spinon-text-layout/src/tests/inline_white_space.rs)을 확인한다.
4. `node --test tools/css-reference/root-html-inline-white-space.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-inline-white-space.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙을 하나씩 틀리게 바꾼 결과는 검사 기록에 있다.

## 남은 차이

- 줄을 나누지 않는 글이 상자를 넘은 바로 뒤에 보존한 공백이나 줄바꿈이 이어지면 나누는 자리가 다를 때가 있다. 상자보다 긴 낱말의 뒤에서도 같다.
- 줄을 나누지 않는 요소의 끝 공백이 새 줄의 처음에서 사라지면, 그 요소의 오른쪽 여백은 앞줄에 남는다. Chrome은 새 줄에 놓는다.
- 보존한 공백만 있는 줄에서 요소가 시작하고 오른쪽으로 맞추면 요소의 왼쪽 여백이 보이지 않을 때가 있다.
- `auto`가 아닌 `line-break`와 요소에 쓴 `dir`, `unicode-bidi`는 거부한다.
- 실기기와 하드웨어 GPU에서는 확인하지 않았다.
