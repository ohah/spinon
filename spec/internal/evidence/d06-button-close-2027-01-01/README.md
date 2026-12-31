# D06 · 버튼 개발 검사 후 Chrome과 서버 종료

2027-01-01 · [계획](../../../../plan/d06-button-close.md) · [수집기](../../../../packages/cli/scripts/guard/dev.mjs) · [회귀 검사](../../../../packages/cli/test/guard-close.test.mjs) · [측정 결과](results.json)

이전 수집기에 대역으로 열기 응답을 늦추고 SIGINT를 보냈다. 검사 프로세스가 종료됐을 때 개발 서버가 중단 요청을 받지 못했고 열어 둔 세션도 남았다. 이제 [공통 세션 관리](../../../../packages/cli/scripts/browser-session.mjs)가 열기 전부터 신호를 받고 개발 서버에도 중단을 알린다. 열기를 요청했다면 해당 세션만 닫고 목록에서 빠질 때까지 확인한다. 관찰과 종료가 모두 실패하면 두 오류를 함께 보고한다.

## 실제 Chrome의 정상 종료와 중단

macOS에서 Node 24.20.0, agent-browser 0.31.1, Chrome 159.0.8154.113으로 확인했다. 저장소 루트에서 다음과 같이 새 결과 경로를 지정한다.

```sh
node packages/cli/scripts/guard/dev.mjs "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" "$out"
node --test packages/cli/test/guard-close.test.mjs
node packages/cli/scripts/guard/document.mjs spec/internal/evidence/s08-button-taps-2026-12-29 --verify
```

- Vite와 Rspack, 단일과 청크, 기본값과 browser를 조합한 여덟 실행 모두 별도 세션이었다. 일반 탭에서 처음 버튼을 한 번 호출했다. 접촉 중 버튼을 교체하면 기본값은 새 버튼을 호출하지 않고 browser는 한 번 호출했다.
- 여덟 번 모두 닫기 응답 직후 첫 목록에 세션 한 개가 남았다. 다음 조회에서 0개가 된 것을 확인한 뒤 다음 설정을 시작했다. `sessionsAtLists`는 각 목록 조회 시점의 전체 개수다. 수집기의 종료 기준은 이번에 연 이름이 사라졌는지 여부다.
- 별도 세 번은 실제 agent-browser를 실행한 뒤 응답을 수집기에 돌려주기 직전에 보류했다. 열기에서 SIGINT, 스냅샷에서 SIGHUP, 닫기에서 SIGTERM을 수집기에만 보냈다. 응답을 풀자 세 경우 모두 닫기 명령을 한 번만 보냈고 전용 세션이 사라졌다. 개발 서버 주소가 연결을 거부했고 원래 신호로 종료했다. 정상 경로를 포함해 세션 이름 11개가 모두 달랐다.
- 대역은 서버 준비 중 중단, 세 단계의 중단, 열기 실패, 관찰과 닫기의 동시 실패, 목록 형식 오류를 포함한 일곱 경우를 통과했다. 관련 종료 검사 57건과 예제 JS 83건도 통과했다.

[이전 버튼 비교](../s08-button-taps-2026-12-29/README.md)를 재검증할 때는 당시의 [수집기 원문](../../../../packages/cli/scripts/guard/terminal/dev-2026-12-29.mjs.txt)을 기존 입력 지문과 대조한다. 이전 기록을 변경하지 않고 두 번들러 각각 35단계와 개발 서버 여덟 결과를 다시 판정했다. 새 기록에는 현재 수집기의 지문을 쓴다.

이번 측정은 데스크톱 Chrome의 개발 서버와 접촉 에뮬레이션에 한정한다. SIGKILL, 전원 차단, 실제 모바일 기기의 터치나 전체 D06 완료는 판정하지 않는다.
