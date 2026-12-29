# C21 · 세로로 배분한 Flex 항목

2026-12-29 · [사전 기준](../../../../plan/c21-column-containers.md) · [조회 축](../../0157-container-size.md#세로-flex-항목) · [앱 입력](../../../../packages/cli/scripts/dom/containercolumn.css)

## 크기와 위치

macOS ARM64의 Chrome 159 표준 모드에서 [네 가지 배치와 형제 크기 여섯 단계](columns.json)를 수집했다. 세로 배분과 역순, 기준 길이 0px와 auto, 지정 높이와 자동 높이를 포함한다. 형제 크기를 40px, 80px, 숨김, 216px, 40.5px, 40px로 바꾸면 두 번째 항목의 내용 높이는 176px, 136px, 224px, 0px, 175.5px, 176px이다. 열 순서를 뒤집으면 높이를 유지하고 위치가 달라진다.

[런타임 테스트](../../../../crates/spinon-runtime/src/session/ua_cascade/partial_layout_tests.rs) 두 건은 처음에 container-type 오류로 실패했다. 세로 주축에서 두 축을 격리한 경우에만 자동 최소 높이와 기준 길이의 내용 기여분을 제외했다. 수정 후 기존 가로 두 건과 세로 두 건이 통과했다. 이전 배치를 거친 실행과 새 계산의 상자와 가장자리를 대조하고 inline-size만 지정한 항목의 내용 높이 80px을 확인했다. 첫 Chrome 관찰과 다시 수집한 24장면도 일치했다.

## React 문서 앱

Node 24.20.0, Bun 1.4.2, Rust 1.100.0, React 19.2.8에서 [Vite 8.3.1](vite/chrome.json), [Rspack 2.2.7](rspack/chrome.json)로 빌드했다. Chrome, Android 17 API 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator에서 처음·변경·복원 18개 항목을 두 번씩 대조했다. 각 배율 1·2.625·3의 기준, 입력 해시와 [변경한 Android 화면](vite/android-run1.png), [복원한 iOS 화면](rspack/ios-run2.png)을 포함한 총 18개 화면을 보관했다. 모바일 입력은 기본 열 방향이다. 역순과 0 높이의 추가 변형은 Chrome과 Rust에서 비교했다.

```sh
p=spec/internal/evidence/c21-column-containers-2026-12-29
node packages/cli/scripts/dom/verify-column-inputs.mjs --verify "$p/columns.json"
node packages/cli/scripts/verify-dom.mjs "$p" containercolumn
cargo test --locked -p spinon-runtime --features cli-document-inspect --lib partial_layout_tests::measured_
```

앱 자체가 18개 값의 일치 여부를 화면에 표시한다. 저장한 화면을 픽셀 단위로 비교하지 않았다. 실기기, 여러 열로 줄바꿈하는 배치와 전체 CSS 적합성은 남아 있다.
