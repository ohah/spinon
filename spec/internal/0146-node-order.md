# 0146 · 노드 순서와 예외 번호

2026-12-28 · 0.1.0-draft · J10 일부 · [비교 계획](../../plan/j10-node-order.md) · [실행 기록](evidence/j10-node-order-2026-12-28/README.md)

웹은 브라우저 DOM을 사용한다. 모바일 [V8 문서](../../native/v8/src/spinon_dom_facade.inc)는 [상수와 순서 계산](../../native/v8/src/spinon_dom_order.inc)을 사용한다.

```js
const box = document.createElement('div')
const text = box.appendChild(document.createTextNode('첫째'))
console.log(text.getRootNode() === box) // true
console.log(box.compareDocumentPosition(text)) // 20
try { box.appendChild(box) } catch (e) {
  console.log(e.name, e.code === DOMException.HIERARCHY_REQUEST_ERR)
}
```

- Node의 종류 12개와 위치 비트 6개, DOMException의 상수 25개를 생성자와 prototype에 열거 가능한 읽기 전용 속성으로 둔다. 모든 종류의 노드를 만들 수 있다는 의미는 없다.
- 예외의 code는 생성 당시의 이름으로 계산하는 prototype getter다. 정확히 일치하는 22개 이름은 해당 상숫값이다. 이름이 빠진 2·6·16번과 목록 밖의 이름은 0이다. 취소, 사용자 시간, 난수 예외도 같은 getter를 사용한다. 잘못된 수신자는 TypeError다.
- getRootNode는 옵션의 composed를 읽은 후 현재 부모를 따라간다. 분리한 가지는 그 가지의 최상위 노드가 루트다. 단일 문서라 ShadowRoot 경계는 없다. null·undefined 이외의 원시값은 TypeError이며 앱 getter의 예외는 그대로 전파한다.
- compareDocumentPosition은 상대 노드가 앞이면 2, 뒤면 4다. 조상이면 8, 자손이면 16을 더한다. 자기 자신은 0이다. 서로 다른 트리에는 1과 32를 함께 더한다. 분리 트리 사이의 방향은 세션 안에서 각 루트 ID로 정하며 웹의 방향과 달라도 된다. 노드가 아닌 수신자나 인수와 인수 누락은 TypeError다.
- 공통 조상과 직계 자식 순서는 지금의 HostDocument에서 읽는다. 중간 노드의 JS 객체를 만들거나 별도 순서표를 보관하지 않는다. 경로 공간은 깊이에, 공통 부모의 탐색은 자식 수에 비례한다. 다른 문서, Attr 객체, Shadow DOM, 표준 Document의 자식 제한, 모든 오류의 문구와 실기기 비용은 범위 밖이다.
