# C29 · 원자적 인라인과 목록의 display

2026-12-29 · 0.1.0-draft · [사전 기준](../../../../plan/c29-computed-display.md) · [계산 스타일 조회](../../0142-layout-read.md) · [제출한 문서 조사](../../0113-document-inspect.md)

## 원인과 수정

기존 [레이아웃 조회](../../../../crates/spinon-runtime/src/session/ua_cascade/dom_layout.rs)는 원자적 인라인에서 사각형이 하나로 정해지지 않으면 계산 스타일도 반환하지 않았다. flow-root와 list-item은 내부 배치에 사용한 block으로 읽혔다. [Rust 비교](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout_tests/dom_layout_tests.rs)에서 수정 전 첫 세 요소가 모두 누락되고 뒤의 두 값은 block이었다.

[스타일 계산](../../../../crates/spinon-style/src/stylo_dom/cascade/incremental/element.rs)에서 Stylo의 블록화 뒤, 내부 배치용 변환 직전에 지원하는 키워드를 따로 보관한다. 계산값은 단일 사각형이 없어도 제공한다. [조사 도구](../../../../crates/spinon-ffi/src/runtime_gpu/ffi/inspect/style.rs)도 같은 값을 읽는다.

## 대조한 결과

[입력](../../../../packages/cli/scripts/dom/displays.css)과 [검사](../../../../packages/cli/scripts/dom/displays.js)를 Chrome 159에서 먼저 실행했다. 처음과 복원 뒤의 값은 동일하다.

| 요소 | 일반 흐름 | 클래스 변경 뒤 |
|---|---|---|
| box | block | flex |
| badge | inline-block | block |
| row | inline-flex | flex |
| cell | inline-grid | grid |
| hidden | flow-root | block |
| empty | list-item | none |

마지막 두 요소는 형제 선택자로 값을 변경했다. 각 단계에서 기존 객체와 새로 얻은 객체, 대문자 속성 조회, 글자 크기와 색, 이름 열거를 확인했다. 분리한 요소까지 19행이다. Chrome 표준 모드 배율 [1](vite/chrome.json), [2.625](vite/chrome-2.625.json), [3](vite/chrome-3.json)의 사전 기록과 실제 앱을 검사할 때 새로 만든 기준 파일이 일치했다.

macOS ARM64, Node 24.20.0, Rust 1.100.0, React 19.2.8, Vite 8.3.1과 Rspack 2.2.7을 사용했다. 웹, Android 17 API 37.1 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator에서 여섯 앱을 빌드해 각각 두 번 검사했다. [Vite Android](vite/android-run2.json) · [Rspack iOS](rspack/ios-run2.json) · [웹](rspack/web-run2.json)

```sh
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/c29-computed-display-2026-12-29 displays
```

문서 조사와 로컬 OTA 미리보기를 켠 Rust 전체 릴리스 검사에서 2,706개 통과, 실패 0개, 제외 4개를 확인했다. 원자적 인라인과 여러 조각의 사각형·사용 크기, 임의의 display 조합, 실기기와 전체 CSS 적합성은 별도다.
