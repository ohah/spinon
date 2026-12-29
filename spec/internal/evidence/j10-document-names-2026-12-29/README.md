# J10 · 문서의 name 검색

2026-12-29 · 0.1.0-draft · [기준과 검토](../../../../plan/j10-document-names.md) · [내부 API](../../0137-dom-collections.md#문서에서-이름으로-찾기)

macOS ARM64, Node 24.20.0, React 19.2.8, Vite 8.3.1 및 Rspack 2.2.7을 사용했다. 각 번들러에서 Headless Chrome 159의 배율 1, 2.625, 3의 [기준 문서](../../../../packages/cli/scripts/dom/names-input.mjs)를 먼저 측정하고 웹, Android 17 API 37.1 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator용 앱에서 [같은 검사](../../../../packages/cli/scripts/dom/names.js)를 두 번씩 실행했다.

각 실행에서 이름이 first인 요소의 순서는 a, c, last에서 b로 바뀌었다가 복원됐다. 정적 선택자 결과에는 세 요소가 그대로 남았다. 빈 값, 이름 누락, 예약어, 대소문자, 한글·공백, 인수 변환 순서, 순회, 분리한 요소와 잘못된 호출을 포함한 21개 항목이 모두 일치했다. 앱 여섯 개와 화면 18개를 기록했다. Vue와 Svelte는 모바일 앱 실행 범위에서 제외하고 어댑터의 속성 연산을 별도로 확인했다.

```sh
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/j10-document-names-2026-12-29 names
```
