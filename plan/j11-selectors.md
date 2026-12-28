# J11 · Stylo를 통한 앱 문서 검색

2026-12-28 · 0.1.0-draft · [DOM 검색](https://dom.spec.whatwg.org/#scope-match-a-selectors-string) · [기존 자식 목록](j11-dom-collections.md)

- 웹은 Chrome 159, 모바일은 Android 17 API 37 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator에서 비교한다. Node 24.20.0, Vite 8.3.1·Rspack 2.2.7, React 19.2.8 프로덕션 번들을 사용한다. 같은 검사 함수를 빈 페이지에서 먼저 실행해 이름·값·오류·순서를 기록한다. 두 번들러의 세 환경에서 두 번씩 입력해 모든 행이 같아야 한다.
- Document와 Element의 querySelector·querySelectorAll, Element의 matches·closest를 비교한다. 문서에서 접근하는 실제 앱 루트와 분리된 혼합 하위 트리에서 자손·자식·형제·속성·선택자 목록, 중복 제거와 문서 순서, :scope와 :root, :is·:not·위치, 이스케이프, 조상 범위와 자신 포함 여부를 검사한다. 입력 변환 중 변경, 잘못된 인수·선택자·수신자, 정적 목록과 live 목록의 차이, 분리한 노드를 다음 작업에서 다시 읽는 경우를 포함한다.
- 모바일에서는 새 JS 선택자 문법을 만들지 않고 기존 Stylo 0.22의 DOM용 파서와 selector matching을 사용한다. 연결 상태를 요구하는 기존 스타일 계산 생성자는 분리된 입력을 계속 거부해야 한다. 조회용 스냅샷은 해당 요소가 속한 트리의 조상과 형제를 보되 분리된 최상위 요소는 :root가 아니다. 조회로 스타일 적용·변경 커밋·노드 예약이 발생하지 않아야 한다.
- 빈 문서도 문법을 먼저 검증한다. 잘못된 선택자는 SyntaxError다. 기존 FFI 이름 길이 한도 1,024 UTF-16 단위 및 중첩 상한을 호출 전에 검사하고 QuotaExceededError로 구분한다. Rust에서 결과 버퍼 크기와 반환 순서, 오류 후 재실행을 검증한다. 전체 CSS 적합성, 일반 브라우저의 문서 모델, 실제 기기와 성능은 범위 밖이다.

## 구현 전 기준 보정

초기 about:blank의 document.compatMode는 BackCompat였고 .ITEM이 소문자 item을 선택했다. 실제 웹 번들의 표준 모드에서는 고르지 않았다. 첫 실패를 보존하고 기준 페이지에 doctype을 추가해 CSS1Compat를 확인한 뒤 같은 입력을 다시 수집한다. 이전 세 검사의 저장된 기준값도 표준 모드에서 재수집해 대조한다.
