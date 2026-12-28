# SC-DIAG-001 · 위치 지정 값의 원본 진단

2026-12-28 · 0.1.0-draft · S08, X16 · [0003](../../../0003-web-surface.md) · [0008](../../../0008-css-compatibility.md) · [0009](../../../0009-conformance-scenarios.md) · [계획](../../../../plan/s08-css-diagnostic.md) · [명령](../../../api/cli.md#위치-지정-선언-검사)

Node 24.20.0, PostCSS 8.5.35와 HeadlessChrome 159로 실행했다. [고정 입력 6개의 해시](../../../../packages/cli/scripts/css-diagnostics/fixtures.sha256)를 검증한 뒤 [첫 실행](first.json)과 [새 프로세스에서의 반복](second.json)에서 각각 5개 대상 조합을 대조했다. 60개 CLI 결과의 종료값과 JSON을 비교했다. Chrome에서 두 번 확인한 양성 대조는 sticky와 relative 모두 top 0px, display block이다. 개발 명령에는 뷰포트, 배율, 색상, 앱 어댑터와 OS 입력이 개입하지 않는다.

| 프로필 | 대상 | 첫 선언이 sticky인 입력 | relative 대조 |
| --- | --- | --- | --- |
| browser | 웹 | 종료 0 | 종료 0 |
| RuntimeBlockPositioningV1 | Android, iOS | 종료 6, CSS_POSITION_UNSUPPORTED 1행 1열 | 종료 0 |
| RuntimeRootHtmlTextPaintV1 | Android, iOS | 종료 0 | 종료 0 |

선언 순서를 바꾸면 2행 3열, 두 위치에 쓰면 1행 9열과 2행 9열에서 각각 한 번 보고했다. 잘못된 선택자와 닫지 않은 규칙을 모든 조합에서 거부했다. 첫 실행의 입력 해시 하나를 바꾼 복사본은 검사에 실패했다. [Rust 회귀 6건](rust.log)에는 [블록 프로필의 실제 계산 실패와 정상 선언](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout_tests.rs), [루트 HTML의 sticky 사례](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/sticky.rs)가 포함된다. 명령은 정적 개발 진단을 수행한다. 대상별 네이티브 앱을 실행한 결과나 전체 CSS 적합성을 뜻하지 않는다.

```sh
node packages/cli/scripts/check-css-diagnostics.mjs "$OUT"
node packages/cli/scripts/check-css-diagnostics.mjs spec/internal/evidence/s08-css-diagnostic-2026-12-28 --verify
node --test packages/cli/test/check-css.test.mjs
cargo test --locked --release --workspace --features spinon-ffi/cli-document-inspect --lib -- block_positioning_diagnostic ::flex_tests::sticky::
```

[수집기](../../../../packages/cli/scripts/check-css-diagnostics.mjs)는 새 디렉터리를 사용하며 브라우저 실행에는 agent-browser가 필요하다. 저장본 검사는 고정 입력, 명시한 기대값과 두 실행 결과의 일치를 검사한다.
