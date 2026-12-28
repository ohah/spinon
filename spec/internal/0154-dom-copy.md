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
- 모바일 문서 자체를 복제하거나 HTML 이외의 이름공간, 이름공간이 있는 속성을 복사하려 하면 NotSupportedError다. 브라우저의 별도 Document, 특수한 폼 상태, 리소스 로딩 상태, 사용자 정의 요소, 템플릿, 섀도 트리와 속성 삽입 순서의 열거는 제공 범위 밖이다. 복제는 원본에 대한 쓰기 권한을 추가하지 않는다. 복제한 요소를 연결하는 시점에 기존 [변경 권한](0003-shared-host-contract.md)을 적용한다.

## 모바일 내부 조회와 변경

[문서 조회](../../crates/spinon-runtime/src/host/document/query/structure.rs) 12번은 두 양의 외부 번호를 받아 트리를 반복 순회해 비교한다. 13번은 요소의 로컬 이름과 속성 이름을 JSON 배열로 읽는다. 내부 키 순서를 적용한다. 값은 기존 조회 7번으로 읽어 짝이 맞지 않는 UTF-16도 보존한다. 14번은 요청한 수만큼 연속 번호를 할당할 수 있는지 확인하고 첫 후보를 돌려준다. 세 조회는 번호나 문서를 바꾸지 않는다.

모바일은 [기존 묶음](../../crates/spinon-runtime/src/host/document/batch.rs) 한 번으로 생성과 연결을 요청한다. 노드 생성 한 건, 속성마다 한 건, 자손 연결마다 한 건이다. 최대 256건과 이름공간·이름·값 합계 1,048,576 UTF-16 단위, 대기 중인 번호를 포함한 할당 한도와 문서 한도를 적용한다. 초과 시 QuotaExceededError다. 속성이 없으면 자손을 포함해 최대 128노드가 한 번에 들어간다.

루트 객체 등록이 충돌하거나 변경이 거부되면 InvalidStateError 등 기존 예외가 발생한다. 등록에 성공한 사본만 실패 시 해제한다. 거부된 묶음이 이미 소비한 번호는 다시 쓰지 않는다. 자손 객체는 처음 조회할 때 만들고 [기존 수명 규칙](0021-s03-dom-node-lifecycle.md)을 적용한다.
