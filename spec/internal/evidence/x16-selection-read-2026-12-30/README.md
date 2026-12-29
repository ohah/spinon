# X16 · 입력값과 선택 위치의 재검사

2026-12-30 KST · 0.1.0-draft · [사전 판정](../../../../plan/u06-selection-read.md#x16에-연결하기-전) · [시나리오](../../../0009-conformance-scenarios.md#sc-keyboard-001--한-줄-입력의-키보드와-enter-키) · [수집 원본](../u06-selection-read-2026-12-30/README.md)

SC-KEYBOARD-001에 앱에서 읽은 선택 위치를 추가했다. [직전 보고서](../x16-input-range-2026-12-30/replay.json)의 7개 경로, 파일 1,594개와 명령 10개에 새 경로 하나와 파일 162개, 검사 명령 하나가 늘었다. 다른 13개 시나리오의 결과와 검사 대상은 같다.

[훼손 검사](../../../../tools/conformance/check.test.mjs)는 임시 사본에서 웹 방향과 커서, 변경 전 Missing 표시, 화살표 이동과 앱의 편집 횟수, 조합을 끝낸 두 표본의 순서, 사용자 선택 유지와 재요청, 화면과 실행 패키지 등 21가지를 개별 변경했다. [파일 지문](../../../../tools/conformance/records.json)과 [내용 검사](../../../../packages/cli/scripts/selection-read/verify.mjs)가 각 변경을 거부했다. 복원한 사본은 통과했다. 기존 앱의 선택 요청 실험은 원래 경로와 명시적으로 지정한 기록 사본에만 수집 당시 편집기 지문을 적용한다.

전체는 경로 84개에서 설명 문서를 제외한 파일 7,420개, 검사 명령 113개를 사용한다. [재현 결과](replay.json)의 종료 코드는 0이다. [엄격 판정](strict.json)은 2다. 통과 31건, 실패 2건, 부분 3건, 판정 차단 5건, 해당 없음 1건이다. 두 모바일 기본 글꼴 이름이 Chrome과 다른 문제는 남았다.

```sh
node --test tools/conformance/check.test.mjs
node tools/conformance/check.mjs --json
node tools/conformance/check.mjs --strict --json
```
