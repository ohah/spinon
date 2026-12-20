# C14.11 · 글자와 버튼의 내재 너비

[내재 크기 계획](c14-intrinsic-sizing.md)의 텍스트 측정 항목이다. 기본 HTML의 블록과 Flex 안에서 직접 텍스트를 가진 블록 항목에 `width:min-content`, `max-content`, `fit-content`를 허용한다. 글꼴로 조판한 결과를 사용하고, 작성자가 크기와 외형을 지정한 HTML 버튼에도 같은 규칙을 적용한다. 버튼의 기본 외형과 입력 동작, 접근성 역할은 [웹 표면 계약](../spec/0003-web-surface.md)에서 별도로 다룬다.

## 구현 전 비교 모델

- Chrome 159에서 Ahem 글꼴을 로드하고 16px 글자, 줄 높이 20px, 수평 여백과 테두리 합계 20px, 수직 합계 12px인 `HHH HH HH`를 측정했다. 부모가 94px인 블록에서 최소 너비는 68px, 최대는 164px, 가용 폭에 맞추면 94px다. Flex에서는 기본 축소로 최대 너비도 94px가 됐다. 버튼과 일반 블록의 결과가 같았다.
- [기준 입력](../tests/fixtures/css/c14/text-intrinsic-width.html)과 [V8 변경](../tests/fixtures/css/c14/text-intrinsic-width-update.js)을 비교한다. 첫 버튼의 너비를 최소에서 최대로 바꾸면 줄 수가 줄고 오른쪽 표식과 이후 행이 이동해야 한다. Chrome과 호스트 Rust는 동일한 Ahem과 Noto Sans KR 파일을 쓴다. [좌표](../tests/fixtures/css/references/text-intrinsic-width.json)와 [조건별 결과](../tests/fixtures/css/references/text-intrinsic-width-cases.json)는 제품 코드 변경 전에 고정한다.
- 너비가 충분하거나 부족할 때, 단어를 나눌 수 없을 때, 줄바꿈을 막았을 때, 테두리와 여백이 있을 때를 비교한다. Chrome과 호스트의 각 경계 및 글자 위치 차이는 고정 글꼴 기준 0.5 CSS px 이내, 줄 수와 터치 대상은 정확히 일치해야 한다. 테스트 글꼴을 제품에 넣지 않는다. 측정할 문단이 없거나 지원하지 않는 크기 값에서 기존 오류를 유지한다.
- Android API 37 ARM64 에뮬레이터와 iOS 26.2 iPhone 17 Pro 시뮬레이터에서 시스템 글꼴로 그린다. 같은 글자의 버튼과 일반 상자, 줄 수, 표식과 다음 행의 상대 위치를 플랫폼 안에서 비교한다. 같은 배율에서 경계 차이는 1물리 픽셀까지 허용한다. 운영체제별 글꼴 폭이 다른 경우 Chrome의 고정 글꼴 너비를 강제하지 않는다. 각 상태는 설치한 번들과 화면의 대응을 확인한다. 기본 앱도 다시 빌드한다.
