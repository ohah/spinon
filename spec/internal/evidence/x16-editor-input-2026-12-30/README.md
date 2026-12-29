# X16 · 편집 이벤트와 네이티브 조합 기록

2026-12-30 KST · 0.1.0-draft · [사전 기준](../../../../plan/j12-editor-input.md#x16에-연결하기-전) · [시나리오](../../../0009-conformance-scenarios.md#sc-keyboard-001--한-줄-입력의-키보드와-enter-키) · [실행 원본](../j12-editor-input-2026-12-30/README.md)

[직전 보고서](../x16-selection-read-2026-12-30/replay.json)의 키보드 행에 편집기 경로 한 개와 파일 445개, 검사 한 개를 추가했다. 새 행은 경로 9개, 파일 2,201개와 검사 12개다. 나머지 13개의 입력과 결과는 그대로다.

[훼손 검사](../../../../tools/conformance/check.test.mjs)에서는 합성 이벤트 전달, 편집기와 앱 값, 전파 중단과 처리 횟수, 조합 전후의 선택, 초기 실패 표본과 실행 파일 등을 22가지로 바꿨다. 각각 [내용 검사](../../../../packages/cli/scripts/editor-input/verify.mjs)와 파일 지문 검사가 변경을 감지했다. 원본을 복원한 뒤 검사가 통과했다.

기존 클릭 앱과 한 줄 선택 기록은 원본 빌드 지문을 확인한 경우에만 당시 소스와 비교한다. SC-ASYNC-001의 옛 모바일 개발 앱은 새 React 어댑터로 재빌드할 때 JS 크기가 9바이트 달라졌다. [재빌드 도구](../../../../packages/cli/scripts/async/verify.mjs)의 임시 패키지에 이전 어댑터를 복원해 두 번들러와 세 플랫폼에서 기존 파일과 모듈을 확인했다. 이전 화면과 기대값을 변경하지 않았다.

전체는 경로 85개, 파일 7,865개, 검사 명령 114개다. [재현](replay.json)의 종료 코드는 0이며 [엄격 판정](strict.json)은 2다. 통과 31건, 실패 2건, 부분 3건, 판정 차단 5건, 해당 없음 1건이다. 두 모바일 환경의 기본 글꼴 이름 차이는 남아 있다.

```sh
node --test tools/conformance/check.test.mjs
node tools/conformance/check.mjs --json
node tools/conformance/check.mjs --strict --json
```
