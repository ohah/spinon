# J11 · 사용자 데이터 속성 추가 후 SC-ASYNC-001

2026-12-29 · 0.1.0-draft · [계획](../../../../plan/j11-data-attributes.md) · [시나리오](../../../0009-conformance-scenarios.md)

[직전 실행](../d01-async-2026-12-29/README.md)의 Vite iOS 개발 번들은 662,528바이트다. 공통 렌더러의 속성 검사가 달라지면서 앱 코드가 662,624바이트가 됐다. 이 때문에 이전 해시로 현재 번들을 비교한 첫 검사가 실패했다. 이전 자료는 그대로 보존한다. 첫 재수집에는 MCP 결과가 없어 판정에서 제외하고 SPINON_ASYNC_MCP=1을 적용해 [수집기](../../../../packages/cli/scripts/check-css-counter.mjs)의 async 입력 전체를 다시 실행했다.

Node 24.20.0, Vite 8.3.1과 Rspack 2.2.7, Chrome 159, Android 17 API 37.1 ARM64 AVD, iOS 26.2 Simulator에서 여섯 앱의 30단계를 확인했다. 두 입력 뒤 SRXEMF 순서와 취소 유지, 스타일·위치, 변경 번호와 종료 이후의 조회 거부를 CLI·MCP 결과와 대조했다. 제출 보고와 화면 기록만으로 실제 표시 완료 시점을 판정하지 않는다.

```sh
node packages/cli/scripts/async/verify.mjs spec/internal/evidence/j11-data-async-2026-12-29
bun run test:conformance --json
```

[일반 판정](../j11-data-attributes-2026-12-29/replay.json)과 [엄격 판정](../j11-data-attributes-2026-12-29/strict.json)에 네 차례의 이전 기록과 이번 114개 파일을 포함했다.
