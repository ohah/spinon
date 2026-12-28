# 0137 · 앱 문서의 자식 컬렉션과 검색

2026-12-28 · 0.1.0-draft · J10·J11 일부 · [계획과 비교 기준](../../plan/j11-dom-collections.md) · [실행 기록](evidence/j11-dom-collections-2026-12-28/README.md)

웹에서는 브라우저의 DOM을 쓴다. 모바일의 비공개 [V8 문서](../../native/v8/src/spinon_dom_facade.inc)는 [목록과 검색](../../native/v8/src/spinon_dom_collections.inc)에서 현재 세션의 HostDocument를 동기 조회한다. 예를 들어 다음 코드의 마지막 값은 2와 1이다.

```js
const box = document.createElement('div')
const all = box.childNodes
const elements = box.children
box.appendChild(document.createTextNode('이름'))
box.appendChild(document.createElement('span'))
console.log(all.length, elements.length)
```

- Node의 childNodes는 Text도 담는 NodeList다. Document와 Element의 children은 직접 자식 요소만 담는 HTMLCollection이다. 같은 부모의 같은 속성은 같은 목록을 반환한다. 보관한 목록은 부모를 유지하며 길이, 순번, 이름과 반복은 이미 커밋된 변경을 본다. WeakMap 밖에 목록을 모아 두지 않는다.
- 두 목록 모두 length, item, 숫자 인덱스와 반복을 제공한다. 범위 밖 item은 null, 없는 속성은 undefined다. item은 unsigned long으로 변환하며 인수 누락과 Symbol·BigInt 변환은 TypeError다. NodeList는 entries, keys, values, forEach도 제공한다. forEach는 시작 시 길이까지만 순회하고 반복자는 다음 조회 시점의 길이를 쓴다. 직접 순번 대입으로 트리가 변하지 않는다.
- HTMLCollection의 namedItem은 비어 있지 않은 이름의 id를 먼저 찾고 없으면 name을 찾는다. 같은 종류에서는 첫 번째가 우선이다. 앞의 name과 뒤의 id가 겹치면 Chrome 159의 id 우선을 따른다. 둘을 합쳐 문서 순서로 찾는 [DOM 표준](https://dom.spec.whatwg.org/#dom-htmlcollection-nameditem)과 차이가 있다. 속성으로 접근하면 내장 이름과 숫자 인덱스가 우선이다.
- Node의 lastChild, previousSibling, isConnected와 Document·Element의 childElementCount, firstElementChild, lastElementChild를 제공한다. Element·Text의 previousElementSibling, nextElementSibling은 Text를 건너뛴다. 일치하는 관계가 없으면 null이다. 문서 자신은 연결 상태다.
- document.getElementById('app')은 현재 문서에 연결된 요소 중 같은 id를 가진 첫 요소를 문서 순서로 찾는다. 빈 문자열과 실패는 null, 누락 인수와 잘못된 수신자는 TypeError다. 별도 인덱스 없이 깊이 우선으로 방문하고 반환할 요소만 JS 객체로 만든다.
- 직접 자식 요소의 순번과 형제는 형제 수에 비례해 읽을 수 있다. 전체 요소 목록 반복 시 반복적인 선형 검색으로 비용이 제곱까지 증가할 수 있다. ID 검색의 순회 스택은 깊이에 비례한다. 조회로 스타일·레이아웃을 요청하지 않는다. 별도 문서, 모든 Web IDL 속성 기술자와 플랫폼 객체 특수 동작, 실기기 비용은 미검증이다.
