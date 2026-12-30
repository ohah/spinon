# C29 · 중첩 규칙과 그룹의 조회·편집

2026-12-30 · 0.1.0-draft · [시트와 규칙](../spec/internal/0161-stylesheet-list.md) · [앱 입력](../packages/cli/scripts/dom/nestedrules.js) · [문서 입력](../tools/css-reference/cssom-sheets/nested.js)

## 사전 비교와 성공 조건

26744ba5c의 모바일 CSSStyleRule은 중첩 부분을 문자열로 간직하지만 cssRules가 없다. macOS arm64 표준 모드 Chrome 159에서 다음 문서 입력 28행을 두 번 확인했다. Android 17 ARM64 AVD와 iOS 26.2 Simulator에서 변경 전에는 첫 행이 거짓이어야 한다.

- 스타일 규칙과 조건 그룹의 cssRules는 같은 목록을 반환한다. 앞에 규칙을 넣어도 기존 규칙·선언 참조는 같다. 자식 선택자 b와 > i의 표기는 각각 & b, & > i다. 매체 그룹 아래의 선택자에도 조상 스타일 규칙이 있으면 이 기준을 적용한다. 스타일 규칙 아래에 직접 선언을 추가하면 별도 CSSNestedDeclarations가 된다.
- 손자의 선언을 갱신하면 자식과 부모의 cssText에도 나타난다. 부모를 삭제하면 자식의 parentRule은 그 부모이고 parentStyleSheet는 null이다. 자식을 지우면 parentRule도 null이다. 문서와 분리된 규칙의 편집은 새 연결로 넘어가지 않는다. 스타일 원문은 유지된다.
- 범위 밖 번호, 두 규칙과 잘못된 구문, 금지된 계층, 잘못된 수신자와 인수 변환 중 삭제를 구분한다. 거절 전후 목록과 문서 상태, 크기 한도와 중첩 선택자의 파싱을 확인한다.
- 앱은 배율 1, 2.625, 3에서 Chrome 기준을 수집한다. 부모 90px, 자식 78px, 선언 변경 73px, 대상 해제 90px, 클래스 변경 73px, 매체 그룹의 손자 57px, 변경 62px, 제거 73px, 클래스 복원 90px, 부모 선택자 교체 128px, 부모와 자식 복원 73px, 자식 삭제 후 90px, 부모 삭제 뒤 128px을 포함한 17행이다. Vite·Rspack으로 각각 웹과 두 모바일 앱에서 두 번씩 누른다. 기존 시트와 최상위 규칙, 선언의 조회·편집도 다시 실행한다.


## 추가 경계 조건

[그룹 경계 입력](../tools/css-reference/cssom-sheets/nested-edges.js) 9행을 Chrome에서 두 번 실행했다. 레이어·컨테이너·시작 스타일·범위 규칙의 자식과 이름공간 선택자를 확인한다. 속성 선택자 문자열의 &는 부모 기호가 아니다. 변환 중 부모가 삭제되면 자식 변경은 해당 트리에만 나타나고, 시트 교체 뒤의 삽입도 기존 시트에만 보인다.
