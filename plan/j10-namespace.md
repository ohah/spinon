# J10 · 이름공간과 로컬 이름으로 요소 찾기

2026-12-29 · 0.1.0-draft · [DOM 기준](https://dom.spec.whatwg.org/#concept-getelementsbytagnamens) · [라이브 목록](../spec/internal/0137-dom-collections.md)

## 기준과 입력

첫 릴리스 HTML 요소를 포함하는 트리에서 Element.namespaceURI, prefix, localName과 Document 및 Element의 getElementsByTagNameNS를 대조한다. 같은 HTML 태그라도 로컬 이름을 검색할 때는 대소문자를 구별한다. 고정 Chrome 159에서 DIV로 만든 요소의 namespaceURI는 http://www.w3.org/1999/xhtml, prefix는 null, localName은 div였다. sPaN으로 만든 자손은 별표와 span에 일치하고 SPAN에는 일치하지 않았다. null·undefined·빈 이름공간은 같은 목록을 돌려줬고 문자열 null은 별개였다.

## 통과 기준과 위험

- HTML 이름공간을 상수로 돌려주면 호스트가 유지하는 다른 종류의 노드도 잘못 분류한다. 호스트에서 저장한 이름을 읽는다. 외부 이름공간과 혼합 대소문자는 Rust 조회 및 모의 트리에서 따로 확인한다. 이 작업은 외부 요소의 생성·그리기, 이름공간 속성 API를 열지 않는다.
- 인자 개수와 순서, 누락과 undefined, Symbol, 수신 객체 오류, 별표, 대소문자, null 정규화, 캐시 키 충돌과 다른 검색의 간섭을 검사한다. 목록의 동일성은 브라우저에서 관찰한 범위만 비교한다.
- 자기 자신 제외, 텍스트 제외, 자손 순서, 중첩과 이동, 분리, 복제와 다음 작업까지의 갱신을 독립 Chrome에서 먼저 수집한다. 한 문서에 깊은 입력을 만들 때 스택과 불필요한 래퍼 생성도 확인한다.
- 같은 입력을 Vite와 Rspack의 웹, Android AVD와 iOS Simulator에서 두 번 실행해 기준과 비교한다. 입력과 결과 수정, 누락과 검사 이름 중복이 검출되는지 검사한다. 옛 기록을 현재 앱 실행으로 간주하지 않는다.
