# J10 · 태그와 클래스로 찾는 라이브 요소 목록

2026-12-29 · 0.1.0-draft · [자식 컬렉션](../spec/internal/0137-dom-collections.md)

## 구현 전 비교

모바일에는 childNodes와 children, selector 기반 정적 조회가 있지만 getElementsByTagName과 getElementsByClassName은 없다. 표준 모드 Chrome 159에서 [독립 입력](../packages/cli/scripts/dom/descendants.js)을 먼저 실행한다. 이어 같은 기대값을 넣은 프로덕션 앱을 Vite 8.3.1·Rspack 2.2.7, 웹·Android 17 API 37.1 ARM64 AVD·iPhone 17 Pro iOS 26.2 Simulator에서 두 번씩 검사한다. macOS ARM64, Bun 1.4.2, Node 24.20.0을 사용한다.

- Document와 Element의 수신자 구분, 자신과 직계 자식·깊은 자손의 포함 범위, 텍스트 건너뛰기, 문서 순서, 별표와 대소문자, 클래스 토큰의 순서·중복·공백·빈 값, 숫자·기호·예약된 이름을 비교한다. 빠진 인수·잘못된 수신자와 Symbol은 예외이며 문자열 변환 중의 변경도 반영한다. 사용자가 바꾼 DOM 속성과 메서드에 의존하지 않는다.
- 새로 얻은 목록과 보관한 목록의 동일성, namedItem과 인덱스·열거, 동적 삽입·분리·재부착·재정렬·속성 변경, 분리된 루트와 다음 작업에서의 읽기를 대조한다. 기존 children과 정적 querySelectorAll이 함께 움직이지 않는지 검사한다.
- 깊은 트리에서 재귀 호출을 피한다. 목록은 기준 요소를 유지해야 하지만 검색을 위해 읽은 자손으로 래퍼를 대량 생성하거나 영구적으로 보관하지 않는다. 캐시에서 같은 검색어로 만든 새 목록을 이전 정리 작업이 지우지 않도록 한다. 모의 호스트의 등록 수·깊이 관찰을 실제 GC나 실기기 비용 측정으로 확대하지 않는다. 네임스페이스 검색과 HTML 이외 문서, quirks mode는 제외한다.
