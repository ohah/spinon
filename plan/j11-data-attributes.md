# J11·R01 · 사용자 데이터 속성

2026-12-29 · 0.1.0-draft · [속성 순서](j10-attribute-order.md) · [문서 어댑터](../spec/internal/0102-react-document.md)

## 구현 전 판정

[HTML의 사용자 데이터 속성](https://html.spec.whatwg.org/multipage/dom.html#dom-dataset)과 macOS ARM64 HeadlessChrome 159의 표준 문서를 기준으로 한다. 앱이 읽고 쓰는 값과 그 이름을 비교한다. 이름공간 없는 HTML 속성과 기존 ASCII 이름 범위에서만 확인한다.

- dataset과 DOMStringMap의 객체 수명, 표준 프로토타입, 나열 순서, 빈 이름·숫자·연속 하이픈·점과 밑줄·예약 프로퍼티 이름, 키 변환과 값의 DOMString 변환, 반사·삭제·재삽입과 복제, 사용자 정의 심벌과 설명자를 확인한다. 잘못된 키와 수신자, 문자열 변환 중 재진입이나 예외는 이전 속성 및 다른 요소를 변경하지 않아야 한다. 공개 메서드를 덮어써도 내부 속성 조회·쓰기는 유지한다.
- React, Vue, Svelte 문서 작성 시 소문자 data- 접두어와 비어 있지 않은 ASCII 사용자 이름을 가진 문자열만 받는다. null·undefined는 생략한다. 기존 내부 기능에 쓰는 data-spinon-으로 시작하는 이름은 일반 속성 경로에서 열지 않는다. 페이지·뒤로 가기·뷰포트·소스 추적 등 전용 기능의 기존 진단과 허용 조건이 유지되는지 검사한다. 프레임워크가 작성한 노드를 DOM으로 다시 쓰는 권한은 추가하지 않는다.
- Node 24.20.0, Bun 1.4.2, React 19.2.8, Vite 8.3.1 및 Rspack 2.2.7 프로덕션으로 Chrome과 Android 17 API 37.1 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator의 앱에서 같은 동작을 두 번 실행한다. DOM API와 실제 문서 렌더러를 나눠 관찰하고 추출한 문자열, 순서, 참조, 예외 이름을 정확히 비교한다. 프레임워크별 호스트 묶음 검사와 OS 실행, 브라우저의 모든 문자열 키와 전체 HTML 적합성은 구분한다.
