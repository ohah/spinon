# C21·C06.6b · 자동 높이의 기준 상자

2026-12-29 · 0.1.0-draft · [계획](../../../../plan/c21-size-contained-height.md) · [범위](../../0157-container-size.md#크기-격리와-자동-높이) · [공통 입력](../../../../packages/cli/scripts/dom/containerauto.css)

macOS ARM64, Rust 1.100.0, Node 24.20.0, React 19.2.8, Vite 8.3.1과 Rspack 2.2.7을 사용했다. HeadlessChrome 159 배율 [1](vite/chrome.json), [2.625](vite/chrome-2.625.json), [3](vite/chrome-3.json)의 좌표와 크기, CSS 너비·높이 및 색 문자열을 비교했다.

| CSS 픽셀 | 처음 | 변경 | 복원 |
| --- | --- | --- | --- |
| 내부 상자의 실제 높이 | 80 | 96 | 80 |
| 내부 상자의 세로 조건 기준 | 0 | 64 | 0 |
| 첫 자식의 50cqh | 0 | 32 | 0 |
| 둘째 빈 자식의 50% 높이 | 0 | 32 | 0 |
| 넘치는 셋째 자식의 높이 | 60 | 60 | 60 |
| 마지막 자식의 너비 | 35 | 72 | 35 |

- 수정 전 [Rust 회귀 검사](../../../../crates/spinon-style/src/stylo_dom/cascade/container_relative_units_tests.rs)는 첫 자동 높이에서 container-type 오류로 끝났다. 수정 후 같은 모듈 15개를 통과했다. 자동 높이와 높이 0px, 상한·하한, 비율의 부모 크기, 숨김과 잘못된 문서 뒤의 재계산을 포함한다.
- [Vite 웹](vite/web-run2.json) · [Android](vite/android-run2.json) · [iOS](vite/ios-run2.json) 및 [Rspack 웹](rspack/web-run2.json) · [Android](rspack/android-run2.json) · [iOS](rspack/ios-run2.json)에서 앱마다 두 번씩 각각 18행이 일치했다. [비교 코드](../../../../packages/cli/scripts/dom/containers.js)에서 각 수치 차이는 0.00001 이하여야 한다. Android 17 API 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator를 사용했다. 실기기와 전체 픽셀 일치를 뜻하지 않는다.

```sh
cargo test --locked -p spinon-style container_relative_units_tests
for b in vite rspack
do
  node packages/cli/scripts/check-dom.mjs "$OUT/$b" "$ANDROID" "$IOS" "$IDB_SOCKET" "$b" containerauto
done
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/c21-size-contained-height-2026-12-29 containerauto
```
