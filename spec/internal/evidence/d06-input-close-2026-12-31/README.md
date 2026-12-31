# D06 · 필수 입력과 유효성 기준 수집을 마칠 때 Chrome 종료

2026-12-31 · 0.1.0-draft · [비교 계획](../../../../plan/d06-input-close.md) · [입력 기준 수집](../../../../packages/cli/scripts/input-reference.mjs) · [종료 검사](../../../../packages/cli/test/input-close.test.mjs)

macOS 26.5.1 arm64, Node 24.20.0에서 두 명령을 별도 프로세스로 실행했다. 열기 요청이 세션을 만든 뒤 그 응답을 보내기 전에 수집기만 SIGTERM으로 중단했다. 정상 저장과 출력 파일이 이미 있어서 거절하는 경우도 대조했다.

- [변경 전](before.log) 2f3db5a0b의 두 수집기는 정상 저장과 쓰기 오류에서는 세션을 닫았다. 명령 기록기에서 중단한 두 경우는 close 요청이 없었고 각각 세션 하나가 남았다. 이 기록은 모의 명령으로 재현했다.
- [변경 뒤](after.log)에는 6건 모두 해당 실행의 세션 한 개만 닫았다. 중단한 경우 결과를 쓰지 않고 첫 종료 신호가 부모에게 전달됐다. 기존 파일이 있으면 EEXIST와 파일 원문을 보존했다.
- [실제 Chrome](chrome.log)에서는 agent-browser 0.31.1과 Headless Chrome 159를 사용했다. 첫 줄과 마지막 줄은 전체 실행 전후의 세션 목록이다. 6건을 차례로 실행해 매번 해당 세션이 목록에서 사라진 것을 확인했다. 관찰 부모의 추가 정리는 없었다.

기존 data URL의 표준 모드 빈 문서를 [공통 웹 수집기](../d06-record-close-2026-12-31/README.md)의 임시 루프백 서버에서 제공한다. 관찰 함수는 유지했다. 정상 저장한 [필수 여부 72종](../c20-required-2026-12-31/chrome.json)과 [유효성 27종](../c20-validity-2026-12-31/chrome.json)을 각각 기존 Chrome 출력과 바이트 단위로 비교했다. 기존 앱 18개씩의 화면 108개와 162개는 보관한 기록을 재검사했다.

## 재현

CI는 첫 명령을 사용한다. 로컬에서 실제 브라우저로 확인할 때는 두 번째 명령을 실행한다. 외부에서 브라우저가 강제로 종료되거나 SIGKILL로 수집기 자체가 사라진 경우의 정리는 보장하지 않는다.

```sh
node --test packages/cli/test/record-close.test.mjs packages/cli/test/input-close.test.mjs
node packages/cli/test/input-close.test.mjs --chrome
```
