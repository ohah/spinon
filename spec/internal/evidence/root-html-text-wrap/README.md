# 기본 HTML의 줄바꿈

[계획](../../../../plan/c16-3-root-html-text-wrap.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#줄바꿈) · [검사 기록](checks.log)

주소의 `overflow-wrap`을 `normal`에서 `anywhere`로 바꾼다. 상자 밖으로 넘치던 주소가 상자의 너비에서 다음 줄로 넘어가고, 상자와 다른 글자는 그대로다. Chrome 화면의 검은 네모는 시험용 글꼴로 쓴 영문과 숫자다.

![주소의 줄바꿈을 바꾸기 전과 후의 Chrome, Android, iOS 화면](compare.png)

| 비교 조건 | 구현 전에 다른 조건 | 구현 후에 다른 조건 |
| --- | ---: | ---: |
| 내용·줄바꿈 속성 조합 3,240개 | 2,780 | 0 |
| 무작위 문서 600개 | 585 | 0 |
| 글자 쌍 121,200개 | 7,397 | 0 |

앞의 두 줄은 고정 글꼴을 쓰는 호스트 런타임에서 비교한 결과다. 구현 전에 다른 조건 가운데 20개는 글자의 좌표가 달랐고 나머지는 레이아웃 오류로 끝났다. 글자 쌍은 텍스트 엔진이 두 글자 사이를 나누는지만 비교한다.

- 초록색 문단은 `word-break:keep-all`이다. ‘조사와’ 뒤에 글자 하나가 들어갈 자리가 남아도 ‘어미가’를 나누지 않고 다음 줄로 보낸다.
- 셋째 줄의 첫 상자는 `keep-all`과 `overflow-wrap:anywhere`를 함께 쓴다. 띄어쓰기가 없는 낱말이 상자보다 길어서 가운데에서 나뉜다. 둘째 상자는 `break-all`이라 `words`의 앞부분이 첫 줄에 남고, 셋째 상자는 `nowrap`이라 넘친 글자가 잘린다.
- 표는 `white-space:pre-wrap`으로 소스의 공백과 줄바꿈을 그대로 보여 준다.
- `spinon-layout-wrapping-example`은 `anywhere`여도 붙임표 뒤에서 먼저 나뉜다. 플랫폼 글꼴에서는 두 줄, 더 넓은 시험용 글꼴에서는 세 줄이다.
- 모바일 화면에서는 색 경계에서 2 CSS px 넘게 떨어진 지점을 화면마다 2만 곳 넘게 Chrome과 비교했다. RGB 값의 차이는 모두 3 이하였다. 글자가 들어갈 수 있는 줄은 이 비교에서 빼고, 줄마다 글자가 있는지와 상자의 양쪽에 남은 너비를 재서 확인했다. 앱은 플랫폼 글꼴을 쓰므로 줄이 바뀌는 글자는 Chrome과 비교하지 않았다.
- [HTML](../../../../tests/fixtures/css/c16/root-html-text-wrap.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c16/root-html-text-wrap-update.js)로 주소의 스타일을 바꾼다. 변경 전과 후는 각각 설치해 실행했다. 두 상태 모두 상자 14개와 텍스트 9개를 제출했다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

## 비교와 재현

1. 저장소 루트에서 `node tools/css-reference/verify-root-html-text-wrap.mjs`를 실행하면 Chrome으로 [두 상태의 상자 11개](../../../../tests/fixtures/css/references/root-html-text-wrap.json)와 [조건 3,840개](../../../../tests/fixtures/css/references/root-html-text-wrap-cases.json)를 다시 측정한다. `node tools/css-reference/verify-line-breaks.mjs`는 [글자 쌍 121,200개](../../../../tests/fixtures/css/references/line-breaks.txt)를 다시 잰다. 무작위 문서는 [시드가 고정된 생성기](../../../../tools/css-reference/text-wrap-tree-samples.mjs)로 만들어 실행할 때마다 같다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::root_text_wrap`으로 [호스트 비교](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/root_text_wrap.rs)를, `cargo test --locked -p spinon-text-layout -- line_breaks`로 [글자 쌍 비교](../../../../crates/spinon-text-layout/src/tests/line_breaks.rs)를 실행한다. 상자와 줄의 기준선, 텍스트 노드와 낱말이 줄마다 차지하는 왼쪽 끝과 너비를 0.1 CSS px 이내에서 비교한다. 규칙 열네 가지를 하나씩 틀리게 바꾸면 모두 두 검사 가운데 하나 이상이 실패한다.
3. `node --test tools/css-reference/root-html-text-wrap.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-text-wrap.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀐 조건과 무작위 문서, 지워진 글자 쌍을 별도 사본에 주입해 검사가 실패하는지 확인했다.

저장하지 않은 무작위 문서 4,000개 가운데 3,999개가 일치했다. 나머지 하나는 여러 줄인 세로 Flex 안에 백분율 크기의 이미지가 있는 문서이고, 줄바꿈 속성을 빼도 다르다.

## 남은 차이

- `auto`가 아닌 `line-break`는 오류로 보고한다. Chrome의 결과가 글의 언어에 따라 다르다. `lang="ko"`에서는 `strict`를 지정해도 바뀌지 않고, `zh`에서는 `auto`에서도 따옴표 앞뒤를 나눈다. 기본 HTML은 아직 글의 언어를 문단에 넘기지 않으므로 `lang`이 `zh`인 글의 따옴표는 Chrome과 다른 자리에서 나뉠 수 있다.
- `word-break:break-word`는 스타일 엔진이 읽지 못한다. `overflow-wrap:anywhere`가 같은 결과를 낸다.
- `span`에 따로 지정한 줄바꿈 속성은 적용하지 않는다. 보존한 탭 문자는 오류로 보고한다.
- 공백을 보존하는 문단에 `direction:rtl`을 지정하면 공백의 자리가 Chrome과 다를 수 있다. 이 조합은 비교에서 뺐다.
- Chrome은 줄 끝에 온 `」` 같은 전각 부호의 너비를 반으로 줄이지만 Spinon은 줄이지 않는다.
- `anywhere`로 낱말을 나눈 뒤 이어지는 줄은 Chrome이 그 자리부터 다시 줄을 나누어, 부호가 이어진 글에서 다음 자리가 다를 수 있다.

실기기와 하드웨어 GPU, 모바일 화면의 실제 터치 입력은 이번 범위에 포함하지 않았다.
