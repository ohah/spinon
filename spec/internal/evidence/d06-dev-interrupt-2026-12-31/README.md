# D06 · 개발 검사 명령 중단 후 Chrome과 서버 종료

2026-12-31 KST · 0.1.0-draft · [판정 계획](../../../../plan/d06-dev-interrupt.md) · [검사 코드](../../../../packages/cli/test/dev-interrupt.test.mjs) · [CI](../../../../tools/ci/README.md)

## 대상과 조건

[모듈 교체·청크 검사](../../../../packages/cli/scripts/check-hot.mjs)와 [Vue·Svelte 개발 검사](../../../../packages/cli/scripts/check-framework-dev.mjs)의 웹 단계에서 수집기 프로세스에만 신호를 보냈다. macOS 26.5.1 arm64, Node 24.20.0, agent-browser 0.31.1과 Headless Chrome 159를 사용했다.

- 명령을 기록하는 대역과 첫 프레임을 보류한 로컬 HTTP 서버에서 [a4a84c6ce의 두 명령](before.log)은 8건 모두 실패했다. 검사 프로세스에는 원래 신호가 전달됐으나 1.2초 안에 서버 종료 응답이 없었다. 열기를 시작한 여섯 경우 모두 close 명령이 없어 시험 도구가 서버를 대신 정리했다. 이 대조군에서 실제 Chrome은 열지 않았다.
- [종료 처리](../../../../packages/cli/scripts/dev-interrupt.mjs)를 추가한 뒤 [같은 8건](after.log)에서 서버가 모두 SIGINT를 받았다. 열기 전에는 브라우저 호출이 없었다. 나머지는 같은 이름에 close를 한 번 보냈다. 신호를 받으면 대기와 웹 청크 조회를 중단하고 저장, 서버 종료, 브라우저 닫기를 각각 시도한 뒤 첫 신호를 다시 전달한다. 동기 명령이 진행 중이면 반환할 때까지 신호 처리가 늦어질 수 있다.
- [실제 Chrome과 시험 서버](chrome.log)는 두 명령 각각에 대해 버튼이 있는 문서를 확인했다. 열기 응답을 수집기에 돌려주기 전에는 SIGTERM을, 돌려준 뒤에는 SIGINT를 보냈다. 네 경우 모두 종료한 세션이 목록에서 사라졌으며 새 HTTP 연결도 거절됐다. 시험 도구가 대신 종료한 세션은 없었다.

```sh
node --test packages/cli/test/dev-interrupt.test.mjs packages/cli/test/hot-close.test.mjs packages/cli/test/refresh.test.mjs packages/cli/test/web-touch.test.mjs
node packages/cli/test/dev-interrupt.test.mjs --chrome
```

첫 명령은 저장과 종료 실패 등 기존 검사를 포함해 34건을 통과했다. 두 번째 명령은 Chrome을 쓰는 별도 로컬 검사다. 로그는 각 검사에서 출력한 JSON 진단 행을 발췌했다.

## 실제 개발 서버 대조

- [중단 8건](interrupt.log)은 두 수집기의 웹 첫 단계에서 Vite와 Rspack 각각의 hot·chunks·Vue·Svelte를 실행했다. Svelte만 웹과 해당 프레임워크를 선택한 임시 사본으로 실행했다. 명령을 전달하는 도구가 같은 세션에서 추가 또는 저장 버튼과 Chrome 버전을 읽고, 열기 응답을 반환하기 전에 수집기에 신호를 보냈다. Vite는 SIGINT, Rspack은 SIGTERM이다. 모든 실행에서 같은 이름으로 한 번 닫았고 원래 신호로 종료했다.
- [정상 종료 8건](success.log)은 임시 사본에서 플랫폼 반복 대상을 웹으로 한정하고 Vue와 Svelte를 각각 실행했다. 두 번들러에서 모듈 교체·청크·Vue·Svelte의 단계별 검사를 마치고 정상 종료했다. 정상 실행과 중단 실행 모두 각 실행 뒤 해당 세션이 목록에서 사라지고 로컬 개발 주소가 새 연결을 거절하는지 확인했다.
- 모바일 입력, 터미널에서 프로세스 그룹 전체에 보낸 신호와 SIGKILL은 확인하지 않았다. 이 결과는 잘못된 외부 브라우저 응답이나 종료 요청에 응하지 않는 개발 서버에서 세션이 정리된다는 보장을 포함하지 않는다.
