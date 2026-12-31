# D06 · CSS 기준 수집용 Chrome 세션 정리

2027-01-01 KST · [구현 전 기준](../../../../plan/d06-css-capture-close.md) · [세션 관리](../../../../tools/css-reference/agent-session.mjs)

## 재현과 수정

- [변경 전](before.txt)에는 열기 또는 뷰포트 설정 명령이 늦게 응답할 때 CSS 검사 프로세스에 SIGTERM을 보내면 동기 호출의 finally가 실행되지 않았다. 일곱 명령 모두 시험용 브라우저 로그가 returned에서 끊겼다. 이 시험은 응답 지연을 통제한 재현이며 평소 발생 빈도를 측정하지 않는다.
- 이제 [공통 세션](../../../../packages/cli/scripts/browser-session.mjs)이 매번 전용 이름을 정하고 시작 전에 목록을 확인한다. 열기 또는 첫 설정을 보낸 뒤에는 중단이 들어와도 응답을 기다린 다음 그 세션을 닫고 목록에서 사라진 것을 확인한다. 임시 파일 정리를 마친 뒤 원래 신호를 전달한다. 화면 순서가 바뀌지 않도록 절대 위치 페이지를 차례로 방문한다. 이전 명령의 시간과 출력 크기 한도를 유지한다.
- [자동 검사](../../../../tools/css-reference/agent-close.test.mjs)는 열기·설정 중단 일곱 경우, 관찰 중 신호 두 경우와 실패 네 경우를 확인한다. [로컬 결과](tests.txt)는 새 13건과 기존 검사를 합해 134건이다. 시작·종료 실패나 잘못된 JSON을 성공으로 바꾸지 않는다.

## 실제 Chrome 확인

Node 24.20.0, agent-browser 0.31.1, macOS의 Chrome 159에서 [일곱 명령의 결과](chrome.json)가 모두 기존 자료와 일치했다. 실행할 때마다 바로 전과 후의 세션 목록은 비어 있었다. 수집용 출력 폴더를 넘기지 않고 비교만 했다.

[중단 기록](signals.jsonl)은 실제 실행 파일을 호출하는 중간 명령에서 open, set 또는 eval의 응답을 받은 직후 반환을 보류한 결과다. 새 이름이 목록에 하나만 추가된 것을 확인하고 CSS 검사 프로세스에만 신호를 보냈다. 응답 전달을 재개한 뒤 close와 목록 조회가 순서대로 실행됐고 남은 세션은 0개였다. SIGTERM, SIGHUP, SIGINT를 각각 확인했다. 강제 종료와 호스트 장애, 다른 수집 경로 및 실기기의 동작은 이 근거로 판정하지 않는다.

저장소 루트에서 다음과 같이 실행한다. 마지막 반복문은 실제 Chrome을 연다.

```sh
node --test tools/css-reference/agent-close.test.mjs
for name in line-breaks text-transform page-scroll scroll-boxes root-html-color-filters root-html-clip-path absolute-boxes
do
  agent-browser session list --json
  node "tools/css-reference/verify-$name.mjs"
  agent-browser session list --json
done
```
