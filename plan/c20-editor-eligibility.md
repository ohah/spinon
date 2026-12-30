# C20 · 편집 가능 여부와 안내 문구

0.1.0-draft · [기준](../spec/0001-conformance.md) · [입력의 포커스](c20-editor-state.md)

## 구현 전 대조

2026-12-30의 d5e14e424에서 문서 조회와 CSS의 공통 선택자 경로는 `:read-only`, `:read-write`, `:placeholder-shown`을 해석한 뒤 항상 불일치로 돌려준다. macOS ARM64의 Chrome 159에서 HTML 입력의 값, placeholder, readonly와 disabled를 차례로 바꾸고 matches로 비교했다. 아래 표는 세 선택자와 `:enabled` 및 `:disabled`의 기대값이다.

| 한 줄 입력 | 읽기 전용 | 편집 가능 | 안내 문구 | 사용 가능 | 비활성 |
| --- | --- | --- | --- | --- | --- |
| 빈 값 | 0 | 1 | 0 | 1 | 0 |
| 빈 값, 빈 placeholder | 0 | 1 | 1 | 1 | 0 |
| 공백 한 칸, placeholder 있음 | 0 | 1 | 0 | 1 | 0 |
| 빈 값, placeholder와 readonly="false" | 1 | 0 | 1 | 1 | 0 |
| 빈 값, placeholder와 disabled | 1 | 0 | 1 | 0 | 1 |
| 빈 값, 세 속성 모두 있음 | 1 | 0 | 1 | 0 | 1 |

같은 브라우저에서 일반 div와 버튼은 읽기 전용이다. 편집 가능 조상 아래에서는 명시적 false와 읽기 전용 입력을 제외하고 일반 자손이 편집 가능 상태를 상속한다. 비활성 fieldset의 첫 legend에 있는 입력은 편집 가능하다. 날짜 입력은 편집할 수 있지만 placeholder를 표시하지 않는다. 이 대조로 다른 유형의 네이티브 편집기 지원을 판정하지 않는다.

## 판정과 실패 경로

- 동일 소스의 React·Vue·Svelte와 Vite·Rspack으로 Chrome, Android AVD, iOS Simulator의 프로덕션 앱을 비교한다. 기준 커밋의 두 모바일에서는 React와 Vite로 같은 입력을 먼저 실행한다.
- 빈 텍스트 입력, 7 입력, 읽기 전용, 비활성, 두 속성과 값 지정, placeholder 제거와 복원 순서로 진행한다. 입력 이벤트에서 앱이 값을 쓰기 전에도 새 값에 맞춰 조회하되, 값 속성과 앞서 읽은 정적 목록은 그대로여야 한다.
- 편집 가능 여부와 안내 문구, 비활성 여부를 형제 요소 세 곳의 색으로 구별한다. 매 단계 값을 확인하고 마지막에만 조회 결과를 출력한다. 비활성 상태를 해제한 뒤의 복원과 속성 제거가 누락되면 실패한다.
- 네임스페이스가 있는 동명 속성, 빈 문자열과 공백, 비활성 조상, 입력 종류 변경, 값 미확정과 폐기, 다른 편집기의 조회를 따로 확인한다. 포커스가 없어도 상태를 판정한다. 실기기와 임의의 편집 가능한 HTML 동작은 별도 검증 대상이다.

## 구현 후 검토

- 변경 전 [스타일 테스트](../crates/spinon-style/src/stylo_dom/tests/editability.rs)에서 첫 legend 안의 입력이 편집 가능 상태에 일치하지 않았다. [문서 조회 테스트](../crates/spinon-runtime/src/host/document/query/editability_tests.rs)에서는 빈 두 입력이 모두 빠졌다. HTML 폼 상태 판정과 동기 조회 중인 요소의 값 처리를 연결한 뒤 두 검사를 통과했다.
- 편집한 새 값을 문서에 미리 쓰면 속성 선택자와 폐기 후의 상태까지 달라진다. 새 값이 비었는지만 해당 조회에 넘겼다. 문자 추가와 마지막 문자 제거, 조합 상태에서의 빈 값, 입력 수락과 폐기, 다른 입력과 고정 목록을 확인했다.
- [앱 비교](../spec/internal/evidence/c20-editor-eligibility-2026-12-30/README.md)에서 모바일 접근성 트리는 빈 값 자리에 안내 문구를 보였다. 웹의 빈 문자열과 모바일의 표시값을 구분했다. 수집 절차를 공유하는 기존 포커스 앱도 React·Vite의 Chrome 화면 7단계에서 이전 기록과 요소 트리, 활성 요소가 같았다.
- 반대 상태의 PNG를 넣고 기록의 해시를 다시 써도 안내 문구 표시가 다르면 검증기가 거부했다. 한 줄 입력의 [적합성 기록](../spec/internal/evidence/x16-editor-eligibility-2026-12-30/README.md)을 확인했다. 실기기, 여러 줄 입력 편집, 다른 종류의 컨트롤 전체를 포함하는 판정은 남았다.
