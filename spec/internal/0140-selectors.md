# 0140 · Stylo 문서 검색과 정적 NodeList

2026-12-28 · 0.1.0-draft · J11 일부 · [계획](../../plan/j11-selectors.md) · [실행 기록](evidence/j11-selectors-2026-12-28/README.md)

웹은 표준 모드 브라우저의 검색 API를 사용한다. 모바일 [문서의 선택자 API](../../native/v8/src/spinon_dom_selectors.inc)는 동기 [문서 조회](../../crates/spinon-runtime/src/host/document/query.rs)에서 [Stylo 0.22.0과 selectors 0.41.0](../../crates/spinon-style/src/stylo_dom/query.rs)을 호출한다.

```js
const box = document.createElement('div')
const row = document.createElement('p')
row.className = 'row'
box.appendChild(row)
const saved = box.querySelectorAll(':scope > p.row')
box.removeChild(row)
console.log(saved.length, saved[0] === row, box.querySelector('.row'))
```

결과는 1, true, null이다. 변경 뒤 다시 검색하면 현재 자식을 본다.

- Document와 Element의 querySelector는 첫 일치 또는 null을, querySelectorAll은 비어 있어도 새 NodeList를 돌려준다. 한 번 검색한 결과는 문서 순서로 중복 없이 보관한다. [라이브 childNodes](0137-dom-collections.md)와 달리 목록의 구성과 순서는 변하지 않는다. 정적 목록은 해당 노드의 JS 객체를 유지한다. 노드 자체의 속성은 계속 바뀔 수 있다.
- Element에서 검색하는 대상은 자손이다. 본인은 제외하되 선택자 판정에는 조상과 형제도 사용한다. matches는 자신을 검사하고 closest는 자신부터 가장 가까운 조상을 찾거나 null을 반환한다. :scope는 기준 요소를 가리킨다. 문서에서는 첫 루트 요소가 기준이다. 분리된 최상위 요소는 :root가 아니다.
- 요소·클래스·ID·속성, 공백과 자식·인접·후속 형제 결합자, 목록, 위치, :not·:is·:where·:has와 선택자 이스케이프를 실행 기록의 범위에서 비교했다. 검색용 파서는 :has와 :nth-child 및 :nth-last-child의 of를 독립적으로 허용한다. 조회는 CSS 적용의 전역 설정과 루트 연결 조건을 변경하지 않는다. 기본 HTML 문서의 [조건에 맞는 형제 순번](../0008-css-compatibility.md#조건에-맞는-형제의-순번)은 별도의 스타일시트 설정을 사용한다. 다중 문서 루트 간 형제 검색, 사용자 상태·전체 선택자와 전체 CSSOM 적합성은 보장하지 않는다.
- 누락 인수·잘못된 수신자·Symbol은 TypeError다. 문자열 변환 뒤 조회한다. 잘못된 문법은 빈 문서에서도 SyntaxError인 DOMException이다. 모바일의 기존 조회 이름 한도 1,024 UTF-16 단위와 원문 여는 소괄호 32개를 초과하면 QuotaExceededError다. 소괄호는 문자열과 주석 안의 문자까지 센다. 이 보수적인 제한은 모바일 전용이다.
- 내부 readDocument의 종류 9는 순서대로 모드 0·1·2·3으로 첫 일치, 전체, 자신, 가까운 조상을 요청한다. 기준 ID 0은 문서다. exists와 value로 일치 여부와 첫 연결 키를 돌려준다. 전체 모드의 text는 쉼표로 나눈 양의 십진수 키이고, 빈 목록은 빈 문자열이다. 조회 결과 버퍼는 UTF-16 단위 16,777,216개까지다.
- [한 줄 입력의 포커스](0109-document-controls.md#포커스에-따른-스타일)에서만 이탈 전파 중 모드에 4를 더한다. 예를 들어 모드 5는 blur 또는 focusout에서 전체 일치를 찾는다. 이때 두 입력의 공통 조상에만 :focus-within을 적용한다. 전파 중인 이전 키가 없으면 이 비트를 붙인 내부 요청을 거부한다. 앱은 모드를 직접 지정하지 않는다.
- [편집 가능 여부와 안내 문구](0109-document-controls.md#편집-가능-여부와-안내-문구) 조회에서 [query_dom_with_editor](../../crates/spinon-style/src/stylo_dom/query.rs)는 기존 인수 뒤에 선택적인 QueryEditor를 받는다. element는 문서 세대가 포함된 핸들이고 value_is_empty는 처리 중인 값이 비었는지 나타낸다. 예를 들어 빈 입력에 첫 글자가 오면 false다. [호스트](../../crates/spinon-runtime/src/host/document/selection.rs)는 처리 중인 입력이 없으면 None을 전달한다. query_dom은 항상 None으로 호출한다. JS에서 사용하는 모드와 오류는 같다.
- 조회 시 불변 문서 사본과 해당 트리의 Stylo view를 만들고 현재 커밋을 읽는다. 트리 변경·레이아웃·화면 제출을 요청하지 않는다. 결과가 있는 전체 검색은 버퍼 크기 조회와 채우기에서 검색을 두 번 실행한다. 문서 크기, 선택자 복잡도와 결과 수에 따른 시간·메모리 비용이 있으며 실기기 비용을 측정하지 않았다.
