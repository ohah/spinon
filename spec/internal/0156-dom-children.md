# 0156 · 여러 자식과 문자열의 일괄 편집

2026-12-29 · `0.1.0-draft` · J10 일부 · [비교 계획](../../plan/j10-child-methods.md) · [실행 기록](evidence/j10-children-2026-12-29/README.md)

웹 앱은 브라우저 DOM을 쓴다. 모바일의 [앱 문서](0020-s03-dom-facade.md)는 HTMLDocument 인스턴스이며 Document를 상속한다. 두 생성자와 프로토타입을 조회할 수 있다. 별도 문서를 만드는 new Document()와 new HTMLDocument()는 TypeError다. 현재 연결된 앱 루트를 직접 바꾸면 프레임워크의 변경 권한과 충돌할 수 있다.

```js
const line = document.createElement('p')
const stop = document.createElement('span')
line.append('출발', stop)
stop.before(' → ')
stop.append('서울역')
stop.after(' 도착')
console.log(line.textContent) // 출발 → 서울역 도착
stop.replaceWith('부산역')
line.replaceChildren() // 모든 자식 제거
```

## [편집 동작](../../native/v8/src/spinon_dom_children.inc)

- Element와 Document의 append, prepend, replaceChildren은 각각 맨 뒤, 맨 앞, 기존 자식 전체 자리에 인수를 넣는다. 모바일 문서에는 루트 요소가 하나까지 들어간다. 이미 루트가 있으면 새 요소 하나로 document.replaceChildren을 호출해도 HierarchyRequestError다. 문서에서 Text를 자식으로 쓸 수 없다.
- Element와 CharacterData의 before, after, replaceWith는 자신을 기준으로 앞, 뒤, 원래 위치에 인수를 넣는다. remove는 자신을 분리하며 추가 인수는 무시한다. 부모가 없으면 인수 변환 뒤에 종료한다. 반환값은 모두 undefined다.
- 노드는 기존 객체와 리스너를 유지한 채 이동한다. 같은 객체가 여러 번 나오면 마지막 위치만 유지한다. 다른 값은 각각 문자열로 변환해 새 Text로 넣는다. 빈 문자열도 한 노드다. 인수가 없으면 두 교체 메서드는 해당 대상을 제거하며 앞뒤에 넣는 메서드는 변경 없이 끝난다.
- 올바르지 않은 수신자나 Symbol의 문자열 변환은 TypeError다. 변환 과정의 예외가 호출자에게 전달된다. 변환 중 사용자가 수행한 변경은 그대로 남는다. 순환과 문서 노드 삽입은 HierarchyRequestError다.

## 동기 처리와 한계

입력 변환 후 현재 부모와 형제를 확인한다. 이동하지 않는 형제를 기준점으로 정하고, [복제와 같은 번호 조회](0154-dom-copy.md)로 새 Text의 연속 번호를 정한다. 생성과 연결은 각각 한 건, 재사용하는 노드 이동과 기존 자식 제거는 각각 한 건이다. [문서 변경](0003-shared-host-contract.md) 한 번에 최대 256건, 새 문자열 합계 1,048,576 UTF-16 단위를 허용한다. 이를 넘으면 QuotaExceededError다. 완성된 변경이 거부되면 트리와 변경 번호를 유지한다. 이미 소비한 노드 번호의 재사용은 보장하지 않는다.

모바일은 순환을 먼저 검사한다. 여러 노드를 임시 DocumentFragment로 옮긴 다음 잘못된 삽입을 거부해 원본에서 일부 노드가 떨어질 수 있는 브라우저와 차이가 있다. 문서 간 입양, DocumentType, DocumentFragment, 관찰자 레코드, 별도 문서와 일반 HTML 파싱은 여기서 제공하지 않는다.

## 요소 안팎에 삽입

2026-12-29 · 0.1.0-draft · [계획](../../plan/j10-adjacent.md) · [Chrome과 두 모바일의 비교](evidence/j10-adjacent-2026-12-29/README.md)

```js
const box = document.createElement('div')
const note = document.createElement('p')
box.insertAdjacentElement('beforeend', note)
note.insertAdjacentText('afterbegin', '<안내>')
note.insertAdjacentText('afterend', '끝')
console.log(box.textContent) // <안내>끝
```

- Element.insertAdjacentElement는 기존 요소를 이동하고 해당 요소를 반환한다. Element.insertAdjacentText는 두 번째 인수를 문자열로 바꿔 독립된 Text로 삽입하고 undefined를 반환한다. 빈 문자열도 노드 하나를 만든다. Text 객체를 문자열 인수로 전달하면 기본 문자열은 `[object Text]`다. 마크업을 파싱하지 않는다.
- 위치는 앞 형제 beforebegin, 첫 자식 afterbegin, 마지막 자식 beforeend, 뒤 형제 afterend다. ASCII 대소문자를 구별하지 않는다. 앞뒤 공백은 허용하지 않는다. 부모가 없으면 바깥에 대한 삽입은 생략하며 요소를 받는 메서드는 null을 반환한다.
- 인수가 부족하거나 수신자 또는 요소 종류가 잘못됐거나 Symbol을 문자열로 바꾸면 TypeError다. 위치와 두 번째 인수의 변환을 순서대로 마친 다음 위치를 검사한다. 다른 위치는 SyntaxError인 DOMException이다. 순환, 문서 루트와 변경 묶음 한도는 위와 같다. 기존 요소 연결과 새 텍스트 생성은 각각 한 건과 두 건이다. 분리된 바깥에 텍스트를 넣지 못하는 경우 모바일에서는 노드 번호를 소비하지 않는다.
