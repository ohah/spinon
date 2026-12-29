# 0154 · 노드 복제와 구조 동등성

2026-12-29 · `0.1.0-draft` · J10 일부 · [계획](../../plan/j10-clone.md) · [실행 근거](evidence/j10-clone-2026-12-29/README.md)

웹 앱은 브라우저 DOM을 사용한다. Android와 iOS에서는 [앱 문서](0020-s03-dom-facade.md)의 HTML Element와 Text에 한해 아래 호출을 제공한다.

```js
const original = document.createElement('p')
original.className = 'line'
original.appendChild(document.createTextNode('서울역'))
const copy = original.cloneNode(true)
console.log(copy.parentNode, copy === original, copy.isEqualNode(original)) // null, false, true
copy.firstChild.data = '부산역'
console.log(original.textContent, copy.isEqualNode(original)) // 서울역, false
```

## 호출과 차이

- [cloneNode(deep)](../../native/v8/src/spinon_dom_clone.inc)는 같은 문서에 분리된 새 노드를 만든다. 생략하거나 거짓인 경우 요소는 이름과 속성만 복사한다. 참인 경우 자손과 형제 순서, 빈 텍스트도 보존한다. Text는 어느 쪽이든 UTF-16 코드 단위를 보존한다. addEventListener로 추가한 리스너와 JS에서 붙인 프로퍼티는 복사하지 않는다. id도 속성이므로 문서에 붙이기 전에 중복에 주의한다.
- [isEqualNode(other)](../../native/v8/src/spinon_dom_facade.inc)는 부모와 객체가 달라도 종류, 요소 이름과 이름공간, 속성 집합, 자식 순서와 경계, 텍스트가 같으면 참이다. 리스너, 포커스와 속성 등록 순서는 비교에서 제외한다. null과 명시한 undefined는 거짓이다. 필수 인수를 생략하거나 노드 이외의 객체를 넣거나 수신자가 잘못되면 TypeError다. 현재 문서는 자신과만 같다.
- 모바일 문서 자체를 복제하거나 HTML 이외의 이름공간, 이름공간이 있는 속성을 복사하려 하면 NotSupportedError다. 브라우저의 별도 Document, 특수한 폼 상태, 리소스 로딩 상태, 사용자 정의 요소, 템플릿과 섀도 트리는 제공 범위 밖이다. 복제는 원본에 대한 쓰기 권한을 추가하지 않는다. 복제한 요소를 연결하는 시점에 기존 [변경 권한](0003-shared-host-contract.md)을 적용한다.

## 모바일 내부 조회와 변경

[문서 조회](../../crates/spinon-runtime/src/host/document/query/structure.rs) 12번은 두 양의 외부 번호를 받아 트리를 반복 순회해 비교한다. 13번은 요소의 로컬 이름과 속성 이름을 JSON 배열로 읽는다. 속성의 등록 순서를 적용한다. index 0은 복제에 필요한 변경 묶음의 한도도 검사한다. index 1은 이름만 조회하므로 복제 한도를 적용하지 않는다. 이외의 번호는 거부한다. 값은 기존 조회 7번으로 읽어 짝이 맞지 않는 UTF-16도 보존한다. 14번은 요청한 수만큼 연속 번호를 할당할 수 있는지 확인하고 첫 후보를 돌려준다. 세 조회는 번호나 문서를 바꾸지 않는다.

모바일은 [기존 묶음](../../crates/spinon-runtime/src/host/document/batch.rs) 한 번으로 생성과 연결을 요청한다. 노드 생성 한 건, 속성마다 한 건, 자손 연결마다 한 건이다. 최대 256건과 이름공간·이름·값 합계 1,048,576 UTF-16 단위, 대기 중인 번호를 포함한 할당 한도와 문서 한도를 적용한다. 초과 시 QuotaExceededError다. 속성이 없으면 자손을 포함해 최대 128노드가 한 번에 들어간다.

루트 객체 등록이 충돌하거나 변경이 거부되면 InvalidStateError 등 기존 예외가 발생한다. 등록에 성공한 사본만 실패 시 해제한다. 거부된 묶음이 이미 소비한 번호는 다시 쓰지 않는다. 자손 객체는 처음 조회할 때 만들고 [기존 수명 규칙](0021-s03-dom-node-lifecycle.md)을 적용한다.

