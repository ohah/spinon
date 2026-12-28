# U04 · 문단 방향 추가 뒤 SC-ASYNC-001 재실행

2026-12-29 KST · 0.1.0-draft · [계획](../../../../plan/u04-document-type.md) · [비동기 시나리오](../../../0009-conformance-scenarios.md)

React 문서 앱의 공통 속성 검사에 dir이 추가되어 모바일 번들이 바뀌었다. Node 24.20.0, Vite 8.3.1과 Rspack 2.2.7로 개발 앱을 빌드해 Chrome 159, Android 37.1 ARM64 AVD, iOS 26.2 Simulator에서 30단계를 다시 수집했다. 색 글자용 모바일 호스트를 바꾸기 전의 실행이다.

[수집 도구](../../../../packages/cli/scripts/check-css-counter.mjs)에 async와 SPINON_ASYNC_MCP=1을 적용했다. [최초](../s08-async-2026-12-28/README.md)와 [U02](../u02-async-2026-12-28/README.md)의 예측 순서를 유지한다. 두 번 누른 뒤 SRXEMF, 취소와 스타일 교체, 배치, 제출 번호와 오래된 조회 거부를 확인했다. 실제 표시 시점과 공개 완료 신호는 보류한다.

```sh
node packages/cli/scripts/async/verify.mjs spec/internal/evidence/u04-async-2026-12-29
```

[재검사](../s08-catalog-2026-12-28/README.md)는 세 실행 모두 파일 해시와 행동을 검사하고 가장 최근 실행은 현재 소스로 재빌드한 JS, CSS, HTML과 대조한다.
