# D01 · 로컬 안내문 추가 뒤 SC-ASYNC-001

2026-12-29 KST · 0.1.0-draft · [계획](../../../../plan/d01-local-web.md) · [판정](../../../0009-conformance-scenarios.md)

공통 문서 렌더러의 전용 속성 처리로 [직전 실행](../u04-async-2026-12-29/README.md)과 모바일 개발 번들의 내용이 달라졌다. 예를 들어 Vite iOS app.js가 662,072바이트에서 662,528바이트로 바뀌었다. 기존 파일의 해시를 보존하고 같은 개발 앱을 [수집기](../../../../packages/cli/scripts/check-css-counter.mjs)의 async 모드와 SPINON_ASYNC_MCP=1로 다시 실행했다. Node 24.20.0, Vite 8.3.1과 Rspack 2.2.7, Chrome 159, Android 17 API 37.1 ARM64 AVD, iOS 26.2 Simulator를 사용했다.

여섯 앱에서 30단계를 기록했다. 두 입력 뒤 SRXEMF 순서, 취소 유지, 스타일 갱신과 위치, 이전 변경 번호와 종료 뒤 조회 거부, CLI와 MCP 결과를 확인했다. 각 단계의 장면과 캡처 30쌍, 제출 보고 30개와 빌드·종료 자료를 합쳐 114개 파일이다. 공개 프레임 완료 신호와 기기 표시 시점은 미정이다.

```sh
node packages/cli/scripts/async/verify.mjs spec/internal/evidence/d01-async-2026-12-29
bun run test:conformance --json
```

[일반 판정](../d01-local-page-2026-12-29/replay.json)과 [엄격 판정](../d01-local-page-2026-12-29/strict.json)은 이전 세 실행을 포함한다. 새 실행은 현재 개발 번들과 바이트 단위로 대조한다.
