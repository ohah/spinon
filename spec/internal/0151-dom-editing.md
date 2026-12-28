# 0151 · 자식 교체, 텍스트 분할과 병합

2026-12-29 · `0.1.0-draft` · J10 일부 · [계획](../../plan/j10-dom-editing.md) · [실행 기록](evidence/j10-dom-editing-2026-12-29/README.md)

웹은 브라우저 DOM을 쓴다. Android와 iOS의 [V8 문서](../../native/v8/src/spinon_dom_facade.inc)는 앱 소유의 Element와 Text를 다룬다. [기존 문서](0020-s03-dom-facade.md)의 최상위 요소 제한과 [HostDocument의 소유권](0003-shared-host-contract.md)을 유지한다. 프레임워크가 관리하는 요소를 앱에서 임의로 교체할 수 있다는 뜻은 아니다.

```js
const line = document.createElement('p')
const first = line.appendChild(document.createTextNode('서울역'))
const end = first.splitText(2)
end.replaceData(0, 1, '시')
console.log(first.wholeText) // 서울시
line.normalize()
console.log(first.data, end.parentNode) // 서울시, null
const old = line.replaceChild(document.createTextNode('부산'), first)
console.log(old === first, line.textContent) // true, 부산
```

## 자식 교체와 정리

- [replaceChild와 normalize](../../native/v8/src/spinon_dom_editing.inc)는 자식의 외부 ID로 한 번의 변경 묶음을 만든다. replaceChild(newNode, oldNode)는 새 자식을 이전 자식 자리에 옮기고 이전 자식을 반환한다. 같은 객체면 그대로 반환한다. 다른 부모에 있거나 이전 자식의 자손이던 노드도 기존 객체를 유지한다. Text에 자식을 넣거나 자기 조상을 옮기면 HierarchyRequestError다. 이전 자식이 직접 자식이 아니면 NotFoundError다. Document 삽입과 앱 문서 바로 아래의 Text는 허용하지 않는다.
- normalize()는 자손에서 빈 Text를 제거하고 연속한 Text를 첫 번째 비어 있지 않은 객체로 합친다. 공백은 빈 값과 구별한다. 요소 경계는 넘지 않는다. 합친 뒤 분리된 객체의 data와 앱이 가진 참조는 유지된다. Text 자체에 호출하면 바꾸지 않는다. 재귀 대신 방문할 부모의 ID를 보관한다.
- 모바일에서 작업은 한 묶음에 최대 256건, 이때 쓰는 문자열 합계는 UTF-16 코드 단위 1,048,576개까지다. 예를 들어 내용이 있는 Text 256개를 연속해서 합치는 데는 제거 255건과 값 변경 1건이 필요하다. 초과하면 QuotaExceededError로 거절한다. 여러 번 나눠 게시하지 않는다. 이미 같은 상태라 병합이나 제거가 필요 없으면 변경을 보내지 않는다.

## 문자열

- [CharacterData](../../native/v8/src/spinon_dom_characters.inc)는 Node를 상속하고 Text가 이를 상속한다. 직접 생성은 제공하지 않는다. document.createTextNode를 사용한다. data와 length, substringData(offset, count), insertData(offset, data), appendData(data), deleteData(offset, count), replaceData(offset, count, data)를 제공한다. data에 null을 대입하면 빈 값이 된다. 메서드에 전달한 null은 문자열로 변환한다.
- Text.wholeText는 양쪽으로 연속한 Text의 값을 읽기만 한다. 부모가 없으면 자신의 값이다. 모바일 조회 한도는 UTF-16 코드 단위 16,777,216개다. splitText(offset)은 기존 Text에 앞부분을 남기고 뒤에 새 Text를 삽입해 반환한다. 오프셋이 0이거나 끝이어도 빈 Text가 생길 수 있다. 원래 부모가 없으면 두 객체 모두 분리 상태다. 묶음이 거절되면 새 객체의 등록을 취소한다.
- 위치와 개수는 UTF-16 기준이며 부호 없는 32비트 정수로 변환한다. 잘못된 수신자, 빠진 필수 인수, 숫자 변환에 BigInt나 Symbol을 쓰면 TypeError다. 인수 변환 뒤 위치가 길이보다 크면 IndexSizeError다. 개수는 남은 길이까지만 적용한다. 인수 변환 중 앱이 한 변경은 유지된다. 문자열 편집은 최종 길이를 검사해 한 번만 요청한다.
- [객체 수명](0021-s03-dom-node-lifecycle.md)은 기존 약한 참조 규칙을 적용한다. Comment, CDATASection, Range, MutationObserver, 여러 문서 사이 이동, 모든 Web IDL 속성 서술자와 실제 화면의 편집기 동기화는 이 범위에 포함하지 않는다.
