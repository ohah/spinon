# C29 · 레이아웃용 변환과 display 조회

2026-12-29 · 0.1.0-draft · [배치 값 조회](../spec/internal/0142-layout-read.md) · [인라인 배치](../spec/internal/0081-c04-12-root-html-default-runtime.md)

## 구현 전 기준

스타일 계산 뒤 내부 배치를 위해 inline-block을 block으로, inline-flex를 flex로, inline-grid를 grid로 변환한다. flow-root와 목록 항목도 블록으로 다룬다. 현재 조회 경로에서 그 값이 노출되거나 단일 상자로 표현할 수 없는 요소의 스타일을 읽지 못할 수 있다. 실제 계산된 display를 유지하면서 배치용 값과 독립적으로 조회한다. 작성자가 지정한 원문을 그대로 사용하면 Flex와 Grid 자식의 블록화가 누락될 수 있다.

- [앱 입력](../packages/cli/scripts/dom/displays.css)에서 원자적 인라인 요소와 서식 문맥, 목록 항목을 검사한다. 클래스 변경과 복원 전후에 같은 계산 스타일 객체에서 display, 색, 글자 크기, 개별 속성 이름을 읽는다. Flex 자식과 보통 흐름의 차이를 확인한다. 모바일에서 아직 지원하지 않는 사각형을 0으로 채우지 않는다. 사용 크기나 관찰자에 내부 사각형을 사용하지 않는다.
- macOS ARM64, Node 24.20.0, Rust 1.100.0에서 Chrome 159 표준 모드의 배율 1, 2.625, 3을 기준으로 한다. Vite 8.3.1과 Rspack 2.2.7에서 React 19.2.8 앱을 빌드해 웹과 Android 17 API 37.1 ARM64 AVD, iOS 26.2 iPhone 17 Pro Simulator에서 두 번씩 실행한다. 제출 전 조회, 분리, 키워드 누락, 이전 장면과 모바일 조사 경로를 살핀다.
- 고정 입력 이외의 임의 조각, 이미지의 실제 그리기, 브라우저의 모든 display 조합과 실기기는 별도 판정이다.
