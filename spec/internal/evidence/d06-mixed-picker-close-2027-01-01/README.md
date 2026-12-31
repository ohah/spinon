# D06 · 빈 문서와 파일 선택 검사 종료

2027-01-01 · [계획](../../../../plan/d06-mixed-picker-close.md) · [중단 전후의 명령 순서와 입력 지문](results.json)

두 수집기에서 열기 응답을 보류한 뒤 검사 프로세스에만 SIGTERM을 보냈다. 이전 코드로는 두 대역 모두 열기 한 번만 기록하고 세션이 남았다. 수정 후에는 열기 응답을 받은 다음 해당 이름으로 종료 명령을 보내고, 목록에서 사라진 것을 확인한다. 다른 이름은 건드리지 않는다.

## 웹에서 확인한 범위

macOS, Node 24.20.0, agent-browser 0.31.1, Chrome 159에서 실행했다. 아래 두 검사의 실제 Chrome 경로는 모바일 단계 바로 앞을 대역으로 막는다. 정상 실행의 자식 프로세스 코드 1은 이 경계에서 멈춘 결과다. 테스트는 웹 결과와 종료를 확인한 뒤에만 이 경계에 도달해야 통과한다. 중단 경로는 처음 신호로 종료해야 하며 모바일 단계에 진입하면 실패한다.

| 검사 | 정상 실행 | 응답을 기다리는 동안 보낸 신호 |
| --- | --- | --- |
| [빈 문서](../../../../packages/cli/scripts/check-mixed.mjs) | 두 독립 세션에서 트리 11개와 변경 번호 12개, 다음 단계 입력이 모두 기존 기록과 일치했다. | 열기 SIGTERM, 평가 SIGINT, 닫기 SIGHUP |
| [파일 선택](../../../../packages/cli/scripts/check-picker.mjs) | Vite·Rspack에서 대기, 함수 호출 거부, 취소, 262145바이트 거부, 262144바이트 선택을 확인했다. 매번 입력 값은 비었다. | 열기 SIGTERM, 평가 SIGINT, 첫 업로드 SIGHUP |

실제 Chrome 9건에 사용한 세션 10개가 모두 사라졌다. 첫 업로드를 중단한 경우에는 취소 단계의 화면까지 저장됐고 두 번째 업로드를 시작하지 않았다. 대역을 사용한 관련 종료 검사 65건과 예제 JavaScript 검사 83건도 통과했다.

```sh
node --test-name-pattern='^mixed ' packages/cli/test/blank-close.test.mjs --chrome
node --test-name-pattern='^picker ' packages/cli/test/local-web-close.test.mjs --chrome
node --test --test-concurrency=1 packages/cli/test/{blank-close,local-web-close,guard-close,dev-interrupt}.test.mjs
node packages/cli/scripts/check-mixed.mjs spec/internal/evidence/s08-ui-2026-12-28/empty --verify
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/s08-ui-2026-12-28 mixed
```

[기존 SC-UI-001](../s08-ui-2026-12-28/README.md)의 54개 파일 지문을 확인했다. 빈 문서 6회와 혼합 자식 순서 11항목, 앱 6개와 화면 18개를 다시 판정했다. 해당 보관본을 확인할 때는 당시의 [수집기 원문](../../../../packages/cli/scripts/dom/mixed-2026-12-28.mjs.txt)을 사용한다. 새 기록에는 새 수집기의 지문이 들어간다. [J07](../j07-picker-2026-12-28/README.md)의 실제 모바일 파일 선택이나 기기 권한을 이번에 다시 측정하지 않았다.
