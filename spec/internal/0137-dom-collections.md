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
- getElementsByTagName은 HTML 요소를 찾을 때 검색어의 ASCII 대문자만 소문자로 바꾸고 저장된 로컬 이름과 비교한다. 별표 하나는 모든 요소를 뜻한다. getElementsByClassName은 HTML 공백으로 나눈 모든 클래스 토큰을 포함해야 일치한다. 중복과 순서는 결과에 영향을 주지 않는다. 대소문자를 구분하며 빈 토큰 목록은 아무것도 찾지 않는다. 두 메서드 모두 선택자 문법을 해석하지 않는다.
- 같은 수신자와 메서드에서 문자열로 바꾼 인수가 완전히 일치하면 아직 보관 중인 목록을 다시 받는다. 일치할 수 있는 태그가 같아도 검색어의 대소문자가 다르면 다른 목록이다. 잘못된 수신자, 누락 인수와 Symbol은 TypeError다. 사용자 문자열 변환 중 발생한 변경과 예외는 그대로 반영한다.
- 모바일은 순회 중 노드 번호만 쌓고, 결과를 꺼낼 때 해당 노드의 래퍼를 얻는다. 목록은 기준 요소를 유지하고 검색 캐시는 목록을 약하게 참조한다. 같은 검색어로 새 목록을 만든 뒤 이전 정리 통지가 와도 새 항목을 지우지 않는다. 정리 시점은 보장하지 않는다. 길이와 인덱스를 매번 읽으며 큰 문서에서 전체 반복은 자손 수의 제곱에 비례할 수 있다. 별도 네임스페이스·호환 모드의 이름 처리와 실기기 성능은 검증하지 않았다.

## 이름공간과 로컬 이름

2026-12-29 추가 · 0.1.0-draft · [대조 계획](../../plan/j10-namespace.md) · [HTML 요소 검색 기록](evidence/j10-namespace-2026-12-29/README.md)

```js
const root = document.createElement('div')
const child = document.createElement('sPaN')
const spans = root.getElementsByTagNameNS(child.namespaceURI, 'span')
root.append(child)
console.log(child.localName, child.tagName, child.prefix) // span SPAN null
console.log(spans[0] === child, root.getElementsByTagNameNS('*', 'SPAN').length) // true 0
child.remove()
console.log(spans.length) // 0
```