## 속성 목록

0.1.0-draft · J10, J11 · [구현 전 기준](../../plan/j10-attribute-order.md) · [실행 기록](evidence/j10-attribute-order-2026-12-29/README.md)

```js
const item = document.createElement('p')
item.setAttribute('title', '제목')
item.className = 'note'
item.toggleAttribute('data-open', true)
const names = item.getAttributeNames() // ['title', 'class', 'data-open']
item.toggleAttribute('title') // false
item.hasAttributes() // true
```

- getAttributeNames는 호출 시점의 속성 이름을 순서대로 담은 새 배열을 돌려준다. 배열을 바꿔도 요소는 그대로다. hasAttributes는 속성이 하나 이상인지 확인한다. 둘 다 모바일에서는 13번 조회의 이름 전체를 읽는다. 이름공간이 있는 속성과 HTML 밖의 요소는 NotSupportedError로 거부한다.
- [코어의 요소](../../crates/spinon-core/src/document/types.rs)는 기존 키 순서의 맵과 별도로 등록한 이름 순서를 보관한다. 값만 바꾸면 자리가 유지되고 삭제한 이름을 다시 추가하면 끝으로 간다. 삭제 시 순서 목록을 한 번 훑는다. 실패한 묶음에서는 값과 순서가 모두 복구된다. 복제할 때 순서를 유지하며 동등성을 비교할 때는 속성의 순서를 무시한다.
- toggleAttribute(name, force)는 실행 후 속성이 있는지를 반환한다. force를 생략하거나 undefined를 주면 반전한다. 그 외에는 불리언으로 변환한다. 새로 추가하면 빈 문자열을 넣고 이미 원하는 상태라면 기존 값을 유지하며 쓰기를 요청하지 않는다. 이름을 문자열로 바꾸는 동안 요소가 변경될 수 있어 변환 뒤의 상태를 읽는다.
- 이름은 아래의 일반 속성 규칙을 따른다. 작성자의 권한과 문서 한도는 유지한다.

## HTML 속성 이름

[문자별 수집 결과](evidence/j10-attribute-names-2026-12-30/README.md) · [모바일 구현](../../native/v8/src/spinon_dom_facade.inc)

```js
const title = document.createElement('p')
title.setAttribute('분류-Key', '책')
title.getAttribute('분류-KEY')         // '책'
title.getAttributeNS(null, '분류-Key') // null
title.getAttributeNames()             // ['분류-key']
title.removeAttribute('빈 이름')       // 해당 속성이 없어 그대로 둔다
```

- 일반 속성 메서드는 ASCII 대문자만 소문자로 바꾼다. 한글, 숫자로 시작하는 이름, 콜론, 기호, 수직 탭과 줄바꿈 없는 공백도 쓸 수 있다. 유니코드 정규화는 하지 않는다. 프레임워크의 속성 작성 조건은 [별도](0158-dom-dataset.md)다.
- setAttribute와 toggleAttribute는 빈 이름, NUL, HTML 공백(탭·LF·FF·CR·U+0020), `/`, `=`, `>`를 포함한 이름을 InvalidCharacterError로 거부한다. 모바일에서는 UTF-16 코드 단위 1,024개 초과와 짝이 없는 대리 문자도 같은 오류로 거부한다.
- getAttribute, hasAttribute, removeAttribute는 이름 생성 문법을 검사하지 않는다. 일치하는 속성이 없으면 각각 null, false, undefined를 반환한다. 삭제할 속성이 없으면 쓰기를 요청하지 않는다.
- 수신자와 필수 인수 개수를 확인한 뒤 이름과 값을 차례로 문자열로 변환한다. setAttribute는 그 뒤에 이름 문법을 검사한다. 잘못된 수신자, 인수 누락, 문자열로 변환할 수 없는 Symbol은 TypeError다. 사용자 정의 변환 중의 변경은 유지되며 변환에서 던진 오류는 그대로 전달된다.

## 이름공간으로 속성 조회와 제거

0.1.0-draft · [비교 기준](../../plan/j10-attribute-namespace.md) · [내부 V8 구현](../../native/v8/src/spinon_dom_attribute_namespace.inc)

