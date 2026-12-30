# C29 · 컨테이너 조건과 범위의 세부 조회

2026-12-31 · 0.1.0-draft · [중첩 규칙과 그룹](../spec/internal/0161-stylesheet-list.md#중첩-규칙과-그룹)

## 사전 비교

표준 모드 Chrome 159에서 [문서 입력](../tools/css-reference/cssom-sheets/group-fields.js) 29행을 두 번 실행했다. [앱 입력](../packages/cli/scripts/dom/groupfields.js)은 배율 1, 2.625, 3에서 각 16행을 두 번씩 실행했다. 기준 제품에서 Android 17 ARM64 AVD와 iOS 26.2 Simulator는 문서 첫 행에 거짓을 반환하고 앱은 그룹 세부 조회 누락으로 중단돼야 한다. 변경 후에는 두 환경의 문서, Vite·Rspack의 웹·Android·iOS 앱 모두 같은 입력을 두 번씩 통과해야 한다.

- CSSContainerRule은 단일 조건일 때 containerName과 containerQuery를 분리해 제공한다. 이름이 없는 경우는 빈 문자열이고, 둘 이상의 조건이면 두 속성 모두 빈 문자열이다. conditions는 이름과 질의를 가진 객체의 고정 배열이다. 항목의 name과 query를 바꿔도 원래 규칙은 바뀌지 않는다. 특수 문자의 이스케이프는 containerName과 conditions 안의 name에서 다르다.
- CSSScopeRule의 start와 end는 괄호를 벗긴 선택자 문자열이며 생략한 경계는 null이다. 함수 안 쉼표와 괄호, 속성값 안의 괄호와 to가 경계를 바꾸지 않는다. 부모가 분리된 뒤에도 이전 목록과 자식, 범위를 조회한다.
- CSSConditionRule의 conditionText와 위 속성의 접근자는 읽기 전용이다. 잘못된 수신자는 TypeError, Reflect.set은 false, 엄격 모드 대입은 TypeError다. CSSMediaRule의 MediaList를 바꾸는 경로와 구별한다.
- 앱에서 생성 시트를 붙이기 전과 후의 너비는 128, 76px이다. 조건 기록을 편집하고 선언을 바꾼 뒤 63px, 컨테이너를 180px로 줄이면 128px, 220px로 늘리면 63px이다. 클래스 변경과 복원, 그룹 삭제 뒤는 50, 63, 128px이다. 범위는 별도 시트에서 검사한다.

## 검토할 실패 경로

단순한 공백·쉼표 분리는 이스케이프와 중첩 함수의 경계를 잃는다. 규칙 파서가 구분한 항목과 순서를 보존해야 한다. 목록 재조회와 항목 편집, 규칙 재직렬화, 부모 교체와 분리, 그룹 안의 삽입·삭제를 비교한다. 실제 화면 계산과 분리된 시트의 조회를 구별한다. 전체 범위 선택자 렌더링과 모든 컨테이너 문법, 실기기 성능은 이 확인으로 판정하지 않는다.

## 앱 비교에서 확인한 선언 손실

그룹 조회만 연결했을 때 Android와 iOS에서 모두 축소 뒤 확대 행의 너비가 128px에 머물렀다. 같은 순간에 기준 요소의 계산 너비는 220px, 양쪽 패딩을 더한 바깥 너비는 268px이고 자식의 규칙에 지정한 너비는 63px이었다. [선언 입력](../tools/css-reference/cssom-sheets/group-declaration.js)에서 width 대입 뒤 container-name과 container-type을 다시 읽는 첫 행이 두 모바일 모두 거짓이었다.

수정 전에 Chrome에서 두 번 확인한 11행을 추가 기준으로 삼는다. width만 바꿨을 때 panel과 inline-size가 유지되고, container-type에 size를 중요 선언으로 지정한 뒤 잘못된 단일 값을 대입해도 기존 값과 우선순위가 남아야 한다. 이름을 삭제하면 원래 이름 목록을 반환한다. 요소의 인라인 선언도 container 축약형과 10cqw, 교체 뒤 1cqh를 보존해야 한다. 규칙이 참이 되는 너비와 거짓이 되는 너비를 모두 다시 확인한다. CSSOM 파싱을 마친 다음 다른 프로필의 설정이 복원되는지도 확인한다.
