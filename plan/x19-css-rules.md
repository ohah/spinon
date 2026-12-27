# X19 · 선택 요소의 규칙 우선순위

2026-12-28. [컴포넌트 예제](../packages/cli/examples/components/App.jsx)의 CSS를 [일곱 규칙](../spec/internal/evidence/x19-rules-2026-12-28/before.css)으로 바꾼다. 제목을 고른 뒤 [important를 뺀 규칙](../spec/internal/evidence/x19-rules-2026-12-28/after.css)으로 교체하고 다시 고른다. Chrome의 element.matches와 getComputedStyle, 직접 센 선언 위치를 기준으로 Android AVD·iOS Simulator에서 Vite와 Rspack을 각각 대조한다.

- 제목에는 3·4·5·6행이 맞는다. 처음 color는 6행의 important, 교체 뒤에는 5행의 두 번째 .title이 이긴다. font-size는 더 늦게 나온 p보다 구체적인 5행이 이긴다. 7행의 .output은 제목에 맞지 않는다. 최종 색은 #0088aa에서 #226644로 바뀌고 글자 크기는 28px로 유지돼야 한다.
- 선택한 요소의 선언별 속성·행·열·중요도·판정과 실제 계산값을 확인한다. 이전 화면은 거절한다. 기기와 웹 문서는 숫자 규칙 번호만 보내고 개발 서버가 빌드 시점의 원문에서 위치와 우선순위를 읽는다. 같은 위치에 다른 소스가 들어온 경우를 검사한다. 선택자, ID·클래스 문자열이나 작성한 값은 공개하지 않는다.
- 첫 비교는 단일 작성자 시트, 평평한 단순 선택자, 한정한 긴 속성명과 리터럴을 대상으로 한다. 인라인 스타일·중첩·조건·레이어·복합 선택자, 모호한 약식 또는 원문과 다른 계산값에는 승자를 추정하지 않는다. 지원하지 않는 경우에도 기본 노드와 박스는 남긴다.
