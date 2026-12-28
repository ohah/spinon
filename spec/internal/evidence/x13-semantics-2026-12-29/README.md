# X13 · 모바일 접근성 컨트롤 조회

2026-12-29 · `0.1.0-draft` · [계획](../../../../plan/x13-mobile-semantics.md) · [계약](../../0113-document-inspect.md#모바일-접근성-정보)

[고정 React 앱](../../../../packages/cli/scripts/semantics/app/App.jsx)의 두 번째 버튼은 처음에 비활성이며 이름이 없다. 첫 버튼을 누르면 활성화하고 이름을 부여하며 다시 누르면 초기화한다. 제목과 두 행이 있는 고정 목록도 같은 장면에서 관찰했다. 아래 각 파일의 rows는 OS에서 읽은 합성 시험 문자열을 포함하고 scene은 CLI 조사 결과에서 기기 ID와 세션을 뺀 값이다. 문자열은 실제 사용자 자료가 아니다.

| 개발 번들러 | ARM64 대상 | 처음 | 변경 | 복귀 |
| --- | --- | --- | --- | --- |
| Vite 8.3.1 | Android 17 API 37.1 AVD | [0](vite/android/0.json) | [1](vite/android/1.json) | [2](vite/android/2.json) |
| Vite 8.3.1 | iPhone 17 Pro iOS 26.2 Simulator | [0](vite/ios/0.json) | [1](vite/ios/1.json) | [2](vite/ios/2.json) |
| Rspack 2.2.7 | Android | [0](rspack/android/0.json) | [1](rspack/android/1.json) | [2](rspack/android/2.json) |
| Rspack 2.2.7 | iOS | [0](rspack/ios/0.json) | [1](rspack/ios/1.json) | [2](rspack/ios/2.json) |

[수집기](../../../../packages/cli/scripts/semantics/run.mjs)는 단계별로 CLI 트리와 같은 revision의 단일 노드를 비교하고 [MCP 시험](../../../../packages/cli/test/mcp.test.mjs)에서 두 인터페이스의 조회와 STALE을 대조한다. 조사와 로그에 고정한 본문·레이블·입력값·링크 목적지가 없음을 검사했다. 각 JSON과 같은 이름의 PNG가 있다. 공통 iOS 수집기로는 제목과 두 행을 모두 관찰할 수 없었다. 전용 수집기에서 제목과 목록을 읽고 두 행의 중심점을 각각 조회해 다시 실행했다.

12장면에서 컨트롤 108개를 OS 역할, 이름 유무와 활성 상태에 맞춰 대조했다. iOS 제목은 AXHeading, Android 링크는 TextView로 읽혔다. 목록에 묶인 문단과 숨긴 문단에는 별도 컨트롤이 없었다. 화면 위쪽 62pt 또는 128px을 빼고 물리 픽셀의 네 변을 비교한 최대 오차는 0.5px이었다. 이 화면에는 잘린 행이 없다. OS 포커스 이동, 실제 발화, 합성 완료 시간은 측정하지 않았다.

```sh
node packages/cli/scripts/semantics/run.mjs "$out/vite/ios" vite ios "$udid" "$IDB_SOCKET"
node packages/cli/scripts/semantics/run.mjs "$out/vite/android" vite android "$serial"
node packages/cli/scripts/semantics/verify.mjs spec/internal/evidence/x13-semantics-2026-12-29
```

수집할 때는 이전 앱이 없는 전용 기기와 새 출력 디렉터리를 쓰고 iOS는 SPINON_SIM_DEVICE_SET과 해당 기기의 idb 소켓을 지정한다. rspack도 같은 방식으로 실행한다. [재검사](../../../../packages/cli/scripts/semantics/verify.mjs)는 저장한 결과와 PNG 헤더를 읽는다. CLI·MCP 실행과 기기 재수집은 포함하지 않는다.
