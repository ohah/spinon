# S08 · SC-UI-001 혼합 자식과 거부 전후 문서

2026-12-28 · 0.1.0-draft · [카탈로그](../spec/0009-conformance-scenarios.md) · [DOM 동기 변경](../spec/0007-dom-compatibility.md)

- 빈 문서에 DOM 함수로 div#root를 붙인다. HTML 파서를 쓰지 않는다. text left, span 안에 text middle, text right, em 안에 text end를 순서대로 추가한다. em은 DOM 노드 조회용이고 첫 릴리스 HTML 그리기 범위에 넣지 않는다. Chrome 159는 createHTMLDocument의 초기 자식을 전부 지우고, 모바일은 빈 V8 세션을 연다. Node 24.20.0에서 Chrome, Android 17 API 37 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator의 새 문서 각각 두 번을 비교한다.
- 각 변경 직후 같은 JS 실행 흐름에서 childNodes의 종류·이름·순서, 부모·형제, textContent와 객체 동일성을 확인한다. 최종 값은 leftmiddlerightend다. root를 자신과 span 안에 붙이는 두 시도는 각각 HierarchyRequestError여야 한다. 직전·직후 직렬화 결과와 SHA-256이 같아야 하고, 기존 연결과 다음 성공한 변경도 검증한다. Chrome에서는 MutationObserver.takeRecords로 해당 트리의 변경 건수를 기록한다. 모바일은 빈 변경 묶음의 실제 문서·렌더 트리 번호를 읽는다. 생성과 속성 변경도 세는 문서 번호와 연결된 트리 변화만 세는 번호, 브라우저 기록 건수의 절대값은 서로 같다고 가정하지 않는다. 거부 시 어느 값도 증가하면 안 된다.
- 동일 입력을 React 19.2.8 프로덕션 Vite 8.3.1과 Rspack 2.2.7 앱에서도 분리된 빈 트리에 두 번 실행한다. 두 모바일의 렌더러 소유 노드는 변경하지 않는다. 버튼을 누른 뒤 행 수·값 전부가 기준과 일치할 때만 성공으로 기록하고 화면과 접근성 트리를 보관한다. 빈 문서 검사와 앱 내 회귀 검사를 구분한다. DOM 이외의 페인트, 보조 기술, 실기기는 판정하지 않는다.
