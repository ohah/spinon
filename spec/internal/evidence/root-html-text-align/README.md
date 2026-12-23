# 기본 HTML의 글자 정렬

[계획](../../../../plan/c16-1-root-html-text-align.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#글자-정렬) · [검사 기록](checks.log)

제목의 `text-align`을 `start`에서 `center`로 바꾼다. 글자만 가운데로 옮겨지고 상자와 다른 글자는 그대로다. Chrome 화면의 검은 네모는 시험용 글꼴로 쓴 숫자와 문장 부호다.

![제목의 정렬을 바꾸기 전과 후의 Chrome, Android, iOS 화면](compare.png)

| 비교 조건 | 구현 전에 다른 조건 | 구현 후에 다른 조건 |
| --- | ---: | ---: |
| 내용·정렬·공백·방향 조합 2,304개 | 2,068 | 0 |
| 무작위 문서 600개 | 599 | 0 |

위 값은 고정 글꼴을 쓰는 호스트 런타임에서 비교한 결과다. 구현 전에 다른 조건 가운데 100개는 글자의 좌표가 달랐고 나머지는 레이아웃 오류로 끝났다.

- 첫 행은 버튼 세 개다. 정렬을 지정하지 않았지만 글자가 가운데에 놓인다.
- 둘째와 셋째 행은 배송비와 합계를 보여 주는 표다. 품목은 왼쪽, 수량은 가운데, 금액은 오른쪽에 맞춘다.
- 긴 글은 `justify`다. 띄어쓰기를 넓혀 줄의 양쪽 끝을 맞춘다. 글꼴마다 글자의 너비가 달라 줄이 바뀌는 곳은 Chrome과 모바일이 다르다.
- 다음 초록색 상자는 `right`를 이어받는다. 왼쪽 안쪽 여백 64px은 글자의 위치에 영향을 주지 않는다.
- 마지막 세 줄은 `direction:rtl`인 두 줄과 상자보다 긴 줄이다. `rtl`에서 `start`는 오른쪽에, `left`는 왼쪽에 놓인다. 긴 줄은 `center`를 지정해도 첫 글자부터 보인다.
- 모바일 화면에서는 색 경계에서 2 CSS px 넘게 떨어진 지점을 화면마다 4만 곳 넘게 Chrome과 비교했다. RGB 값의 차이는 모두 3 이하였다. 글자가 든 줄은 이 비교에서 빼고, 상자의 왼쪽과 오른쪽에 남은 너비를 재서 정렬을 확인했다.
- [HTML](../../../../tests/fixtures/css/c16/root-html-text-align.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c16/root-html-text-align-update.js)로 제목의 스타일을 바꾼다. 변경 전과 후는 각각 설치해 실행했다. 두 상태 모두 상자 23개와 텍스트 17개를 제출했다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

## 비교와 재현

1. 저장소 루트에서 `node tools/css-reference/verify-root-html-text-align.mjs`를 실행하면 Chrome으로 [두 상태의 상자 19개](../../../../tests/fixtures/css/references/root-html-text-align.json)와 [조건 2,904개](../../../../tests/fixtures/css/references/root-html-text-align-cases.json)를 다시 측정한다. 무작위 문서는 [시드가 고정된 생성기](../../../../tools/css-reference/text-align-tree-samples.mjs)로 만들어 실행할 때마다 같다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::root_text_align`으로 [호스트 비교](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/root_text_align.rs)를 실행한다. 상자와 줄의 기준선, 텍스트 노드가 줄마다 차지하는 왼쪽 끝과 너비를 0.1 CSS px 이내에서 비교한다. 글자의 입력 영역도 같은 좌표인지 확인한다. 정렬 규칙 열 가지를 하나씩 틀리게 바꾸면 모두 이 검사가 실패한다.
3. `node --test tools/css-reference/root-html-text-align.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-text-align.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀐 조건과 무작위 문서를 별도 사본에 주입해 검사가 실패하는지 확인했다.

저장하지 않은 무작위 문서 5,600개도 비교했고 2개의 좌표가 달랐다. 두 문서 모두 정렬이 아니라 [Grid 열의 너비](../root-html-grid/README.md#남은-차이)가 다르다.

## 남은 차이

- `text-align-last`와 `text-justify`는 오류로 보고한다. Chrome은 두 속성을 적용한다.
- 아랍 문자와 히브리 문자처럼 오른쪽에서 왼쪽으로 쓰는 글자는 비교하지 않았다. `direction:rtl`은 한글과 영문 문단으로 확인했다.

실기기와 하드웨어 GPU, 모바일 화면의 실제 터치 입력은 이번 범위에 포함하지 않았다.
