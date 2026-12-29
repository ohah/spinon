# C13 · 문서의 기본 clip 경계

2026-12-29 · 0.1.0-draft · [선행 기준](../../../../plan/c13-document-clip.md) · [일반 HTML 문서](../../0081-c04-12-root-html-default-runtime.md#스크롤하지-않고-자르기)

macOS ARM64에서 Rust 1.100.0, Node 24.20.0, Chrome 159 표준 모드로 대조했다. 별도 C13.1 시험 호스트를 사용하지 않는다.

## 화면과 입력

- 수정 전 [모바일 관찰 시험](../j12-scroll-margin-2026-12-29/README.md)의 Android 전환과 기본 문서 Rust 두 시험에서 overflow-x의 Clip 계산값을 거부했다. 수정 뒤 [관찰 코드](observe.js)로 얻은 [Chrome 21개 조합](../../../../tests/fixtures/css/references/document-clip.json)에서 Block·Flex·Grid의 입력 126곳과 바깥 스크롤 끝을 대조했다. 안쪽은 직접 움직이는 auto와 scroll의 축만 끝 위치를 대조한다. clip과 visible만 지정한 경우에는 해당 스크롤 창이 생기지 않는다.
- 가로 60px, 세로 50px의 바깥 창에서 안쪽 테두리는 4px, 내용은 100×80px이다. 가로만 자르면 아래로 34px, 세로만 자르면 오른쪽으로 44px까지 이동한다. 두 축을 모두 자르면 이동 거리는 0이다.
- 처음에 기존 hidden 기준을 그대로 적용했을 때 body 상태에서 색 3,300곳이 달랐다. 너비가 자동인 Flex 항목의 최소 크기가 달라진다. [clip 문서](../../../../tests/fixtures/css/c14/document-clip-tiles.html)를 직접 Chrome에서 렌더링해 [새 결과](../../../../tests/fixtures/css/references/document-clip-tiles.json)를 만들고 다시 측정했다. [일반](chrome-normal.png), [body](chrome-body.png), [html과 body](chrome-both.png)의 세 상태에서 [기존 픽셀 비교기](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/pixels.rs)로 503,280개 픽셀과 252,720개 입력 지점을 검사했다. 글자 가장자리의 혼합색은 기존 비교기의 허용 규칙을 따른다.
- [Rust 시험](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/overflow_clip.rs)은 sticky가 문서 스크롤을 따라가는지, 절대 위치 상자의 기준이 바뀌면 잘림도 바뀌는지 검사한다. 화면 전파와 @supports는 별도 회귀 시험에 포함한다.

## 모바일 전환

[scrollclip.css](../../../../packages/cli/scripts/dom/scrollclip.css)와 [교차 관찰 코드](../../../../packages/cli/scripts/dom/scrollmargin.js)로 hidden에서 clip으로 바꾸고 복원했다. React 19.2.8, Vite 8.3.1과 Rspack 2.2.7에서 웹, Android 17 API 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator의 앱 여섯 개를 각각 두 번 실행했다. 배율은 1, 2.625, 3이다. 각 회차의 42개 항목은 해당 배율의 Chrome 기준과 일치했다. 숫자 허용 오차는 0.00001이다. 모바일은 관찰값과 제출 여부를 검사했다. Chrome의 전체 픽셀 대조를 실기기에서 실행하지 않았다.

저장소 루트에서 다음과 같이 검사한다. 첫 명령은 Chrome 159와 agent-browser가 필요하다.

```sh
node tools/css-reference/verify-document-clip-tiles.mjs
cargo test --release --locked -p spinon-runtime --lib -- document_clip_
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/c13-document-clip-2026-12-29 scrollclip
```
