# J12 · 특정 요소를 기준으로 한 교차 관찰

2026-12-29 · 0.1.0-draft · [계획](../../../../plan/j12-observer-root.md) · [범위](../../0145-layout-observers.md) · [앱 입력](../../../../packages/cli/scripts/dom/roots.js)

macOS ARM64에서 지정 루트를 거부하던 구현에 문서와 요소를 받는 두 검사를 적용하면 실패했다. 변경 뒤 Bun 1.4.2의 모의 문서 30개 검사가 통과했다. 제출 장면이 섞일 때 알림과 임계값 갱신을 미루는 경우도 확인했다.

## 기준과 앱 결과

[Chrome 입력](root-oracle.mjs)에서 표준 모드 HeadlessChrome 159.0.8154.113의 배율 [1](inputs/chrome-1.json), [2.625](inputs/chrome-2.625.json), [3](inputs/chrome-3.json)을 각각 실행했다. 배율마다 루트 overflow 네 가지, 중간 창 두 가지, 여백 여섯 가지에서 대상 두 개씩 총 288개를 비교했다. Node 24.20.0에서 Chrome이 제공한 상자를 입력으로 V8용 관찰자 계산과 교차 여부, 세 사각형, 비율을 대조했다. 추가 관찰한 다섯 가지 특수 상황은 이 계산 건수에서 제외했다.

React 19.2.8과 Vite 8.3.1, Rspack 2.2.7의 프로덕션 앱을 각각 웹, Android 17 API 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator에서 실행했다. 각 앱에서 37개 항목을 두 번씩 확인했다. [기준](vite/chrome.json) · [Android](vite/android-run2.png) · [iOS](rspack/ios-run2.png)

음수 여백으로 루트의 너비를 0까지 줄여도 맞닿은 변이 남으면 교차한다. 첫 입력에서 접촉과 분리를 구별하려고 오른쪽을 8px 넓힌 뒤 왼쪽 변을 104px와 105px 옮겨 비교했다. 루트가 화면 밖에 걸쳐 있을 때 명시한 루트와 뷰포트를 기준으로 한 관찰은 서로 다른 비율을 반환했다. 실기기, 합성 이후의 가시성 및 [지원 범위](../../0145-layout-observers.md) 밖의 배치는 판정하지 않았다.

```sh
d=spec/internal/evidence/j12-observer-root-2026-12-29
node packages/cli/scripts/dom/verify-root-inputs.mjs "$d/inputs"
node packages/cli/scripts/verify-dom.mjs "$d" roots
bun run test:js
```
