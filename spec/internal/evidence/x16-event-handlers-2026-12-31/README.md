# X16 · 이벤트 처리기와 회수 기록 비교

2026-12-31 KST · 0.1.0-draft · [사전 기준](../../../../plan/x16-event-handlers.md) · [원본](../j12-event-handlers-2026-12-31/README.md) · [직전 결과](../x16-html-sessions-2026-12-31/README.md)

SC-EVENT-001의 다섯 번째 입력이다. [세션 검사](../../../../packages/cli/scripts/element-types/verify.mjs)가 Chrome 관찰, 기기별 실행, 실행 파일 표와 Node 기록을 확인한다. [처리기 검사](../../../../packages/cli/scripts/element-types/verify-handlers.mjs)에서 세 대상별 이름의 순서를 고정하고 321개 행의 접근자·호출·취소, 수신자, 대입한 값, 교체와 해제 순서를 대조한다. 문서와 전역에 직접 전송한 경우의 순서도 구분한다.

- Android와 iOS에서 각각 기본 세션 네 번과 검사 전용 세션 한 번의 기록을 확인했다. 실행 파일 네 개의 해시가 서로 다르고 강제 회수 기호와 검사 문자열이 검사 전용 파일에만 있는지 확인했다. [회수 기록 검사](../../../../spikes/js-compat/verify-listeners.mjs)는 플랫폼마다 처리기 24회와 일반 리스너 24회, 렌더러 유지와 해제 한 번을 확인한다.
- [회귀 검사](../../../../tools/conformance/check.test.mjs)는 적용 전 837c3a5be에서 새 입력을 찾지 못했다. 등록 후 원본과 공백을 바꿔 직렬화한 값이 통과했다. 새 입력에서 세션 삭제와 인수 변경 2건, 바이너리 표 변경 5건, 관찰·실행 기록 변경 19건, 실패 집계 변경 1건을 거부했다. 관찰값을 바꿀 때는 연결된 해시도 다시 계산했다. [전후 검사](node.log)에 처음 실패한 항목과 변경 후 결과를 남겼다.
- [일반 재현](replay.json)의 종료 값은 0, [엄격 판정](strict.json)은 2였다. 전체 113개 경로에서 파일 13,361개와 검사 195개를 확인했다. 두 모드의 14개 시나리오 행은 모두 같았다. 이번에 자료를 추가한 행은 5개 경로, 파일 155개, 검사 5개다. 다른 13개 행과 플랫폼별 판정은 직전 결과와 같다.
- 통과 31개, 실패 2개, 부분 검증 3개, 판정 차단 5개, 비대상 1개다. SC-CSS-001에서 모바일의 기본 글꼴 이름이 달라 전체 적합성은 미충족이다. 이 비교는 기존 자료를 읽는다. 원본 바이너리의 재생성, 새 Chrome과 기기 실행, OS 입력과 실제 기기에서의 메모리 회수는 이번 재검사에 포함하지 않았다.

저장소 루트에서 Node 24.20.0과 고정한 의존성으로 다음 명령을 실행한다.

```sh
node packages/cli/scripts/element-types/verify.mjs handlers spec/internal/evidence/j12-event-handlers-2026-12-31
node --test tools/conformance/check.test.mjs
node tools/conformance/check.mjs --json
node tools/conformance/check.mjs --strict --json
```
