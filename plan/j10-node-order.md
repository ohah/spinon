# J10 · 노드 위치와 DOM 예외의 상수

## 구현 전 비교

- [Web IDL 예외 코드](https://webidl.spec.whatwg.org/#idl-DOMException), [노드 순서 설명](https://developer.mozilla.org/en-US/docs/Web/API/Node/compareDocumentPosition), [DOM Node](https://dom.spec.whatwg.org/#interface-node)와 별도 Chrome 159 문서의 관찰값을 사용한다. Node 24.20.0에서 Vite 8.3.1과 Rspack 2.2.7의 React 19.2.8 문서 앱을 빌드하고 Chrome, Android API 37 AVD, iOS 26.2 Simulator에서 실제 버튼을 두 번씩 누른다. 첫 비교는 수정 전 모바일 앱에서도 시도한다.
- Node의 종류 12개와 위치 비트 6개, DOMException 상수 25개를 생성자와 prototype 양쪽에서 읽어 값과 서술자를 비교한다. 상수 목록에만 남은 이름, 대소문자, 알 수 없는 이름, 기본 생성, 실제 선택자·잘못된 연결·속성 오류와 취소 신호를 포함한다. code는 읽기 전용이며 이름을 가려도 생성 때의 이름을 따라야 한다.
- Document·Element·Text에서 getRootNode, compareDocumentPosition을 확인한다. 같은 노드는 0, 부모와 자식은 20과 10, 앞뒤 형제는 4와 2다. 서로 다른 분리 트리는 순서 방향이 구현에 따라 다르므로 35 또는 37, 반대 방향과 반복 안정성을 비교한다. 동일 트리의 분기·이동·재연결·다음 작업을 거친 뒤에도 현재 구조를 사용한다.
- 비교 앱은 각 행을 Chrome 결과와 모두 대조한 후에만 일치 개수를 표시한다. 기존 문서 수명 검사도 유지한다.

## 계획 검토

호출 대상과 인수의 내부 슬롯을 검사하고 앱이 가린 메서드를 호출하지 않는다. getRootNode의 옵션 getter에서 발생한 변경과 오류를 보존한다. 깊은 트리는 재귀하지 않고, 분리 트리에 임의의 순서를 줄 때 별도의 강한 참조를 보관하지 않는다. 항목을 결정하는 연결·조상 조회에서 새 예약 ID를 쓰지 않는다. 표준 Document 자식 제약, ShadowRoot·Attr wrapper, 메시지의 동일성, 다중 Owner와 물리 기기 성능은 판정하지 않는다.
