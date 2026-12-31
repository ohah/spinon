# D06 · 웹 화면을 수집하다 중단했을 때 Chrome 종료

2026-12-31 KST · 0.1.0-draft · [비교 계획](../../../../plan/d06-record-close.md) · [수집기](../../../../packages/cli/scripts/record-host.mjs) · [검사](../../../../packages/cli/test/record-close.test.mjs)

## Chrome으로 확인한 중단과 종료

macOS 26.5.1 arm64에서 Node 24.20.0, agent-browser 0.31.1과 Headless Chrome 159를 사용했다. 수집기는 임시 HTTP 서버에서 문서를 제공한다. 독립된 부모 프로세스가 명령 인자와 자식의 종료 결과, 세션 목록을 확인한다. 신호를 보낼 때는 실행 중인 전용 세션을 먼저 확인한다.

[변경 전 3990ad62b](chrome-before.log)에서 정상 실행과 쓰기 오류는 close가 반환된 직후 세션이 보였고 잠시 뒤 사라졌다. SIGINT와 SIGTERM에서는 닫기 요청이 없었고 관찰이 끝난 뒤에도 세션이 남아 부모가 닫았다. [변경 후](chrome-after.log) 네 경우는 모두 종료 직후 세션이 없고 서버가 새 연결을 거절했다. 닫기 요청은 각각 한 번이었다. 파일 위치에 디렉터리를 만들어 발생시킨 EISDIR와 두 신호의 종료 결과를 보존했다. 외부 정리는 필요 없었다.

```sh
node packages/cli/test/record-close.test.mjs --chrome
node --test packages/cli/test/record-close.test.mjs packages/cli/test/recorded-host.test.mjs
```

## 자동 회귀와 한계

명령 기록기로 [변경 전](before.log)과 [변경 후](after.log)를 대조했다. 18건 중 변경 전에는 한 건만 사전 기준을 충족했다. 실패 17건에는 세션 목록을 확인하지 않은 경우도 포함된다. [첫 수정의 취소 실패](cancel.log)에서는 여는 도중에 닫기 명령을 먼저 보내 세션이 뒤늦게 생겼다. 열기 응답을 받은 뒤 닫도록 수정했다.

변경 후 18건이 통과했다. opened와 closed는 명령 수, checks는 수집기의 세션 목록 조회 수, left는 부모가 확인한 남은 전용 세션 수다. 닫기 명령이 실패하거나 세션이 계속 남는 모형에서는 수집기가 실패해야 한다. 같은 이름의 기존 세션이 있거나 처음 목록을 읽지 못하면 열지 않는다. 이미 종료했거나 시작하지 않은 수집기에는 닫기 명령을 보내지 않는다.

- [입력 앱 수집 절차](../c20-validity-2026-12-31/README.md#재현)에서 웹을 다시 실행했다. React·Vue·Svelte와 Vite·Rspack의 여섯 조합 모두 종료 직후 세션이 없었다. 각 조합의 빌드 정보 한 건과 9단계별 화면, 상태, 접근성 트리를 [파일별 SHA-256](web.json)으로 기록했다. 총 168개 파일이 이전과 바이트 단위로 같았다.
- [이미지 크기 검사](../r01-image-dimensions-2026-12-31/README.md)와 [Android 표면 연결](../s11-android-attach-2026-12-31/README.md)의 과거 수집기 지문은 커밋 817afafbf와 대조했다. 종합 기록 전체가 같거나 지정한 표면 연결 기록을 재검사할 때만 당시 지문을 사용한다. 종합 기록을 한 바이트 늘리거나 표면 연결 기록의 도구 지문을 바꾸면 실패한다.
- 신호 처리는 공통 웹 수집기가 사용하는 세션에 적용한다. 닫기를 요청한 뒤 목록에 계속 남으면 3초를 기준으로 재확인을 중단한다. 각 명령의 응답을 기다리는 시간은 별도다. SIGKILL, 운영체제 종료, 브라우저 도구 자체의 고장은 보장하지 않는다. 모바일은 보관된 결과만 재검사했다.
