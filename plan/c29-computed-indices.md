# C29 · 계산 스타일의 속성 이름과 번호

2026-12-29 · 0.1.0-draft · [제출 장면의 계산 스타일](../spec/internal/0142-layout-read.md)

## 구현 전 비교

[CSSOM](https://drafts.csswg.org/cssom/#the-cssstyledeclaration-interface)과 표준 모드 HeadlessChrome 159에서 getComputedStyle의 length, item, 번호 조회와 속성 서술자, 열거, 잘못된 수신자 및 쓰기 오류를 기록한다. CSSStyleDeclaration을 공유하는 인라인 선언도 함께 대조한다.

- Chrome의 전체 이름 목록과 스피논에서 이미 읽는 28개 속성의 교집합을 구한다. margin, padding, border-width, overflow는 축약형이므로 번호 목록에서 제외하고 직접 조회는 유지한다. 모바일 앱에서는 해당 요소에서 실제로 읽을 수 있는 longhand만 열거한다. 정렬은 Chrome 순서와 같아야 한다. 지원하지 않는 항목을 빈 값으로 채우지 않는다.
- 지원 목록과의 교집합만 비교한 값과 브라우저 전체 길이를 구별한다. 빈 요소, 연결하지 않은 요소, 범위 밖과 음수 번호, 숫자처럼 보이는 문자열, 생략한 인수와 Symbol, 변경·복원 뒤의 순서와 읽기 전용 계약을 구분한다. 인라인 선언과 계산 스타일의 객체 수명 및 변경 권한이 섞이지 않아야 한다. 현재 제출 장면을 못 읽으면 확정된 빈 목록으로 돌려주지 않는다.
- macOS ARM64, Node 24.20.0, React 19.2.8, Vite 8.3.1·Rspack 2.2.7 프로덕션 문서 앱을 웹과 Android 17 API 37.1 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator에서 두 번 실행한다. Chrome 159의 배율 1·2.625·3에서 같은 입력을 대조한다. 선택한 이름, 순서, 서술자, 계산값 문자열과 예외는 일치해야 한다. 전체 CSS 속성, 사용자 지정 속성의 열거, stylesheet 편집과 실기기는 별도 범위다.
