# 기본 HTML의 블록 테두리

[기본 문서 경로](c04-12-root-html-default-rendering.md)에서 일반 블록의 테두리를 처리한다. [공식 상태](../spec/STATUS.md)에서 C04.12와 C19.2의 전체 판정은 열어 둔다.

## 구현 전 비교 모델

- [공통 판정 기준](../spec/0001-conformance.md#구현-전-비교-모델)에 따라 [동일한 HTML](../tests/fixtures/css/c04/root-html-block-borders.html)을 macOS Headless Chrome 159, 360 × 260 CSS px, DPR 1로 열었다. [계산값](../spec/internal/evidence/root-html-block-borders/chrome.json)과 [화면](../spec/internal/evidence/root-html-block-borders/chrome.png)을 함께 고정한다.
- 기본 앱의 head와 시작 스크립트가 참조하는 본문은 유지한다. 테스트에서만 기본 HTML 자리에 이 입력을 넣고 앱을 인수 없이 실행한다. 테스트 전용 렌더 경로를 쓰지 않는다.
- 바깥 상자와 자식, 한 변만 있는 형제의 좌표·크기, 위·오른쪽·아래·왼쪽 너비, 불투명 색을 순서대로 비교한다. 호스트의 정수 CSS px과 8비트 색은 정확히 일치해야 한다. 너비가 0인 변은 그리지 않는다.
- 모바일은 화면 원점과 배율을 기록하고 경계에서 떨어진 네 변, 자식, 배경, 단일 변의 내부 표본을 Chrome과 비교한다. 불투명 RGB 채널당 허용 오차는 1이다. 글꼴과 시스템 표시줄, 경계의 부분 픽셀은 비교에서 제외한다. 실패한 표본은 따로 표시한다.

## 실패 가능성과 확인 순서

1. 계산된 두께만 배치에 반영되고 선이 사라질 수 있다. 먼저 현재 제품 경로에서 프레임과 그리기 입력을 따로 확인한다.
2. 배경색만으로 통과하지 않도록 중첩된 content-box, 비대칭 border-box, currentColor와 none을 함께 검사한다. 기존의 지원하지 않는 선 모양과 부분 투명 색 거부를 유지한다.
3. Grid에만 허용된 조건과 테스트 전용 경로를 넓히지 않는다. 기존 Grid 테스트와 두 플랫폼의 제품 설정을 확인한다.
