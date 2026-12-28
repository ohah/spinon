# J10·J11 · 속성 목록의 순서와 반영

2026-12-29 · 0.1.0-draft · [노드 복제](../spec/internal/0154-dom-copy.md) · [문서 수정](../spec/internal/0003-shared-host-contract.md)

## 구현 전 비교

[DOM의 Element](https://dom.spec.whatwg.org/#interface-element)와 macOS ARM64 HeadlessChrome 159 표준 모드를 기준으로 HTML 요소의 이름공간 없는 ASCII 속성을 비교한다. 현재 코어는 키 순으로 속성을 조회한다. title을 class보다 먼저 설정해도 복제 경로가 class부터 읽는 경우를 먼저 확인한다.

- 빈 목록, 새 배열 반환, 서로 다른 삽입 순서와 동등성, 값 변경 때 순서 보존, 삭제 후 재삽입, 같은 묶음에서 순서만 바꾼 경우와 실패한 변경의 복구를 분리한다. 복제 시 원본과 사본의 속성 순서는 같고 이후 편집은 독립이어야 한다. 기존 속성 맵과 스타일 조회의 정렬은 바꾸지 않는다.
- hasAttributes, getAttributeNames, toggleAttribute의 반환값과 순서, 대문자 정규화, 강제 추가·제거 및 생략과 undefined, 문자열 변환 중 문서 변경, 잘못된 수신자와 인수·이름, 쓰기 권한 거부와 기존 노드 유지, 256개 속성과 복제 한계를 나눠 확인한다. 복제할 때의 변경 묶음 한도가 단순 조회를 막아서는 안 된다.
- Node 24.20.0, Bun 1.4.2, React 19.2.8, Vite 8.3.1과 Rspack 2.2.7 프로덕션 문서 앱에서 웹·Android 17 API 37.1 ARM64 AVD·iPhone 17 Pro iOS 26.2 Simulator를 각각 두 번 실행한다. 문자열과 순서, 참조 비교와 예외 이름에 오차를 두지 않는다. HTML 구문 분석기의 원본 속성 순서, 이름공간 있는 속성과 전체 NamedNodeMap, 실기기 여부는 별개다.
