# 기본 HTML 블록의 실선 확인

[구현 전 비교 모델](../../../../plan/c04-12-root-html-block-borders.md)과 [내부 계약](../../0081-c04-12-root-html-default-runtime.md)에 따라 같은 [문서](../../../../tests/fixtures/css/c04/root-html-block-borders.html)를 열었다.

| 기준과 화면 | 실행 경로 | 화면에서 콘텐츠 시작점 | 내부 색 표본 |
|---|---|---|---|
| [Chrome 159](chrome.png) · [계산값](chrome.json) | macOS, 360 × 260, 1배 | 0, 0 | 23개 기준 |
| [Android API 37](android.png) · [기록](android.json) | ARM64 AVD, GL·ANGLE·SwiftShader, 2.625배 | 0, 128 | 23개 통과 |
| [iPhone 17 Pro](ios.png) · [기록](ios.json) | iOS 26.2 Simulator, Metal, 3배 | 0, 186 | 23개 통과 |

## 재현

1. Chrome에서 360 × 260 CSS px, DPR 1로 문서를 연다. 각 ID의 `getBoundingClientRect()`와 `getComputedStyle()`의 네 변 너비 및 아래쪽 색을 기록하고 PNG를 저장한다.
2. 소스 사본에서만 기본 예제의 `examples/bootstrap/index.html`을 위 입력으로 교체한다. 예제의 `root-app.js`는 유지한다. 제품 GPU를 켜고 테스트 전용 기능을 끈 상태로 Android `:app:assembleDebug`와 `bun run build:ios-sim`을 순서대로 실행한다.
3. 두 플랫폼에서 설치한 앱의 실행 파일 또는 APK와 빌드 결과의 SHA-256을 대조하고, 패키지의 HTML을 입력과 바이트 단위로 비교한다. 시작 인수 없이 실행해 `root_app_marker=ready`와 문서 리비전 2의 상자 6개, 텍스트 1개가 표시됐는지 확인한다.
4. Android는 `adb exec-out screencap -p`, iOS는 `xcrun simctl io`로 전체 화면을 캡처했다. 각 화면에서 시스템 영역을 제외한 표면의 시작점과 높이를 확인하고, `floor(시작점 + CSS 좌표 × 배율)`의 색을 비교한다. 저장한 원본은 저장소 루트에서 `node --test tools/css-reference/root-html-block-borders.test.mjs`로 다시 검사할 수 있다. 비교가 끝난 뒤 예제 HTML을 복원하고 두 앱을 다시 빌드해 패키지에 원래 파일이 포함됐는지 확인했다.

## 수정과 검증 범위

- 수정 전에는 `border:4px solid #244878`의 색이 `border-top-color`로 풀리면서 거부됐다. 색을 `currentColor`로 바꿔도 상자의 위치와 크기만 맞고 그리기에 전달된 두께는 네 변 모두 0이었다. 수정 후 위부터 시계 방향으로 4·8·12·16px을 유지한다.
- 직접 문단의 원점에서 테두리 4px과 패딩 8px이 누락됐다. 배치가 끝난 상자의 사용값으로 원점을 보정했다. 글자 사이에 블록이 있는 흐름은 조각 위치에 이미 적용된 여백을 다시 더하지 않는다.
- [호스트 테스트](../../../../crates/spinon-runtime/src/session/tests/root_html_block_borders.rs)는 비대칭 너비, 중첩된 두 상자 모델, 지정색과 현재 색, 투명 실선, 단일 변과 숨긴 변, 두 종류의 텍스트 흐름, 지원하지 않는 조합의 장면 거부를 검사한다.
- Rust 호스트에서 스타일 312개, 그리기 변환 118개, 자동 행 조합 모듈을 제외한 런타임 358개가 통과했다. 별도로 Grid 자동 행의 `fit-content` 위치 1,440개 입력을 확인했다. 자동 행 17,280개 조합을 실행하던 전체 테스트는 중단했다. Grid 트랙 테스트 기능을 켜고 새 검사 7개와 기존 테두리 회귀 3개를 통과했다. `cargo fmt --all -- --check`와 워크스페이스 전체 Clippy도 통과했다.
- 모바일 전체 화면에서 글꼴과 글자 높이는 다르다. 표본은 불투명한 선과 배경의 내부로 한정했다. 실기기, PixelCopy, Metal 표면 직접 읽기, 글자 픽셀, 전체 Grid 조합에 대한 판정은 남아 있다.

## 추가 관찰

비교 스크립트 사본에서 모바일 표본의 x 좌표를 일괄 12 CSS px 오른쪽으로 옮기자 양쪽 모두 원래 배경이던 (16, 90)에서 남색 선을 읽어 실패했다. 저장된 표본으로 복원하면 두 화면 모두 통과한다.

macOS 호스트에서 별도로 실행한 깊이 1,024의 그리기 변환 검사는 32 MiB 테스트 스택에서 통과했다. [CSS 작업 스레드 검사](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout_tests/depth_tests.rs)는 이 시점에 최적화 빌드 전용이었다. 디버그 빌드에서 이 검사를 강제로 실행했을 때 8 MiB 작업 스레드가 Taffy의 블록 배치 중 스택을 초과했다. `cargo test --locked --release -p spinon-runtime --lib -- configured_runtime_worker_lays_out_the_maximum_supported_runtime_mount_depth root_html_block_borders`에서는 깊이 검사와 새 테두리 검사 7개가 통과했다. 이후 [개발 빌드의 깊이 검사와 복구](../c12-4-worker-depth-debug/README.md)에서 스택 초과를 수정했다.
