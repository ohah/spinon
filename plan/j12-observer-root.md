# J12 · 특정 요소에 대한 교차 관찰

2026-12-29 · 0.1.0-draft · [뷰포트 여백](j12-viewport-margin.md) · [기존 관찰자](../spec/internal/0145-layout-observers.md)

## 구현 전 비교 기준

[Intersection Observer](https://w3c.github.io/IntersectionObserver/)와 macOS ARM64 HeadlessChrome 159 표준 모드에서 확인한다. 기본 루트와 달리 명시한 요소를 루트로 할 때는 그 요소 밖의 클리핑이 교차 비율에 들어가지 않는지, 자체 overflow에 따라 어떤 상자를 쓰는지 먼저 확인한다. 앱 화면의 최종 표시 여부와 구별한다.

- 가로쓰기의 단일 직사각형, 일반 블록 흐름에서 경계선과 패딩, visible·hidden·clip, 작은 중간 창, 화면 밖으로 나간 루트, 루트와 같은 대상, 형제와 분리 상태를 구분한다. 정수 px, 음수와 양수, % 여백, 변의 접촉, 0 크기, 임계값 통과와 복원을 대조한다. root 참조와 rootBounds, boundingClientRect, intersectionRect의 네 필드, isIntersecting, intersectionRatio, 알림 수와 순서가 대상이다.
- 명시한 문서와 잘못된 루트, 빈 입력을 구분한다. 활성 관찰자가 여러 개여도 한 번의 전달에서 같은 제출 장면만 사용한다. 읽는 중 장면이 바뀌면 이전 임계값을 보존한다. 같은 대상에 서로 다른 루트를 지정해도 한쪽의 잘림이 다른 관찰자에게 섞이면 안 된다. 기본 루트와 크기 관찰의 기존 회귀 검사를 반복한다.
- Node 24.20.0, Bun 1.4.2, React 19.2.8, Vite 8.3.1과 Rspack 2.2.7 프로덕션의 웹, Android 17 API 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator에서 각 앱 두 번 실행한다. 배율 1·2.625·3별 Chrome 결과의 정수 좌표 및 불리언은 동일하고 비율의 절대 오차는 0.00001 이내여야 한다. 둥근 경계·변환과 여러 조각, 다른 문서와 절대·고정 위치, 실제 표시 시점과 실기기는 별도다.
