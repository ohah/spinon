# J10 · 문자열과 노드를 함께 넣는 자식 편집

## 사전 비교

[웹 범위](../spec/0007-dom-compatibility.md)와 [WHATWG DOM의 ParentNode·ChildNode](https://dom.spec.whatwg.org/#interface-parentnode)를 기준으로 한다. Chrome 159에서 만든 별도 트리와 V8의 Element, Text, 단일 앱 Document를 사용한다. append, prepend, replaceChildren, before, after, replaceWith, remove가 대상이다. DocumentType, DocumentFragment, 다른 문서 입양, MutationObserver의 레코드 분해는 별도다.

- 빈 인수, 여러 종류의 문자열, 비어 있는 Text, 숫자, null, undefined, 기호, 변환 중 구조를 바꾸거나 예외가 발생하는 객체를 넣는다. 각 변환은 한 번만 순서대로 한다. 변환이 끝난 뒤의 부모를 사용한다.
- 맨 앞과 끝, 기준 형제도 함께 이동하는 경우, 자기 자신과 중복 인수, 부모와 자손이 한 목록에 있는 경우, 다른 부모와 분리된 노드를 포함한다. 참조, 부모, 형제 순서, Text 경계, 실시간 목록과 이미 만들어진 정적 목록, 반환값, 예외 이름, 다음 작업 때 객체와 리스너 보존을 확인한다. 공개 멤버를 가려도 문서 관계는 달라지지 않아야 한다.
- macOS ARM64, Node 24.20.0, Vite 8.3.1과 Rspack 2.2.7 프로덕션 앱으로 실행한다. 별도 HeadlessChrome 159 기준과 웹, Android 17 API 37.1 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator의 실제 버튼 입력을 각각 두 번 비교한다. 한 행이라도 다르면 실패다. 기존 복제·자식 교체와의 회귀도 확인한다.
- 모바일은 수명과 크기를 제한한다. 변경 최대 256건과 새 문자열 총 1,048,576 UTF-16 단위의 경계 안팎, 문서 루트 수, 순환, 이전 트리와 번호 보존을 별도 V8 검사에서 확인한다. 인수 변환 자체의 부작용은 유지한다. 잘못된 삽입의 중간 단계에서 외부 노드를 먼저 떼지 않고 한 변경 묶음으로 검증한다. 이 의도적인 차이를 별도로 기록한다.

## 경계 검토

기준점으로 사용할 형제가 인수에 들어 있으면 그 형제도 이동한다. 입력에 속하지 않은 이웃을 미리 정하고 중복은 마지막 위치만 남긴다. 자식 교체 시 제거할 노드와 재사용할 노드를 분리하고, 입력이 빈 경우에 삭제만 남는 호출과 무동작 호출을 구별한다. 미리 예약한 번호가 실패 뒤에 남거나 임시 객체가 캐시에 남지 않게 한다. 공개 지원 및 다른 DOM 종류는 이 비교로 판정하지 않는다.

## 첫 모바일 차이와 추가 판정

수신자 검사 중 Document.prototype을 조회하자 Android에서 ReferenceError가 발생했다. 기존에 만든 문서의 생성자를 Document 전역으로도 조회할 수 있게 한다. Chrome과 같이 document instanceof Document가 참이고, Document.prototype.append를 일반 요소에 호출하면 TypeError가 발생해야 한다. 별도 문서를 만드는 new Document()는 기존 앱의 단일 문서 정책으로 여전히 TypeError다.

두 번째 실행에서 Chrome의 document.constructor는 HTMLDocument이고 모바일은 Document였다. 앱 문서는 HTML만 허용하므로 HTMLDocument가 Document를 상속하게 한다. 두 프로토타입의 직접 연결, 객체의 문자열 태그와 인스턴스, 잘못된 생성을 Chrome 159와 대조한다. 문서 파서나 추가 문서는 범위에 넣지 않는다.
