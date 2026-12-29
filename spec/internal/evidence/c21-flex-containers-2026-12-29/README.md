# C21·C06.6b · Flex 배분에 따른 크기 기준의 변화

2026-12-29 · 0.1.0-draft · [계획](../../../../plan/c21-flex-containers.md) · [범위](../../0157-container-size.md#가로-flex-항목) · [CSS](../../../../packages/cli/scripts/dom/containerflex.css)

macOS ARM64, Rust 1.100.0, Node 24.20.0, React 19.2.8, Vite 8.3.1과 Rspack 2.2.7을 사용했다. HeadlessChrome 159 기준 [배율 1](vite/chrome.json) · [2.625](vite/chrome-2.625.json) · [3](vite/chrome-3.json)과 실제 문서 앱의 좌표와 크기, CSS 너비·높이와 배경색을 대조했다.

| CSS 픽셀 | 처음 | 형제 확대 | 복원 |
| --- | --- | --- | --- |
| 왼쪽 형제의 기준 길이 | 40 | 80 | 40 |
| 오른쪽 기준 상자의 너비 | 208 | 168 | 208 |
| 테두리와 패딩을 뺀 너비 | 176 | 136 | 176 |
| 첫 자식의 크기 | 176×24 | 136×24 | 176×24 |
| 둘째 자식의 크기 | 88×24 | 68×24 | 88×24 |
| 넷째 자식의 너비 | 72 | 35 | 72 |

- 셋째 자식의 너비는 220px이다. 그 내용이 오른쪽 항목의 최소 너비로 쓰이면 위의 배분과 달라진다. 내부 높이가 96px인 조건은 유지되고 이름 있는 기준 너비가 160px 이상인 규칙은 두 번째 장면에서만 풀린다.
- [수정 전과 수정 후 비교 코드](../../../../crates/spinon-runtime/src/session/ua_cascade/partial_layout_tests.rs)에서 처음에는 container-type 오류로 끝났다. 첫 수정은 형제 변경·숨김·0px·소수·복원을 통과했지만 첫 측정 전에 너비 0 조건의 미지원 필터를 적용했다. 측정 대기와 실제 0을 구별한 뒤 중첩한 두 항목의 너비 변경, 뷰포트 기준 세로 단위 및 같은 문서를 새 작업자와 비교하는 검사까지 통과했다.
- [Vite 웹](vite/web-run2.json) · [Android](vite/android-run2.json) · [iOS](vite/ios-run2.json) 및 [Rspack 웹](rspack/web-run2.json) · [Android](rspack/android-run2.json) · [iOS](rspack/ios-run2.json)에서 검사 버튼을 두 번씩 눌러 각각 18행이 일치했다. [비교 코드](../../../../packages/cli/scripts/dom/containers.js)의 수치별 오차는 0.00001까지 허용하고 CSS 문자열은 정확히 비교한다. Android 17 API 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator에서 실행했다. 실기기와 모든 픽셀 또는 성능 일치는 검증하지 않았다.

```sh
cargo test --locked -p spinon-runtime measured_flex_items
for b in vite rspack
do
  node packages/cli/scripts/check-dom.mjs "$OUT/$b" "$ANDROID" "$IOS" "$IDB_SOCKET" "$b" containerflex
done
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/c21-flex-containers-2026-12-29 containerflex
```
