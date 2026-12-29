# X16 · 선택 변경 알림과 커서 위치

2026-12-30 KST · 0.1.0-draft · [사전 기준](../../../../plan/u06-selection-events.md#적합성) · [시나리오](../../../0009-conformance-scenarios.md#sc-keyboard-001--한-줄-입력의-키보드와-enter-키) · [실행 원본](../u06-selection-events-2026-12-30/README.md)

[직전 보고서](../x16-editor-input-2026-12-30/replay.json)에서 SC-KEYBOARD-001에 경로 한 개와 파일 227개, 검사 한 개를 더했다. 해당 행은 경로 10개, 파일 2,428개와 검사 13개다. 나머지 13개 행의 입력과 결과는 두 모드에서 각각 직전과 일치했다.

[훼손 검사](../../../../tools/conformance/check.test.mjs)에서 이전 앱과 새 앱의 알림 순서와 횟수, 최종 문자열과 위치, 첫 관찰과 안정된 상태, 앱 원본과 화면, 실행 파일 및 시험 코드 표시를 21가지로 바꿨다. 각 사본에서 [내용 검사](../../../../packages/cli/scripts/selection-events/verify.mjs)와 파일 지문 검사가 차이를 감지했다. 원본을 복구한 뒤 다시 통과했다.

- `node tools/conformance/check.mjs --json`은 [재현 결과](replay.json)를 출력하고 0으로 끝났다. 전체 경로 86개, 파일 8,092개, 검사 명령 115개다.
- `node tools/conformance/check.mjs --strict --json`은 [엄격 결과](strict.json)를 출력하고 2로 끝났다. 통과 31건, 실패 2건, 부분 3건, 판정 차단 5건, 해당 없음 1건이다. 두 모바일 환경의 기본 글꼴 이름 차이가 남아 있다.

기록 재현은 새 기기 실행을 포함하지 않는다. 두 이벤트의 상대 순서와 플랫폼별 선택 방향, 실기기에서의 입력은 [비교 범위](../../0109-document-controls.md#선택-변경-알림)에 따라 구분한다.
