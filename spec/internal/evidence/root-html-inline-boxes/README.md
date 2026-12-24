# 인라인 요소의 배경, 테두리, 여백

[계획](../../../../plan/c15-4-root-html-inline-boxes.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#인라인-요소의-배경과-테두리) · [검사 기록](checks.log)

강조한 글의 `padding`을 `0 6px`에서 `0 24px`로 바꾼다. 첫 줄의 글자가 18px 밀려나고 줄을 나누는 자리가 앞으로 당겨진다. 여백과 왼쪽 테두리는 글의 처음과 끝에만 있다. Chrome 화면의 검은 네모는 시험용 글꼴로 쓴 영문과 숫자다.

![강조한 글의 안쪽 여백을 바꾸기 전과 후의 Chrome, Android, iOS 화면](compare.png)

| 비교 조건 2,232개 | 구현 전 | 구현 후 |
| --- | ---: | ---: |
| 글자와 상자의 자리가 Chrome과 같음 | 386 | 2,232 |
| 자리가 다름 | 154 | 0 |
| 화면 전체가 오류 | 1,692 | 0 |

고정 글꼴을 쓰는 호스트 런타임에서 비교한 결과다. 구현 전에는 요소의 상자를 계산하지 않아서 글자의 자리만 비교했다. 자리가 같은 386개도 배경은 그려지지 않았다.

- 꼬리표의 테두리는 네 변이 모두 2px이고 꼬리표 사이는 `margin-right`만큼 4px 떨어져 있다. 강조한 글의 왼쪽 테두리는 첫 줄에만 있다.
- 배경의 높이는 플랫폼 글꼴로 정해진다. Android의 Roboto에서는 약 19px, iOS의 Helvetica에서는 16px다. 한글은 대체 글꼴로 그리므로 iOS에서는 글자가 배경보다 조금 위로 나온다.
- 모바일 화면에서는 상자의 자리와 테두리의 두께, 여백의 너비를 픽셀로 쟀다. 문단 밖에서 색 경계와 2 CSS px 넘게 떨어진 지점은 화면마다 1만 5천 곳 넘게 Chrome과 비교했고 RGB 값의 차이는 모두 3 이하였다. 앱은 플랫폼 글꼴을 쓰므로 배경의 높이와 줄이 바뀌는 글자는 Chrome과 비교하지 않았다.
- [HTML](../../../../tests/fixtures/css/c15/root-html-inline-boxes.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c15/root-html-inline-boxes-update.js)로 강조한 글의 스타일을 바꾼다. 변경 전과 후는 각각 설치해 실행했다. 두 상태 모두 상자 7개와 텍스트 4개를 제출했다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

## 비교와 재현

1. 저장소 루트에서 `node tools/css-reference/verify-root-html-inline-boxes.mjs`를 실행하면 Chrome으로 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-inline-boxes.json)와 [조건 2,232개](../../../../tests/fixtures/css/references/root-html-inline-boxes-cases.json)를 다시 측정한다. 조건은 [시드가 고정된 생성기](../../../../tools/css-reference/inline-box-samples.mjs)로 만들어 실행할 때마다 같다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::inline_boxes`로 [호스트 비교](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/inline_boxes.rs)를 실행한다. 요소가 줄마다 차지하는 테두리 상자, 글자의 자리와 줄의 기준선을 0.1 CSS px 이내에서 비교한다. 배경과 테두리의 색, 그리는 순서, 문단 밖의 입력도 확인한다.
3. `cargo test --locked -p spinon-render-wgpu --lib -- readback`은 배경이 앞 글자를 덮고 뒤의 글자 밑에 놓이는지 GPU로 그린 픽셀에서 확인한다.
4. `node --test tools/css-reference/root-html-inline-boxes.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-inline-boxes.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙 열여섯 가지를 하나씩 틀리게 바꾸면 모두 하나 이상의 검사가 실패한다.

## 남은 차이

저장하지 않은 무작위 문단 4,000개 가운데 3,981개가 일치했다. 나머지 19개는 요소 사이에 공백뿐인 텍스트 노드가 있고 바로 그 자리에서 줄이 바뀐다. 다음 경우는 비교에서 뺐다.

- 넘친 줄 바로 뒤에서 음수 `margin`으로 시작하는 요소. Chrome은 앞의 낱말까지 다음 줄로 보낸다.
- `overflow-wrap:anywhere`나 `word-break:break-all`인 문단에서 공백으로 시작하는 요소의 여백이 줄 끝에 걸리는 경우
- `white-space:pre-wrap`에서 여러 요소에 걸친 공백이 줄 끝에 매달리는 경우와, 오른쪽에서 왼쪽으로 쓰면서 공백을 보존하는 문단

macOS의 Chrome은 Helvetica, Times, Courier의 ascent를 15% 키운다. Spinon은 글꼴의 값을 그대로 쓰므로 iOS에서 이 글꼴의 배경 높이와 `line-height:normal`이 다를 수 있다.

백분율 여백과 `border-radius`, `box-decoration-break`는 지원하지 않는다. 글자가 없는 요소는 [따로 비교했다](../root-html-empty-inline/README.md). 실기기와 하드웨어 GPU, 모바일 화면의 실제 터치 입력은 이번 범위에 포함하지 않았다.
