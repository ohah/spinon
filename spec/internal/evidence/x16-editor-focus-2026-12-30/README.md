# X16 · 입력 포커스와 이동 상대

2026-12-30 KST · 0.1.0-draft · [비교 계획](../../../../plan/j12-editor-focus.md) · [시나리오](../../../0009-conformance-scenarios.md#sc-keyboard-001--한-줄-입력의-키보드와-enter-키) · [앱 실행](../j12-editor-focus-2026-12-30/README.md)

[이전 결과](../x16-direction-2026-12-30/replay.json)에서 SC-KEYBOARD-001의 입력에 경로 1개, 파일 373개와 검사 1개를 추가했다. 현재 이 행은 경로 12개, 파일 2,960개와 검사 15개다. 다른 13개 행의 입력과 결과는 두 모드에서 모두 직전과 일치했다.

[기록 사본 시험](../../../../tools/conformance/check.test.mjs)은 이전 두 앱의 관찰과 중간 앱의 이동 상대, 웹의 활성 요소, 모바일 입력의 활성 여부와 실제 값, 문서 전파와 앱 처리기, iOS 메뉴와 캡처, 소스·실행 파일과 시험 코드 여부를 26가지로 바꿨다. 파일 지문과 [내용 검사](../../../../packages/cli/scripts/editor-focus/verify.mjs)가 서로 독립적으로 차이를 감지했다. 원본으로 복원한 후 다시 통과했다. 같은 검사 절차를 쓰는 [선택 방향 검사](../x16-direction-2026-12-30/README.md)의 22가지도 대조했다.

- `node tools/conformance/check.mjs --json`은 [재현 보고서](replay.json)를 출력하고 0으로 끝났다. 14개 시나리오, 경로 88개, 파일 8,624개와 명령 117개다.
- `node tools/conformance/check.mjs --strict --json`은 [엄격 보고서](strict.json)를 출력하고 2로 끝났다. 통과 31건, 실패 2건, 부분 3건, 판정 차단 5건, 해당 없음 1건이다. 두 모바일의 기본 글꼴 이름 차이가 남아 있다.

검사기는 저장한 앱 기록을 재검사한다. 실기기와 키보드 순회, 스크립트 이동은 이 결과로 판정하지 않는다.
