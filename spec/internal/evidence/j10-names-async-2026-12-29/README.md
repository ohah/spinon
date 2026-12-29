# J10 · 이름 속성 추가 뒤 비동기 순서

2026-12-29 · 0.1.0-draft · [계획](../../../../plan/j10-document-names.md) · [SC-ASYNC-001](../../../0009-conformance-scenarios.md)

Vite의 iOS 개발 앱이 [이전 실행](../u06-input-async-2026-12-29/README.md)의 663,008바이트에서 663,027바이트로 바뀌었다. SPINON_ASYNC_MCP=1로 [수집기](../../../../packages/cli/scripts/check-css-counter.mjs)의 async 앱을 다시 실행했다. macOS ARM64와 Node 24.20.0에서 Vite 8.3.1과 Rspack 2.2.7로 Chrome 159, Android 17 API 37.1 ARM64 AVD와 iOS 26.2 Simulator를 검사했다.

두 번의 입력에 따른 SRXEMF 순서, 취소, 변경 번호와 화면, 제출 보고, CLI와 MCP 조회 및 종료를 여섯 앱에서 확인했다. 30단계와 빌드·종료 기록을 합해 114개 파일이다. OS의 표시 완료 시점과 공개 신호의 계약은 미정이다.

```sh
node packages/cli/scripts/async/verify.mjs spec/internal/evidence/j10-names-async-2026-12-29
```
