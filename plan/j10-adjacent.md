# J10 · 요소 안팎의 상대 위치 삽입

2026-12-29 · 0.1.0-draft · [기존 삽입과 교체](../spec/internal/0156-dom-children.md)

## 구현 전 비교 기준

모바일 Element에 insertAdjacentElement와 insertAdjacentText가 없다. 기존 [여러 자식 편집](../native/v8/src/spinon_dom_children.inc)의 한 번 변경을 사용해 위치를 지정한다. HTML 문자열 파싱과 insertAdjacentHTML은 별도다. 이름이 같은 사용자의 메서드, 속성과 직접 만든 가짜 노드에 의존하지 않는다.

- 기준은 표준 모드 Chrome 159의 독립 문서다. 먼저 [입력](../packages/cli/scripts/dom/adjacent.js)의 반환값과 순서, 예외 종류와 트리 상태를 수집한다. macOS ARM64, Node 24.20.0, Bun 1.4.2, Vite 8.3.1과 Rspack 2.2.7의 프로덕션 React 앱을 Chrome, Android 17 API 37.1 ARM64 AVD, iOS 26.2 iPhone 17 Pro Simulator에서 두 번씩 실행한다. 분리한 요소와 본문 노드만 편집하고 프레임워크가 소유하는 자식은 건드리지 않는다.
- 네 위치에 대해 대소문자, 부모 유무, 형제와 자식의 경계, 같은 객체를 앞뒤로 옮기는 경우, 자기 자신, 다른 부모의 노드 이동, 빈 문자열과 인접한 Text의 분리, 문자열로 변환하는 노드를 확인한다. 이름이 틀린 위치와 순환, 인수 누락, Symbol·잘못된 수신자·인수형, 변환 중 재진입과 예외의 순서를 비교한다. 오류 뒤 상태와 다음 작업에서의 동일성을 확인한다.
- 모바일에서 문서 바로 아래 Text와 두 번째 루트, 기존 일괄 변경 한도 초과는 허용하지 않는다. 원본 상태를 유지하는지 모의 HostDocument에서도 확인한다. 분리된 바깥 위치에 삽입할 수 없을 때는 후보를 원래 부모에서 분리하지 않는다. 접근 가능한 요소와 한 문서의 범위만 검증한다.
