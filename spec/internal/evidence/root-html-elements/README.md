# 기본 HTML 요소의 기본 스타일

[계획](../../../../plan/c04-12-root-html-elements.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#요소의-기본-스타일) · [검사 기록](checks.log)

알림의 `hidden` 속성을 없애고 연락처에 `hidden`을 넣는다. 알림이 나타나면서 아래의 상자가 40px 내려가고, 연락처가 사라진 자리로 마지막 막대가 올라온다. Chrome 화면의 검은 네모는 시험용 글꼴로 쓴 영문과 숫자다.

![알림과 연락처의 hidden을 바꾸기 전과 후의 Chrome, Android, iOS 화면](compare.png)

| 요소의 조합 2,102개 | 구현 전 | 구현 후 |
| --- | ---: | ---: |
| Chrome과 같음 | 234 | 2,102 |
| 좌표나 크기가 다름 | 134 | 0 |
| 화면 전체가 오류 | 1,734 | 0 |

고정 글꼴을 쓰는 호스트 런타임에서 상자와 줄의 기준선, 글자의 자리, 요소마다의 글꼴 모양과 굵기, 크기를 비교한 결과다.

- 문서에는 `style`로 여백을 지정하지 않았다. 인용문과 그림의 40px 여백, 용어 설명의 들여쓰기, 제목의 크기, `cite`와 `address`의 기울임, `pre`의 고정폭 글꼴은 모두 요소의 기본값이다.
- 코드의 두 줄은 글자 수가 같아서 고정폭 글꼴이면 끝이 맞는다. 처음 찍은 Android 화면에서는 끝이 4px 어긋났고 그림 설명의 `A`도 기울지 않았다. 글꼴 라이브러리가 Android의 `monospace`를 찾지 못하고 `sans-serif`에는 Roboto Flex를 골랐기 때문이다. 시스템 설정에 적힌 Droid Sans Mono와 Roboto를 쓰도록 고쳤다. 이전 글꼴로 다시 찍으면 화면 검사가 실패한다.
- 모바일 화면에서는 색 경계에서 2 CSS px 넘게 떨어진 지점을 화면마다 6만 곳 넘게 Chrome과 비교했다. RGB 값의 차이는 모두 3 이하였다. 글자가 들어가는 자리는 이 비교에서 빼고, 줄마다 글자가 있는지와 상자의 왼쪽에 붙어 있는지를 따로 확인했다. 앱은 플랫폼 글꼴을 쓰므로 글자의 모양은 Chrome과 비교하지 않았다.
- [HTML](../../../../tests/fixtures/css/c04/root-html-elements.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c04/root-html-elements-update.js)로 두 속성을 바꾼다. 변경 전과 후는 각각 설치해 실행했다. 두 상태 모두 상자 18개와 텍스트 10개를 제출했다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

## 비교와 재현

1. 저장소 루트에서 `node tools/css-reference/verify-root-html-elements.mjs`를 실행하면 Chrome으로 [두 상태의 상자 15개](../../../../tests/fixtures/css/references/root-html-elements.json)와 [조건 2,102개](../../../../tests/fixtures/css/references/root-html-elements-cases.json)를 다시 측정한다. 조건은 [시드가 고정된 생성기](../../../../tools/css-reference/element-samples.mjs)로 만들어 실행할 때마다 같다. 10px 이하인 글자가 있는 조건 14개는 뺀다. Chrome이 브라우저의 언어에 따라 이런 글자를 키우기 때문이다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::root_elements`로 [호스트 비교](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/root_elements.rs)를, `cargo test --locked -p spinon-text-layout --lib -- styled_runs`로 [함께 조판한 글자의 구분](../../../../crates/spinon-text-layout/src/tests/styled_runs.rs)을 검사한다. 규칙 열아홉 가지를 하나씩 틀리게 바꾸면 모두 하나 이상의 검사가 실패한다.
3. `node --test tools/css-reference/root-html-elements.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-elements.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

좌표의 허용 오차는 0.1 CSS px다. 글자 크기를 유효 숫자 10비트로 줄이면 값이 달라지는 조건에서는 기준값의 0.1%를 더 허용한다. Stylo가 19.2px를 19.1875px로 바꾸기 때문이다. h4~h6는 여백의 소수 오차가 겹친 깊이만큼 쌓여서 무작위 문서에 넣지 않고 조합 표에서만 비교했다.

## 남은 차이

- `sub`, `sup`, `mark`, `u`, `s`, `a`, `br`, `hr`, 목록, 표, 폼 컨트롤의 기본 모양은 아직 없다. 인라인으로 쓰면 오류로 보고한다. `a`나 `ul`에 `display:block`을 지정하면 그려지지만 링크의 색과 밑줄, 목록의 여백과 표시는 나오지 않는다.
- `dir="auto"`, 인라인 요소의 `dir`, `hidden="until-found"`, `title`이 있는 `abbr`는 오류로 보고한다.
- `font-size:large`처럼 이름으로 정한 크기에 비율을 곱하고 안쪽에서 `monospace`로 바꾸면 Chrome은 글자를 13/16으로 줄이지만 Spinon은 줄이지 않는다.
- `padding`이 있는 인라인 요소가 줄이 바뀌는 자리에서 시작하면 Chrome은 여백을 다음 줄에 두고 Spinon은 앞줄에 남긴다.

실기기와 하드웨어 GPU, 모바일 화면의 실제 터치 입력은 이번 범위에 포함하지 않았다.
