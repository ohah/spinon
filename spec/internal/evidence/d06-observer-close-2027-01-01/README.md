# D06 · 크기 관찰 기준 수집 후 Chrome 종료

2027-01-01 KST · 0.1.0-draft · [사전 기준](../../../../plan/d06-observer-close.md) · [기존 크기 관찰 기록](../j12-observers-2026-12-28/README.md)

[변경 전 명령 기록](before.txt)에서 부모에게 열기 중 SIGTERM을 보내면 닫기 호출 없이 전용 세션 하나가 남았다. 정상 실행도 닫기 이후 목록을 확인하지 않았다. 이 두 경우는 명령 기록기로 재현했다. [크기 수집기](../../../../packages/cli/scripts/observers/reference.mjs)를 빈 문서의 공통 종료 경로로 옮기고 [앱 비교 명령](../../../../packages/cli/scripts/check-click.mjs)에서 각 배율의 수집과 종료가 끝난 다음에 다음 배율을 시작한다.

## 검증

- [명령 기록기](local.txt) 17건 중 7건이 이번 관찰 기준이다. 열기·조회·종료 대기 중의 신호, 수집과 종료 동시 실패, 잘못된 목록과 닫은 뒤 목록에 남아 재시도한 경우를 정상 수집과 구분했다. 격리한 시험 폴더에 기존 DOM·CSS 진단 수집기와 버튼 예제가 빠져 처음에는 기존 검사를 실행할 수 없었다. 같은 리비전에서 누락된 경로를 연결해 다시 검사했다.
- [실제 Chrome](chrome.jsonl)은 Headless Chrome 159와 agent-browser 0.31.1에서 8건, 전용 세션 12개였다. 관찰 기준에서 열기 중 SIGTERM과 조회 중 SIGINT를 보낸 경우 모두 응답을 받은 뒤 닫고 세션이 사라진 것을 확인했다. 기존 브라우저를 일괄 종료하지 않는다. 실행 전후 목록은 모두 비었다.
- 정상 수집을 마치면 빌드 경계에서 의도적으로 오류를 내므로 기록의 normal에 있는 code는 1이다. [시험](../../../../packages/cli/test/blank-close.test.mjs)은 이 오류와 닫기 순서를 검사한다. 배율 1, 2.625, 3에서 두 상자의 크기는 각 배율의 Vite·Rspack 기준과 일치했다. 기록의 web, android, ios는 Chrome에 적용한 배율의 이름이다.
- [저장소 회귀 검사](../../../../tools/ci/regression.sh)에 기존의 크기·교차 관찰 기록 재검사를 추가했다. 버튼 전파와 크기 관찰에서 각각 6개 앱의 36단계를 다시 읽었다. 새 모바일 앱을 빌드하거나 새 OS 입력을 보내지 않았다. SIGKILL처럼 처리할 수 없는 신호에는 자동 종료를 보장하지 않는다.

Node 24.20.0으로 저장소 루트에서 실행한다. 두 번째 명령만 실제 Chrome을 연다.

```sh
node --test packages/cli/test/blank-close.test.mjs
node packages/cli/test/blank-close.test.mjs --chrome
node packages/cli/scripts/check-click.mjs spec/internal/evidence/j12-routed-click-2026-12-29/buttons --verify
node packages/cli/scripts/check-click.mjs spec/internal/evidence/j12-observers-2026-12-28 --verify observers
```
