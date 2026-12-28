# J11 · 제출한 장면의 위치와 계산 스타일

2026-12-28 · 0.1.0-draft · [CSSOM View](https://drafts.csswg.org/cssom-view/#dom-element-getboundingclientrect) · [CSSOM](https://drafts.csswg.org/cssom/#dom-window-getcomputedstyle)

- Chrome 159의 표준 모드 기준 페이지와 React 19.2.8의 웹·Android 17 API 37 ARM64 AVD·iPhone 17 Pro iOS 26.2 Simulator 프로덕션 앱을 비교한다. Node 24.20.0과 Vite 8.3.1·Rspack 2.2.7에서 같은 CSS와 요소를 쓴다. 두 차례 버튼 입력으로 위치와 크기, 테두리, 계산 글자 크기와 색, display, box-sizing, position을 바꾼다. 이전 사각형, 새 사각형, 같은 스타일 객체의 속성·getPropertyValue와 변경 금지, 분리 요소와 display:none, 잘못된 수신자가 기준과 같아야 한다.
- 모바일은 JS에서 GPU나 스타일 작업을 기다리지 않는다. 조회 시점에 문서·트리·스타일·환경과 제출한 장면이 모두 같을 때 현재 스크롤을 반영한 CSS px 단일 상자와 허용된 계산 속성만 읽는다. 미제출·경합·직전 변경 직후에는 InvalidStateError로 거부하고 다음 작업에서 재시도한다. 실제 0 크기와 구별한다. CSS 변환과 여러 조각 등 지원하지 않는 형태는 NotSupportedError로 구분한다. 분리된 요소는 레이아웃이 필요 없다.
- Rust에서 미제출·무효화·잠금·오래된 문서와 연결 해제를 점검한다. C++에서 한 번의 조회로 반환을 마치고 버퍼 길이를 검사한다. DOM 조회로 강제 레이아웃·문서 변경·화면 제출·렌더 스레드 대기가 생기지 않아야 한다. 노드마다 전체 문서와 스타일을 복제하지 않는다. 브라우저의 강제 동기 레이아웃과 전체 CSSStyleDeclaration, 실기기와 성능 기준은 유보한다.

## 기준 환경 교정

Chrome의 단순 viewport 에뮬레이션으로는 DPR을 2.625로 바꿔도 2px 테두리가 2px로 남았다. 앱의 실제 420dpi에서는 5물리 픽셀이므로 1.90476 CSS px이다. 같은 Chrome을 --force-device-scale-factor=2.625로 새로 띄워 1.90476px와 111.8095245361328px를 독립 확인했다. CSS를 유지하고 DPR 1·2.625·3으로 브라우저 프로세스를 각각 새로 띄운다. 모든 단계에서 기기와 기준의 DPR이 같아야 한다. 수치는 JS 직렬화의 마지막 자릿수 차이만 허용한다(절대 오차 0.00001 CSS px). 문자열과 행 순서는 그대로 비교한다. 처음에 드러난 미구현·빈 상자 누락·다른 DPR과의 비교는 별도로 보관한다.