- Element의 namespaceURI는 요소 이름공간을 반환하고 빈 값은 null로 읽는다. createElement로 만든 요소의 값은 http://www.w3.org/1999/xhtml이다. prefix는 현재 접두사를 저장하지 않으므로 null이다. localName은 원래 저장한 로컬 이름이다. 세 속성은 읽기 전용이다.
- [Document와 Element의 getElementsByTagNameNS](../../native/v8/src/spinon_dom_collections.inc)는 두 인자를 순서대로 변환한다. 이름공간의 null, undefined와 빈 문자열은 이름공간이 없는 경우를 찾는다. 로컬 이름은 문자열로 바꾼다. 두 조건 모두 대소문자를 구별한다. 각 인자에서 별표 하나는 해당 조건을 제한하지 않는다. 인수 누락·잘못된 수신자·Symbol은 TypeError다.
- 결과는 현재 문서 순서의 라이브 HTMLCollection이다. Document에서는 루트 요소를 포함하며 Element에서는 자기 자신을 빼고 자손만 찾는다. 같은 수신자에 정규화한 두 인자로 다시 조회하면 보관 중인 같은 목록을 받는다. 이 동작은 [DOM 기준](https://dom.spec.whatwg.org/#concept-getelementsbytagnamens)이 허용하는 선택이다. 일반 태그 검색과 목록 캐시를 구분한다.
- [내부 조회](../../crates/spinon-runtime/src/host/document/query/structure.rs) 15번은 요소 연결 키와 필드 번호를 받는다. 0은 이름공간이고 1은 로컬 이름이다. HTML의 대문자 태그 이름에서 역변환하지 않는다. 존재하지 않는 키·Text·다른 필드 번호는 거절한다. 이 조회는 저장된 이름만 읽는다. 생성 범위는 아래에 명시한다.

## 일반 요소의 이름과 생성 옵션

2026-12-29 추가 · 0.1.0-draft · [검증 계획](../../plan/j10-element-names.md) · [모바일 실행 전후](evidence/j10-element-names-2026-12-29/README.md)

```js
const first = document.createElement('글AV')
const second = document.createElement('A:B')
console.log(first.localName, first.tagName) // 글av 글AV
console.log(second.localName, second.prefix) // a:b null
```

- 일반 생성은 [로컬 이름](https://dom.spec.whatwg.org/#valid-element-local-name) 전체를 검사하고 ASCII 대문자만 소문자로 바꾼다. 콜론은 이름에 포함된다. 예를 들어 A:와 한글-2는 유효하다. 첫 글자가 영문자인 a?는 유효하고 한A?는 InvalidCharacterError다. 이름공간을 지정하는 createElementNS의 콜론과 대소문자 처리는 아래와 같다.
- 이름을 문자열로 바꾼 뒤 옵션의 customElementRegistry와 is를 순서대로 읽는다. 변환이 실패하면 오류를 전달하고 이름은 검사하지 않는다. 올바르지 않은 이름과 기존 1,024 UTF-16 코드 단위 한도 초과는 InvalidCharacterError다.
- [모바일 구현](../../native/v8/src/spinon_dom_element_namespace.inc)은 사용자 정의 요소를 등록할 수 없다. null과 undefined 외의 레지스트리 전달은 TypeError이며, is가 undefined 이외의 값이면 문자열 변환과 이름 검사 후 NotSupportedError다. 짝이 맞지 않는 서로게이트와 저장할 수 없는 유니코드 공백도 NotSupportedError다. 해당 경로에서 새 요소를 등록하지 않는다.

## HTML 이름공간에서 요소 만들기

2026-12-29 추가 · 0.1.0-draft · [대조 계획](../../plan/j10-create-element-ns.md) · [두 번들러와 세 플랫폼의 결과](evidence/j10-create-element-ns-2026-12-29/README.md)

```js
const html = 'http://www.w3.org/1999/xhtml'
const box = document.createElement('div')
const mixed = document.createElementNS(html, 'DiV')
box.append(mixed, document.createElement('DiV'))
console.log(mixed.localName, mixed.tagName) // DiV DIV
console.log(box.getElementsByTagName('DiV').length) // 1
console.log(box.getElementsByTagNameNS(html, 'DiV')[0] === mixed) // true
console.log(mixed.isDefaultNamespace(html)) // true
```

- [모바일의 createElementNS](../../native/v8/src/spinon_dom_element_namespace.inc)는 접두사가 없는 HTML 요소의 원래 철자를 유지한다. 일반 생성으로 만든 div만 위의 일반 태그 검색과 div 유형 선택자에 일치한다. 같은 유형의 형제 판정과 복제도 원래 철자를 쓴다. 속성 이름에는 기존 HTML 규칙이 적용된다.
- 이름공간, 이름, 생성 옵션 순서로 인수를 변환한다. 잘못된 이름은 InvalidCharacterError, 이름공간과 접두사의 잘못된 조합은 NamespaceError다. 유효해도 접두사, HTML 이외의 이름공간, is 옵션, 1,024 UTF-16 코드 단위를 넘는 이름, 짝이 맞지 않는 서로게이트와 저장할 수 없는 공백은 생성 전에 NotSupportedError로 거절한다. 사용자 정의 요소 레지스트리는 지원하지 않는다.
- lookupNamespaceURI와 isDefaultNamespace는 인수 변환이 끝난 시점의 요소를 기준으로 조회한다. 문서는 첫 요소, 텍스트는 부모 요소를 쓴다. 기준 요소가 있으면 xml과 xmlns의 예약 이름공간도 조회한다. 부모가 없는 텍스트는 조회 결과가 null이고 기본 이름공간도 없다.
- 일반 setAttribute로 설정한 xmlns 속성은 선언으로 취급하지 않는다. 이 호스트에는 접두사나 선언이 저장되지 않으므로 lookupPrefix는 인수 변환 후 null이다. 빈 문자열은 조회 시 null로 해석한다. XML 문서, SVG 요소 생성과 렌더링, 이름공간이 있는 속성 생성은 별도다.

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
