# D06 · CSS 검사 종료 시 개발 서버와 Chrome 회수

2026-12-31 · 0.1.0-draft · [계획](../../../../plan/d06-css-browser.md) · [검사 명령](../../../../packages/cli/scripts/check-css-counter.mjs) · [중단 검사](../../../../packages/cli/test/dev-interrupt.test.mjs)

`5e539bddf`의 CSS 수집기에만 종료 신호를 보냈다. 일반 오류가 발생할 때 실행되던 정리 코드가 이 경우에는 실행되지 않았다. 서버가 종료 신호를 받지 못했고 브라우저 열기를 시작한 세 경우 모두 닫기 요청이 없었다. 별도로 열기와 닫기에서 모두 오류를 반환하면 닫기 오류만 남았다.

웹 검사는 [개발 검사 공통 처리](../../../../packages/cli/scripts/dev-interrupt.mjs)를 사용한다. 열기 응답 직후와 다음 작업 대기 중에 중단을 반영한다. 서버에 SIGINT를 보내는 작업과 해당 이름의 브라우저를 닫는 작업을 모두 시작하고 두 결과를 기다린다. 중단된 경우 원래 신호로 종료한다. 신호 없이 검사와 종료가 모두 실패한 경우에는 두 오류를 함께 전달한다.

## Node 24.20.0과 명령 기록기

[수정 전](before.jsonl)에는 다섯 검사가 실패했고 [수정 후](green.jsonl) 모두 통과했다. 작은 로컬 서버가 첫 문서 프레임을 보내지 않고 대기한다. 명령 기록기는 Chrome을 실행하지 않는다. 수정 전 서버의 종료 기록이 없는 경우 1.2초를 기다린 뒤 시험 도구가 정리했다.

| 검사 명령에 보낸 신호 | 시점 | 수정 후 브라우저 명령 | 서버가 받은 신호 |
| --- | --- | --- | --- |
| SIGTERM | 서버 준비 전 | 없음 | SIGINT |
| SIGINT | 열기 중 | 열기, 닫기 | SIGINT |
| SIGHUP, SIGTERM 각각 | 스타일 확인 뒤 | 한 번 열고 같은 이름 한 번 닫기 | SIGINT |
| 없음 | 열기와 닫기 모두 실패 | 두 명령 오류를 각각 확인 | SIGINT |

## 실제 Chrome 159와 agent-browser 0.31.1

[중단 결과](live.jsonl)는 대기 중 SIGINT와 열기 응답을 보류한 상태의 SIGTERM을 각각 기록한다. CSS 검사가 소유한 이름으로 버튼과 브라우저 버전을 확인한 뒤 중단했다. 시험 도구가 대신 닫기 전에 전용 세션이 목록에서 사라졌고 로컬 서버에 다시 연결하면 ECONNREFUSED가 반환됐다. 이 검사는 작은 서버와 빌드 대역을 사용한다.

[정상 종료](normal.jsonl)는 실제 Vite와 Rspack 개발 서버에서 실행했다. 각각 0회, 1회, 2회, 비활성화 뒤 추가 탭의 문서 상태와 화면 파일 네 개를 확인했다. 각 실행에서 기록한 22개 명령은 모두 하나의 전용 세션을 사용했다. 마지막 명령은 닫기였다. 세션이 사라지고 개발 서버 연결이 거절되는 것까지 확인했다. 화면 픽셀의 일치, 모바일과 운영체제 강제 종료는 판정하지 않았다.

```sh
node --test packages/cli/test/dev-interrupt.test.mjs packages/cli/test/hot-close.test.mjs
node packages/cli/test/dev-interrupt.test.mjs --chrome
node packages/cli/scripts/check-css-counter.mjs "$out/vite" vite web
node packages/cli/scripts/check-css-counter.mjs "$out/rspack" rspack web
```

마지막 두 명령은 빈 상위 경로 `out`을 사용한다. 로컬에서 `AGENT_BROWSER_BIN`으로 명령 인수를 기록한 뒤 그대로 전달했다. 이번에 실행한 종료 관련 다섯 테스트 파일의 64개 검사와 실제 Chrome 중단 검사 6개에는 이전 모듈 교체와 프레임워크 검사도 포함된다.
