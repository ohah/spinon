# 줄바꿈 요소 `br`

[계획](../../../../plan/c15-5-root-html-line-break.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#줄바꿈-요소) · [줄을 바꾸는 방법](../../0070-c15-1-inline-text-layout.md#br의-줄바꿈) · [검사 기록](checks.log)

주소를 세 줄로 쓰고, 빈 줄을 사이에 둔 글을 놓는다. 글의 끝에도 `br`이 있지만 줄은 늘지 않는다. V8 코드로 주소의 층 뒤에 `br`을 넣으면 이름이 다음 줄로 가고 아래의 상자들이 28px 내려간다.

![주소에 br을 넣기 전과 후의 Chrome, Android, iOS 화면](compare.png)

| 비교 조건 1,492개 | 구현 전 | 구현 후 |
| --- | ---: | ---: |
| 보이는 `br`이 있어 화면 전체가 오류 | 1,391 | 0 |
| 상자와 글자의 자리가 Chrome과 다름 | – | 0 |

구현 전 열은 보이는 `br`이 있는 조건의 수다. 나머지 101개는 `br`이 없거나 숨겨져 있다.

- 모바일 화면에서 상자의 위아래 끝은 1픽셀 안에서 Chrome의 좌표와 같다. 줄마다 글자가 있는지, 빈 줄에 글자가 없는지, `br` 뒤의 공백이 사라졌는지도 픽셀로 확인했다. 배율이 3인 iOS에서는 내려간 상자와 글자의 픽셀이 내려가기 전과 모두 같다.
- `br`에 `display`, 여백, 테두리, 배경, 글자 크기를 지정해도 그려지는 장면은 지정하지 않은 `br`과 같다. 블록, Flex, Grid에서 내용 7가지를 확인했다.
- 줄바꿈을 사이에 둔 밑줄 170개 조건도 [선이 덮는 픽셀](../root-html-text-decoration/README.md)이 Chrome과 같다.
- [HTML](../../../../tests/fixtures/css/c15/root-html-line-break.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c15/root-html-line-break-update.js)로 `br`을 넣는다. 변경 전과 후는 각각 설치해 실행했다. 두 상태 모두 상자 6개와 텍스트 3개를 제출했다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · Roboto와 Noto Sans KR, 배율 3 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

## 함께 고친 오류

- `pre-wrap`과 `break-spaces`에서 여백이 있는 요소로 끝나는 문단은 내용으로 정한 너비가 여백만큼 좁았다. 다른 문단처럼 가장 긴 낱말에 여백을 더한다.
- `pre-line`에서 여백이 있는 요소가 줄바꿈 문자로 시작하면 다음 줄의 너비에서도 여백을 뺐다.
- `pre-wrap`과 `break-spaces`에서 줄의 처음에 있는 공백의 밑줄이 뒤에 오는 `j`나 `g` 때문에 끊겼다.

## 비교와 재현

1. 저장소 루트에서 `node tools/css-reference/verify-root-html-line-break.mjs`를 실행하면 Chrome으로 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-line-break.json)와 [조건 1,492개](../../../../tests/fixtures/css/references/root-html-line-break-cases.json)를 다시 측정한다. 조건은 [시드가 고정된 생성기](../../../../tools/css-reference/line-break-element-samples.mjs)로 만들어 실행할 때마다 같다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::line_breaks`로 [호스트 비교](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/line_breaks.rs)를 실행한다. 상자와 글자의 자리, 줄의 기준선, 인라인 요소가 줄마다 차지하는 상자를 0.1 CSS px 이내에서 비교한다. `br`에 지정한 스타일이 장면을 바꾸지 않는지도 확인한다.
3. `node --test tools/css-reference/root-html-line-break.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-line-break.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙 스무 가지를 하나씩 틀리게 바꾸면 모두 하나 이상의 검사가 실패한다. 저장하지 않은 무작위 문단 2,000개에서도 상자와 글자의 자리가 모두 Chrome과 같았다.

`wbr`와 `clear` 속성, 오른쪽에서 왼쪽으로 쓰면서 공백을 보존하는 문단은 비교하지 않았다. 실기기와 하드웨어 GPU는 이번 범위에 포함하지 않았다.
