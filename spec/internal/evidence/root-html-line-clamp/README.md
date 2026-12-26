# 글의 줄 수 정하기

[계획](../../../../plan/c16-7-root-html-line-clamp.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#글의-줄-수-정하기) · [검사 기록](checks.log)

소식의 글을 두 줄이나 세 줄만 보이고 끝을 줄임표로 줄인다. V8 코드로 첫 소식을 펼치면 네 줄이 모두 보이고 아래의 소식이 내려간다. 아래의 안내 상자는 `flow-root`에서 보통 블록으로 바뀌면서 글의 여백을 밖으로 내보낸다. 줄임표만 다른 색으로 그려 자리를 구별했다.

![첫 소식을 펼치기 전과 뒤의 Chrome과 Android, iOS](compare.png)

| 비교 | 조건 | 같음 |
| --- | ---: | ---: |
| 줄 수를 정한 카드의 픽셀 | 417 | 417 |
| `flow-root`와 보통 블록을 겹친 카드의 픽셀 | 90 | 90 |
| 배율 2.625에서 본 픽셀 | 80 | 80 |
| 입력을 받는 요소 | 점 568,947 | 568,947 |

- 입력은 점 608,400개 가운데 상하좌우 1픽셀 옆에서 대상이 달라지는 점과, 아래의 카드 한 가지를 빼고 비교했다.
- 기준에 없는 무작위 카드 2,100가지를 마지막 코드로 비교했다. 여덟 가지가 다른데, 모두 줄 수를 정하지 않아도 생기는 차이다. `flow-root` 카드는 1,400가지가 모두 같다.
- Android 화면에서 정한 줄까지만 글이 보이고, 뒤에 글이 더 있는 소식만 줄임표로 끝나는지 색으로 확인했다. 글자를 뺀 50만 픽셀 이상은 두 상태 모두 Chrome과의 채널 차이가 3 이하다. 둥근 모서리의 곡선 위에서 섞인 픽셀만 12까지 다르다.
- [HTML](../../../../tests/fixtures/css/c16/root-html-line-clamp.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c16/root-html-line-clamp-update.js)로 두 요소의 클래스를 바꾼다. Android에서 변경 전과 후를 각각 설치해 실행했다. 두 상태 모두 상자 15개를 그렸다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 · iOS의 글꼴 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Chrome 159 · 배율 2.625 | [화면](chrome-initial-2.625.png) | [화면](chrome-changed-2.625.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

iOS 화면은 2026-12-26에 iPhone 17 Pro 시뮬레이터(iOS 26.2)에서 확인했다. 배율 3의 Chrome은 [앱과 같은 글꼴](../../../../tools/css-reference/shoot-ios-fonts.mjs)로 배치했고, 글자의 자리는 Android와 같은 기준으로 뺐다.

## 함께 고친 것

두 가지 모두 줄 수를 정하지 않은 문단에서도 생기던 오류다.

- 여백이 있는 요소가 다음 줄로 넘어가면서 여백만 앞줄에 남기고, 같은 문단에 `vertical-align`이나 글 사이의 상자가 있으면 화면이 오류로 끝났다. 여백을 남긴 요소를 여백이 없는 요소가 감싸고 있을 때 생겼다.
- 오른쪽에서 왼쪽으로 쓰는 `pre-wrap` 문단에서 줄 끝에 보존한 공백까지 배경이 이어지면, 배경이 자기 글자를 덮었다.

## 비교와 재현

1. `node tools/css-reference/verify-line-clamp.mjs`는 Chrome에서 픽셀과 입력을 다시 읽는다. 카드는 [생성기](../../../../tools/css-reference/line-clamp-samples.mjs)로 만든다. `verify-root-html-line-clamp.mjs`는 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-line-clamp.json)를 다시 잰다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::line_clamp`는 [픽셀과 입력, 두 상태, 어느 선언이 이기는지, 받지 않는 상자, 긴 문단 20개](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/line_clamp.rs)를 비교한다.
3. `cargo test --locked -p spinon-style --lib -- webkit_box prefixed_css raw_style`은 [원문의 선언을 바꾸는 규칙과 오류의 자리](../../../../crates/spinon-style/src/webkit_box_css/tests.rs)를 확인한다.
4. `node --test tools/css-reference/root-html-line-clamp.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-line-clamp.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙을 하나씩 틀리게 바꾼 결과는 검사 기록에 있다.

## 남은 차이

- 상자 안에 블록이 있으면 Chrome은 블록 안의 줄까지 이어서 센다. 이 화면은 거부한다. 버튼에 쓴 줄 수도 거부한다.
- 오른쪽이나 가운데로 정렬한 줄에서 줄임표가 상자의 밖으로 나가면, Chrome은 문서를 스크롤할 수 있는 범위에 줄임표를 넣는다. 이 화면은 넣지 않는다. `overflow:hidden`이 있으면 차이가 없다.
- 문단은 숨기고 안의 글자만 다시 보이게 하면, Chrome은 보이지 않는 줄임표에도 입력을 준다. 이 화면은 주지 않는다. 이런 카드 한 가지의 입력은 비교하지 않았다.
- 줄 수를 정하지 않아도 상자보다 넓은 이미지 바로 뒤에서 요소가 줄바꿈으로 시작하면 Chrome은 빈 줄을 하나 더 만든다.
- 실기기와 하드웨어 GPU에서는 확인하지 않았다.
