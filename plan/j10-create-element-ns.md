# J10 · HTML 이름공간에서 요소 만들기

2026-12-29 · 0.1.0-draft · [DOM 후보](../spec/0007-dom-compatibility.md) · [기존 검색](../spec/internal/0137-dom-collections.md)

## 변경 전 기준

c6e6589b7에서 모바일은 document.createElement로 HTML 소문자 이름만 만들 수 있다. Rust의 저장 형식은 이름공간과 로컬 이름을 보존하고 접두사를 보존하지 않는다. [표준 이름 검사](https://dom.spec.whatwg.org/#validate-and-extract)와 [노드의 이름공간 조회](https://dom.spec.whatwg.org/#dom-node-lookupnamespaceuri)를 기준으로 Chrome 159의 표준 모드와 대조한다. [동일 입력](../packages/cli/scripts/dom/htmlns.js)을 쓴다.

- 별도 Chrome 문서에서 HTML 이름공간으로 만든 DiV는 localName이 DiV, nodeName이 DIV였다. div와 DiV를 인자로 호출한 일반 태그 검색과 matches 모두 이 노드를 찾지 않았다. 반면 같은 이름공간의 DiV 검색은 정확한 이름을 사용한다. 소문자 div와 섞은 목록, 형제 순서, 복제와 분리, 같은 이름의 일반 요소로 치환한 경우를 검사한다. 속성은 기존 HTML 규칙을 유지한다.
- 현재 모바일 태그 검색은 nodeName을 소문자로 바꾸며 저장한 이름을 잃는다. selectors 0.41.0의 matching.rs는 HTML에서 선택자의 이름을 소문자로 정한 후 has_local_name을 부른다. 저장한 이름을 다시 소문자로 바꾸지 않는다. 형제의 동일 유형 판정, 링크, slot과 body, style·link 요소에서 같은 문제가 생기는지 Rust 고정 입력으로 확인한다.
- 문서와 요소의 기본 이름공간, 텍스트의 연결과 분리, xml·xmlns 접두사, 일반 xmlns 속성, 빈 이름공간, 수신자·인수 누락, 기호, 사전 접근 순서·예외, 변환 중 부모 변경을 구별한다. 공개 프로퍼티를 덮어써도 내부 조회 결과를 유지해야 한다.
- 잘못된 한정 이름과 이름공간 조합은 Chrome의 예외 이름과 번호를 대조한다. 유효하지만 호스트가 표현할 수 없는 접두사, HTML 이외의 이름공간, 사용자 정의 요소, 짝이 맞지 않는 UTF-16과 저장할 수 없는 이름은 생성 요청 전에 거절한다. 실패한 커밋의 임시 wrapper는 해제한다. 접두사를 잘라내거나 다른 이름공간을 HTML로 바꾸지 않는다.
- 웹, 전용 Android AVD와 iOS Simulator에서 Vite·Rspack 앱을 빌드해 초기 상태와 두 차례의 탭을 확인한다. 기존 자손 검색·복제와 선택자 검사도 재실행한다. Node의 호스트 모형과 Rust 검사는 앱 실행과 따로 기록한다. 외부 요소의 생성·그리기, XML 문서, 사용자 정의 요소 레지스트리, 실기기 적합성을 이 관찰로 판정하지 않는다.
