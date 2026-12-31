# D06 · 빈 문서에서 Chrome을 열고 종료하는 순서

2026-12-31 KST · 0.1.0-draft · [사전 기준](../../../../plan/d06-blank-browser.md) · [수집기](../../../../packages/cli/scripts/blank-browser.mjs) · [종료 검사](../../../../packages/cli/test/blank-close.test.mjs)

## 문제와 수정

기준 51d764b35의 [DOM](../../../../packages/cli/scripts/check-dom.mjs)과 [CSS 진단](../../../../packages/cli/scripts/check-css-diagnostics.mjs)은 about:blank를 동기 명령으로 열었다. 정상 반환과 예외에는 finally가 실행됐지만 검사 프로세스에만 종료 신호를 보내면 실행 중인 명령이 남고 닫기 요청이 빠졌다. [수정 전 명령 모형](before.jsonl)의 첫 네 행에 각각 전용 이름 하나가 남았다. 이 자료는 실제 Chrome이 남는 빈도를 나타내지 않는다.

수정 후에는 임의의 전용 이름이 사용 중인지 먼저 확인한다. 열기나 조회 중 종료 신호를 받아도 이미 실행한 명령의 반환을 기다린다. 전용 이름을 닫고 목록에서 사라졌는지 확인한다. 응답 후 3초 동안 남아 있는 경우에 한해 한 번 더 닫는다. 명령 하나의 제한 시간은 30초다. 조회와 정리에서 모두 오류가 나면 두 원인을 남긴다. 중단한 단계의 결과를 저장하지 않는다.

## 대조 결과

- [명령 모형](after.jsonl)은 DOM과 CSS 진단의 열기·조회 중단, 배율 변경, 종료 대기 중 추가 신호, 조회와 종료의 동시 실패, 잘못된 목록, 이름 충돌과 재시도에 대한 10개 검사다. 기본 세션과 무관한 기존 이름에는 닫기 명령을 보내지 않았다.
- [실제 Chrome 159](chrome.jsonl)에서 agent-browser 0.31.1의 열기 응답 직전 SIGTERM, 첫 조회 응답 직전 SIGINT를 부모에게만 보냈다. 두 진입점에서 각각 원래 신호로 종료했고, 시험 도구가 사후 정리하기 전 목록에 전용 세션이 없었다. 결과의 remaining은 해당 실행에서 연 이름 중 남아 있는 수다.
- DOM 정상 경로의 배율 1, 2.625, 3은 매번 이전 세션이 사라진 다음 새 이름을 사용했다. 마지막 행의 종료 코드 1은 세 자료를 저장한 뒤 시험용 CLI가 앱 빌드 진입점에서 의도적으로 멈춘 결과다. 앱 빌드 성공을 뜻하지 않는다.
- CSS 진단 수집기를 별도로 정상 실행했다. 60회 CLI 결과와 Chrome 2회 조회가 [기존 두 기록](../s08-css-diagnostic-2026-12-28/README.md)과 바이트 단위로 일치했다. 네 JSON의 SHA-256은 `02cf197b36d79eb49356813235df87153226671cd91f5cd967aec584e767d11c`다.

## 재현

Node 24.20.0에서 저장소 루트 기준으로 실행한다. CI에서는 첫 명령을 다른 브라우저 수명 검사와 함께 실행한다. 실제 Chrome은 두 번째와 세 번째 명령에서만 사용한다.

```sh
node --test packages/cli/test/blank-close.test.mjs
node packages/cli/test/blank-close.test.mjs --chrome
out=$(mktemp -d)
node packages/cli/scripts/check-css-diagnostics.mjs "$out/diag"
node packages/cli/scripts/check-css-diagnostics.mjs "$out/diag" --verify
for name in first second; do
  cmp "$out/diag/$name.json" "spec/internal/evidence/s08-css-diagnostic-2026-12-28/$name.json"
done
agent-browser session list --json
```

네이티브 앱과 보안 컨텍스트를 쓰는 입력 검사의 경로는 바꾸지 않았다. SIGKILL, 브라우저 명령 자체의 비정상 종료 뒤에 늦게 생성되는 세션, OS 강제 중단, 실기기 회귀는 확인 범위 밖이다.
