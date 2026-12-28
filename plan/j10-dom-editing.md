# J10 · 자식 교체와 텍스트 분할·병합

## 구현 전 기준

[기존 DOM 비교기](../packages/cli/scripts/check-dom.mjs)에서 동일한 JS를 독립 Chrome 159 표준 모드 문서와 앱에 전달한다. React 19.2.8, Vite와 Rspack 프로덕션 빌드, Android API 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator에서 초기 표시와 두 번의 실제 버튼 입력을 확인한다. 기준과 다른 첫 상태를 보관한다.

- replaceChild는 자식 한 개를 새 노드로 바꾸고 이전 자식을 반환한다. 같은 노드, 앞·뒤 형제 이동, 다음 형제와 교환하는 경우, 다른 부모, 기존 자손을 부모로 끌어올리기, 텍스트·요소 사이 교체를 비교한다. 실시간 목록, 부모·형제와 반환 객체 동일성을 검사한다. 자기 조상·문서 삽입, 자식 불일치, Text 부모, 인수와 수신자 오류의 우선순위를 확인한다.
- Text의 length·wholeText, splitText와 Node의 normalize를 확인한다. UTF-16 단위로 이모지 중간을 자르고 다시 합치기, 0·끝·범위 밖·음수·정수 변환과 변환 중 값 변경, 고립된 텍스트 분할, 분리 상태의 부모와 비어 있는 노드, 요소 경계와 중첩, 재실행을 구분한다. 합쳐진 구간의 맨 앞 비어 있지 않은 객체는 유지하고 분리된 텍스트의 data는 그대로다.
- 실시간 목록을 다시 만들지 않는다. 하나의 DOM 호출에서 여러 변경이 필요할 때 [HostDocument](../spec/internal/0003-shared-host-contract.md)의 한 변경 묶음을 쓴다. 사용자 인수 변환은 검증 전에 끝낸다. 새 ID는 오류가 판정된 뒤에는 예약하지 않는다. 문자열·연산 수 한도와 실패 시 상태·wrapper 복구는 별도 Bun 모의 호스트에서 검사한다.

## 부분 문자열 변경 추가 대조

분할·병합 24행 비교 다음에는 CharacterData의 data·length·substringData·insertData·appendData·deleteData·replaceData를 Text에 연결한다. 기존 data의 잘못된 수신자 검사를 CharacterData.prototype에서 실행한다. Text의 상속 관계와 직접 생성 거부, 빠진 인수, 변환 순서, 끝을 넘는 삭제 수, 음수·BigInt·Symbol, 문자열 변환 중 원본 변경과 예외, UTF-16 단위 편집, null 문자열과 null 대입을 Chrome에서 먼저 구별한다. 호스트 변경은 한 건으로 제출하고 문자열 한도를 넘으면 제출하지 않는다. Comment·ProcessingInstruction은 만들지 않는다.

## 계획 검토

공개 프로퍼티를 덮어쓰거나 인수 변환 중 부모·형제가 바뀔 수 있다. 검증된 노드 ID에서 현재 문서를 읽는다. 형제를 먼저 잘못 떼서 순서가 달라지는 경우, 공백 텍스트를 빈 문자열로 간주하는 경우, JS 재귀 한계와 매 쌍의 문자열 복사를 피한다. 조상과 자손이 함께 바뀔 때 부분 결과를 게시하지 않는다. 문서 루트는 기존 앱 전용 제한을 따른다. 일반 브라우저 Document, DocumentFragment, Range, MutationObserver, 다중 문서, 편집 가능한 HTML 전체와 실기기는 대상 밖이다.
