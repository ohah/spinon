# U06 · 키보드 힌트 추가 뒤 SC-ASYNC-001

2026-12-29 · 0.1.0-draft · [계획](../../../../plan/u06-input-mode.md) · [판정](../../../0009-conformance-scenarios.md)

공통 렌더러에 inputmode 검사를 추가한 뒤 Vite iOS 개발 번들은 [이전 실행](../j11-data-async-2026-12-29/README.md)의 662,624바이트에서 663,008바이트로 바뀌었다. 이전 기록을 보존하고 SPINON_ASYNC_MCP=1로 [수집기](../../../../packages/cli/scripts/check-css-counter.mjs)의 async 입력을 다시 실행했다.

macOS ARM64와 Node 24.20.0에서 Vite 8.3.1과 Rspack 2.2.7로 Chrome 159, Android 17 API 37.1 ARM64 AVD, iOS 26.2 Simulator용 앱 여섯 개를 실행했다. 입력 두 번 뒤 SRXEMF 순서, 취소 유지, 스타일과 위치 갱신, 지난 변경 번호와 종료 뒤 조회 거부를 각 단계 화면과 장면, 제출 보고 및 CLI·MCP 결과에 대조했다. 30단계와 빌드·종료 자료를 합한 114개 파일이다. 공개 프레임 완료 신호나 OS 표시 시점을 확정하지 않는다.

```sh
node packages/cli/scripts/async/verify.mjs spec/internal/evidence/u06-input-async-2026-12-29
bun run test:conformance --json
```

[일반 판정](../u06-keyboard-2026-12-29/replay.json)과 [엄격 판정](../u06-keyboard-2026-12-29/strict.json)에 이전 다섯 실행을 포함한다.
