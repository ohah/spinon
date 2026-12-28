# U02 · 공용 렌더러 변경 뒤 SC-ASYNC-001 재실행

2026-12-28 KST · 0.1.0-draft · [사전 판정](../../../../plan/u02-dynamic-style.md#공용-코드-변경과-비동기-재검사) · [최초 입력·기준](../s08-async-2026-12-28/README.md) · [동적 스타일](../u02-dynamic-style-2026-12-28/README.md)

Vite iOS의 [이전 앱](../s08-async-2026-12-28/vite/ios/build.json)과 [새 앱](vite/ios/build.json)의 app.js 크기가 660,600에서 661,933으로 바뀌어 이전 결과와 새 빌드 대조가 실패했다. 공용 문서 렌더러의 CSS 사용자 속성 변경이 포함된 개발 앱 여섯 개를 다시 실행했다. Node 24.20.0, Vite 8.3.1, Rspack 2.2.7, HeadlessChrome 159, Android API 37.1 ARM64 AVD, iOS 26.2 Simulator 환경이다.

각각 두 번 누른 뒤 SRXEMF가 유지되고 취소한 작업은 실행되지 않았다. CSS 교체와 인라인 변경을 포함한 30단계에서 [비교기](../../../../packages/cli/scripts/async/verify.mjs)의 순서·번호·위치와 일치했다. [웹](vite/web/mcp.json)·[iOS](vite/ios/mcp.json)·[Android](vite/android/mcp.json)와 [Rspack 웹](rspack/web/mcp.json)·[iOS](rspack/ios/mcp.json)·[Android](rspack/android/mcp.json)에서 현재 제출을 읽고 오래된 요청을 거절했다. 고정한 장면은 CLI에서 읽은 제출 결과이며 실기기 표시나 공개 완료 신호 판정은 보류한다.

이전 실행과 동일하게 SPINON_ASYNC_MCP=1로 수집했다. 현재 빌드를 대조하려면 아래 첫 명령을 실행한다. 두 번째 명령은 최초 기록의 입력과 동작만 다시 읽으며, 카탈로그는 두 실행의 파일 바이트를 각각 고정한다.

```sh
node packages/cli/scripts/async/verify.mjs spec/internal/evidence/u02-async-2026-12-28
node packages/cli/scripts/async/verify.mjs spec/internal/evidence/s08-async-2026-12-28 --records-only
```
