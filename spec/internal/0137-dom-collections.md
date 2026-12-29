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

## 태그와 클래스로 자손 찾기

2026-12-29 · 0.1.0-draft · [계획](../../plan/j10-descendant-collections.md) · [실행 결과](evidence/j10-descendants-2026-12-29/README.md)

```js
const box = document.createElement('div')
const labels = box.getElementsByClassName('label active')
const spans = box.getElementsByTagName('span')
const title = document.createElement('span')
title.className = 'active label'
box.appendChild(title)
console.log(labels[0] === title, spans.length) // true 1
title.classList.remove('active')
console.log(labels.length, spans.length) // 0 1
```

- Document와 Element의 두 메서드는 현재 문서 순서의 HTMLCollection을 반환한다. 요소 자신과 Text는 제외하며 Document에서는 루트 요소도 포함한다. 분리된 요소의 자손도 찾는다. [정적인 querySelectorAll](0140-selectors.md)과 달리 이미 반환된 목록도 변경 뒤 다시 읽으면 새 결과가 보인다.
- getElementsByTagName은 HTML 태그의 ASCII 대소문자를 구분하지 않고 별표 하나는 모든 요소를 뜻한다. getElementsByClassName은 HTML 공백으로 나눈 모든 클래스 토큰을 포함해야 일치한다. 중복과 순서는 결과에 영향을 주지 않는다. 대소문자를 구분하며 빈 토큰 목록은 아무것도 찾지 않는다. 두 메서드 모두 선택자 문법을 해석하지 않는다.
- 같은 수신자와 메서드에서 문자열로 바꾼 인수가 완전히 일치하면 아직 보관 중인 목록을 다시 받는다. 일치할 수 있는 태그가 같아도 검색어의 대소문자가 다르면 다른 목록이다. 잘못된 수신자, 누락 인수와 Symbol은 TypeError다. 사용자 문자열 변환 중 발생한 변경과 예외는 그대로 반영한다.
- 모바일은 순회 중 노드 번호만 쌓고, 결과를 꺼낼 때 해당 노드의 래퍼를 얻는다. 목록은 기준 요소를 유지하고 검색 캐시는 목록을 약하게 참조한다. 같은 검색어로 새 목록을 만든 뒤 이전 정리 통지가 와도 새 항목을 지우지 않는다. 정리 시점은 보장하지 않는다. 길이와 인덱스를 매번 읽으며 큰 문서에서 전체 반복은 자손 수의 제곱에 비례할 수 있다. 별도 네임스페이스·호환 모드의 이름 처리와 실기기 성능은 검증하지 않았다.

## 문서에서 이름으로 찾기

0.1.0-draft · J10 · [계획과 비교 기준](../../plan/j10-document-names.md) · [실행 근거](evidence/j10-document-names-2026-12-29/README.md)

```js
const contacts = document.getElementsByName('contact')
const saved = document.querySelectorAll('[name="contact"]')
// 렌더러가 첫 input의 name을 바꾼 뒤 다시 읽는다.
console.log(contacts.length, saved.length)
```

- Document에서만 제공한다. 속성 name의 문자열이 정확히 일치하는 연결된 요소를 문서 순서로 반환한다. 숨겨진 자손도 포함한다. id로 대체하지 않으며 빈 문자열은 빈 name 속성에만 일치한다. 잘못된 수신자를 인수 변환 전에 거부한다. 인수 생략과 Symbol은 TypeError다.
- 결과는 라이브 NodeList다. 같은 이름으로 재조회하면 보관 중인 같은 객체를 돌려준다. 인덱스에 접근할 때마다 현재 상태를 읽는다. 태그와 클래스 검색의 HTMLCollection과 달리 namedItem과 이름별 프로퍼티를 제공하지 않는다. 모바일에서 검색과 캐시의 비용은 위의 자손 검색과 같다.
- 모바일 공통 렌더러의 input과 button은 문자열 name을 받고 null과 undefined는 속성을 제거한다. 다른 태그에 name을 지정하거나 다른 타입을 주면 TypeError다. 기본 DOM 검색은 태그를 제한하지 않는다. 이 변경은 모바일 요소의 name 프로퍼티, 폼 제출, 전역 이름 노출까지 보장하지 않는다.
