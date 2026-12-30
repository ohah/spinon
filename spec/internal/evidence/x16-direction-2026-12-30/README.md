# X16 · 선택 방향과 편집기 응답

2026-12-30 KST · 0.1.0-draft · [비교 계획](../../../../plan/u06-direction.md) · [시나리오](../../../0009-conformance-scenarios.md#sc-keyboard-001--한-줄-입력의-키보드와-enter-키) · [실행 원본](../u06-direction-2026-12-30/README.md)

[이전 기록](../x16-selection-events-2026-12-30/replay.json)에서 SC-KEYBOARD-001에 경로 한 개, 파일 159개와 검사 한 개를 더했다. 현재 이 행은 경로 11개, 파일 2,587개, 검사 14개다. 다른 13개 행의 입력과 결과는 두 실행 모두 직전 기록과 같다.

[훼손 검사](../../../../tools/conformance/check.test.mjs)는 이전 두 앱에서 사라졌던 방향과 알림 횟수, 현재 앱의 요청 직후와 다음 조회, 두 알림의 중복과 누락, 활성 입력, 교체 뒤의 실제 값, 앱에 표시한 값과 선택 위치, 화면 자료와 실행 파일을 포함해 22가지로 기록 사본을 바꿨다. 파일 지문과 [내용 검사](../../../../packages/cli/scripts/selection-direction/verify.mjs)가 모두 차이를 감지했다. 원본은 통과했다.

- `node tools/conformance/check.mjs --json`은 [재현 결과](replay.json)를 출력하고 0으로 끝났다. 14개 시나리오에 경로 87개, 파일 8,251개와 명령 116개가 포함된다.
- `node tools/conformance/check.mjs --strict --json`은 [엄격 결과](strict.json)를 출력하고 2로 끝났다. 통과 31건, 실패 2건, 부분 3건, 판정 차단 5건, 해당 없음 1건이다. 두 모바일 호스트의 기본 글꼴 이름 차이가 남았다.

재현 검사는 보관한 실행의 일관성을 검사한다. 화면에 연결한 실제 기기에서의 입력과 조합 검증은 포함하지 않는다.