HTML 요소의 이름공간과 일반 속성의 이름공간은 다르다. 웹은 브라우저의 구현을 사용한다. 모바일 문서 앱은 현재 이름공간 없이 저장한 속성에 다음 동작을 제공한다.

```js
const item = document.createElement("li")
item.setAttribute("TITLE", "설정")
item.getAttributeNS(null, "title") // "설정"
item.hasAttributeNS(null, "TITLE") // false
item.removeAttributeNS("", "title")
item.hasAttribute("title") // false
```

- 두 인수가 필요하다. 이름공간에 null, undefined 또는 빈 문자열을 전달하면 이름공간이 없는 속성을 찾는다. 그 외의 이름공간은 일치하지 않는다. 별표에는 와일드카드 의미가 없다. 로컬 이름은 문자열로 변환해 저장한 철자와 그대로 비교하며 콜론을 기준으로 나누지 않는다.
- getAttributeNS는 없으면 null, 있으면 값이 비어 있어도 문자열을 반환한다. hasAttributeNS는 존재 여부를 불리언으로 반환한다. removeAttributeNS는 일치할 때만 기존 작성 권한을 확인하는 변경을 요청한다. 성공하거나 맞는 이름이 없으면 undefined를 반환한다. 변경을 거부한 호스트의 오류는 호출자에게 전달한다.
- 수신자와 인자 개수를 먼저 확인한 뒤 두 인수를 앞에서부터 변환한다. 이름공간이 달라도 로컬 이름을 변환한다. 잘못된 수신자와 필수 인수 누락, Symbol은 TypeError다. 변환 중의 예외는 그대로 전달한다. 변환이 끝난 시점의 상태를 읽는다.
- [모바일 속성 조회](../../crates/spinon-runtime/src/host/document/query.rs)는 UTF-16 코드 단위 1,024개까지 이름을 받는다. 그보다 긴 이름, 빈 이름, 짝이 맞지 않는 UTF-16, HTML 공백이나 널 문자가 있는 이름은 현재 호스트에서 일치하지 않는다. 다른 이름공간을 가진 속성의 작성과 setAttributeNS는 포함하지 않는다.

## 같은 문서의 복사와 분리

[문서 메서드](../../native/v8/src/spinon_dom_facade.inc)는 모바일의 현재 문서가 만든 Element와 Text를 받는다. 웹은 브라우저가 제공하는 문서에서 실행한다. [비교 기준](../../plan/j10-document-nodes.md)은 Chrome 159 표준 모드다.

- document.importNode(node)는 속성을 포함하는 분리된 사본을 반환한다. 두 번째 인수를 생략하거나 undefined를 주면 자손을 복사하지 않는다. 불리언 true를 주면 자손도 복사한다. 문자열·숫자·심벌은 불리언으로 변환한다. null은 빈 옵션 사전으로 읽어 자손도 복사한다.
- 객체와 함수를 받으면 customElementRegistry와 selfOnly 순으로 읽는다. 모바일은 사용자 정의 요소 레지스트리가 없어 customElementRegistry가 undefined 이외의 값이면 TypeError다. selfOnly를 불리언으로 변환해 참일 때만 자손을 제외한다. 이 옵션은 cloneNode의 두 번째 호출 형태로 제공하지 않는다. 복사 연산과 등록은 기존 cloneNode와 같은 한도와 실패 처리를 사용한다.
- document.adoptNode(node)는 기존 노드를 반환한다. 부모가 있으면 현재 문서의 연결만 끊고 이미 분리됐으면 변경 요청을 보내지 않는다. 같은 문서 소유와 자손·리스너·사용자가 추가한 프로퍼티를 유지한다. 원래 부모의 라이브 자식 목록과 형제 관계에는 즉시 반영한다.
- 현재 문서 자체를 넘기면 NotSupportedError다. 잘못된 수신자, 인수 생략과 등록되지 않은 객체는 TypeError다. 등록된 노드인지 확인한 다음 옵션을 읽는다. 옵션 접근자에서 생긴 변경은 복사 시 반영하며 예외는 호출자에게 전달한다. 다른 세션·문서와 사용자 정의 요소, 여러 소유자 사이의 이동은 지원 범위 밖이다.
