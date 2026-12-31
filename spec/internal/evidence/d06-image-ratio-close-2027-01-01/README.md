# 이미지 비율 기준을 읽은 전용 Chrome 종료

2027-01-01 · D06 · `0.1.0-draft` · [구현 전 기준](../../../../plan/d06-image-ratio-close.md) · [검사 명령](../../../../tools/css-reference/verify-image-ratio.mjs) · [공통 종료 절차](../../../../packages/cli/scripts/browser-session.mjs)

## 실패와 중단

macOS 26.5.1 arm64, Node 24.20.0에서 [종료 시험](../../../../tools/css-reference/agent-close.test.mjs)을 실행했다. 기준 커밋은 `3260544f0a49484f3c4a46be2ef36c5ebe722707`이다. 별도로 실행한 대역이 세션을 기록한 다음 첫 열기에 실패하거나, 명령을 받았지만 아직 응답하지 않은 시점에 검사기에만 신호를 보냈다. 다른 이름의 세션을 함께 반환해 이 세션을 닫으려 하면 시험이 실패하게 했다.

[변경 전](before.txt) 첫 열기 실패와 열기·화면 조회·좌표 측정 도중의 신호 세 건에서 세션 표시가 남았다. 좌표 해석 실패에서는 닫기를 호출했지만 목록을 확인하지 않았다. [변경 후](after.txt)에는 다섯 경우 모두 처음과 마지막에 목록을 확인하고 전용 세션만 닫았다. 응답을 기다리다 중단한 경우 다음 측정을 하지 않았다. 종료 신호와 명령 또는 해석 실패는 호출자에게 전달했다.

## 실제 브라우저

agent-browser 0.31.1, Chrome 159.0.8154.113에서 [명령 순서와 종료 상태](chrome.txt)를 기록했다. 임시 실행 파일은 호출을 설치된 agent-browser로 그대로 전달하고 전용 세션 이름과 명령 종류를 기록했다. 공유 기록에는 이름 대신 개수를 넣었다. `session`은 목록 확인이고, 닫은 직후 세션이 사라질 때까지 목록을 다시 확인할 수 있다.

| 실행 | 조건 | 검사기 결과 | 시작 전 | 닫기 호출 | 종료 후 |
| --- | --- | --- | --- | --- | --- |
| normal | 다섯 문서와 두 배율 | 0 | 0 | 1 | 0 |
| stop | 첫 열기가 돌아온 후 응답 전달을 1초 늦추고 검사기에만 SIGTERM 전달 | SIGTERM | 0 | 1 | 0 |
| error | 실제 첫 열기가 끝난 뒤 임시 실행 파일에서 종료 코드 3 전달 | 1 | 0 | 1 | 0 |

세 경우 모두 검사기가 끝난 직후와 외부 정리 절차가 끝난 뒤의 세션 수가 0이었다. 외부 절차에서 별도로 닫은 세션은 없다. 정상 경로의 [브라우저 결과](observations.txt)는 두 번 실행해 일치했다. 이미지 배치 5,016개 조합, 부모 기준 60개, 배율 2.625와 3에서 화면 경계 192개를 확인했다. 좌표와 계산식, 원래 입력과 기준 파일은 바꾸지 않았다.

## 다시 확인하는 명령

```sh
agent-browser session list --json
node tools/css-reference/verify-image-ratio.mjs
agent-browser session list --json
node --test --test-concurrency=1 tools/css-reference/agent-close.test.mjs tools/css-reference/pinned-close.test.mjs
```

대역과 보관 자료를 포함한 종료 시험 46건이 통과했다. 이 대조는 데스크톱 Chrome의 검사 수명에 한정한다. 강제 종료, 브라우저 자체가 종료 명령에 응답하지 않는 상황, 모바일 렌더링과 실기기 입력은 검증하지 않았다.
