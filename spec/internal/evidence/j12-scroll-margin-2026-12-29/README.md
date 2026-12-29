# J12 · 스크롤 창의 교차 여백 대조

2026-12-29 · 0.1.0-draft · [계획](../../../../plan/j12-scroll-margin.md) · [계약](../../0145-layout-observers.md#스크롤-여백)

macOS ARM64에서 Node 24.20.0, React 19.2.8, Vite 8.3.1과 Rspack 2.2.7을 사용했다. [비교 입력](../../../../packages/cli/scripts/dom/scrollmargin.js)과 [상자 배치](../../../../packages/cli/scripts/dom/scrollmargin.css)를 Chrome 159와 문서 앱에 동일하게 적용했다. 웹, Android 17 API 37.1 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator의 배율은 각각 1, 2.625, 3이다.

- [Vite 기준](vite/chrome.json)과 [Rspack 기준](rspack/chrome.json)을 포함해 세 배율의 42개 항목이 여섯 앱에서 두 번씩 일치했다. 숫자는 절대 오차 0.00001 이내, 다른 값은 일치 조건이다. 폴더마다 앱별 빌드 해시와 초기·첫 번째·두 번째 접근성 결과와 화면이 있다. 기준값은 빌드 입력에 넣어 앱 안에서 비교하고 화면에는 결과만 표시한다.
- 96×64 안쪽 창에 8px을 적용하면 보고하는 루트는 그대로이고 교차 상자는 96×72다. 이동하고 visible로 바꾸면 교차 상자는 64×64다. 복원까지 알림은 약 0.72, 0.426667, 0.72 순서다. 양수, 음수, 백분율, 문서·요소 루트, 숨김, 잘못된 단위와 개수를 함께 대조했다.
- 수정 전 모바일 관찰자는 0 이외의 값을 거부했다. 최초 비교용 CSS에서 이동 시 clip을 쓴 경우 Android 장면 생성이 overflow-x에서 거부돼 결과를 읽지 못했다. 그 실행은 성공 건수에서 제외하고 visible 전환으로 세 플랫폼을 모두 다시 실행했다. clip의 계산 규칙은 합성 입력으로만 검사했다. 모바일 렌더러의 clip 지원, auto 스크롤, 실기기는 이 결과로 판정하지 않는다.

저장본은 저장소 루트에서 아래와 같이 대조한다. 새 실행은 `check-dom.mjs`에 빈 결과 경로, 전용 Android 기기, 시뮬레이터, idb 소켓, 번들러 이름, `scrollmargin`을 차례로 지정한다.

```sh
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/j12-scroll-margin-2026-12-29 scrollmargin
```
