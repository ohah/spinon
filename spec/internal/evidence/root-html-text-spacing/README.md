# 기본 HTML의 글자 간격과 들여쓰기

[계획](../../../../plan/c16-2-root-html-text-spacing.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#글자-간격과-들여쓰기) · [검사 기록](checks.log)

제목의 `letter-spacing`을 0에서 4px로 바꾼다. 글자 사이만 벌어지고 상자와 다른 글자는 그대로다. Chrome 화면의 검은 네모는 시험용 글꼴로 쓴 숫자와 문장 부호다.

![제목의 글자 간격을 바꾸기 전과 후의 Chrome, Android, iOS 화면](compare.png)

| 비교 조건 | 구현 전에 다른 조건 | 구현 후에 다른 조건 |
| --- | ---: | ---: |
| 내용·간격·들여쓰기 조합 2,160개 | 2,130 | 0 |
| 무작위 문서 600개 | 600 | 0 |

위 값은 고정 글꼴을 쓰는 호스트 런타임에서 비교한 결과다. 구현 전에 다른 조건 가운데 4개는 글자의 좌표가 달랐고 나머지는 레이아웃 오류로 끝났다.

- 첫 행의 부모에는 6px 간격이 있다. 버튼은 간격을 이어받지 않으므로 직접 지정한 첫 버튼만 12px씩 벌어진다.
- 표의 첫 행은 낱말 사이를 16px, 숫자 사이를 8px 넓힌다. 끝에 맞춘 숫자의 오른쪽에도 8px이 남는다. 둘째 행은 ‘합계’만 12px씩 벌리고 금액은 1px씩 좁힌다.
- 이어지는 두 문단은 `text-indent`가 32px과 -32px이다. 첫 줄만 들여 쓰거나 내어 쓰고 둘째 줄은 원래 자리에서 시작한다.
- 다음 줄은 상자 너비의 25%인 76px을 들여 쓴다. 가운데의 초록색 상자는 첫 줄만 40px 들여 쓰고, 안쪽 블록 뒤에 이어지는 글자는 들여 쓰지 않는다.
- `direction:rtl`인 줄은 오른쪽에서 40px을 들여 쓴다. 마지막 줄은 가운데에 맞춘다. 마지막 글자 뒤의 12px도 줄의 너비에 들어가므로 글자가 6px 왼쪽에 놓인다.
- 모바일 화면에서는 색 경계에서 2 CSS px 넘게 떨어진 지점을 화면마다 3만 곳 넘게 Chrome과 비교했다. RGB 값의 차이는 모두 3 이하였다. 글자가 든 줄은 이 비교에서 빼고, 글자 사이의 빈칸과 줄의 양쪽에 남은 너비를 재서 간격과 들여쓰기를 확인했다.
- [HTML](../../../../tests/fixtures/css/c16/root-html-text-spacing.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c16/root-html-text-spacing-update.js)로 제목의 스타일을 바꾼다. 변경 전과 후는 각각 설치해 실행했다. 두 상태 모두 상자 23개와 텍스트 17개를 제출했다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

## 비교와 재현

1. 저장소 루트에서 `node tools/css-reference/verify-root-html-text-spacing.mjs`를 실행하면 Chrome으로 [두 상태의 상자 18개](../../../../tests/fixtures/css/references/root-html-text-spacing.json)와 [조건 2,760개](../../../../tests/fixtures/css/references/root-html-text-spacing-cases.json)를 다시 측정한다. 무작위 문서는 [시드가 고정된 생성기](../../../../tools/css-reference/text-spacing-tree-samples.mjs)로 만들어 실행할 때마다 같다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::root_text_spacing`으로 [호스트 비교](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/root_text_spacing.rs)를 실행한다. 상자와 줄의 기준선, 텍스트 노드가 줄마다 차지하는 왼쪽 끝과 너비를 0.1 CSS px 이내에서 비교한다. 간격 규칙 열 가지를 하나씩 틀리게 바꾸면 모두 이 검사가 실패한다.
3. `node --test tools/css-reference/root-html-text-spacing.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-text-spacing.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀐 조건과 무작위 문서를 별도 사본에 주입해 검사가 실패하는지 확인했다.

저장하지 않은 무작위 문서 4,000개도 비교했고 모두 일치했다.

## 남은 차이

- [CSS Text 명세](https://www.w3.org/TR/css-text-4/#letter-spacing-property)는 줄의 양쪽 끝에 간격을 두지 않지만, 기본 HTML은 Chrome처럼 마지막 글자 뒤에도 간격을 둔다. 다른 브라우저의 동작은 확인하지 않았다.
- `text-indent`의 `hanging`과 `each-line`, `min()`과 `max()`처럼 백분율이 남는 식은 오류로 보고한다.
- 아랍 문자와 히브리 문자처럼 오른쪽에서 왼쪽으로 쓰는 글자는 비교하지 않았다. `direction:rtl`은 한글과 영문 문단으로 확인했다.

실기기와 하드웨어 GPU, 모바일 화면의 실제 터치 입력은 이번 범위에 포함하지 않았다.
