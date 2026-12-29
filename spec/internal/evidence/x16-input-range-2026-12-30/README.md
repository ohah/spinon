# X16 · 앱이 지정한 선택과 이어진 입력

2026-12-30 KST · 0.1.0-draft · [검사 계획](../../../../plan/x16-input-range.md) · [시나리오](../../../0009-conformance-scenarios.md#sc-keyboard-001--한-줄-입력의-키보드와-enter-키) · [U06 원본](../u06-input-range-2026-12-30/README.md)

SC-KEYBOARD-001에서 한 줄 입력의 setSelectionRange 호출과 편집 결과를 재검사한다. 변경 전 앱은 버튼을 누르면 Missing을 보였고 변경 뒤에는 요청 범위를 표시했다. 일반 앱에서 포커스를 유지한 채 0, 7, 2, 9를 입력하면 a💙bc, a7bc, a27bc, a29가 순서대로 표시된다. [검사기](../../../../packages/cli/scripts/input-range/verify.mjs)는 두 번들러의 Chrome 기록과 모바일 화면을 대조한다. 한글 조합 중 보류와 종료 후 선택, 사용자가 옮긴 범위와 앱의 재요청은 편집기용 사본의 기록으로 확인한다.

[검사 전](../x16-attribute-names-2026-12-30/replay.json)에는 앱 지정 범위를 확인하는 명령이 없었다. [사본 검사](../../../../tools/conformance/check.test.mjs)에서 위치·방향, 이전 앱의 실패 표시, 후속 입력과 포커스, 조합과 재요청, 실행 파일과 화면 등 17가지를 하나씩 바꿨다. 지문과 내용 검사 모두 차이를 검출했다. 원래 바이트로 되돌린 뒤에는 통과했다. 읽기 전용 입력을 검사할 때는 기존 명령 두 개를 경로로 찾는다.

경로 1개와 설명 문서를 제외한 파일 225개, 명령 1개를 추가했다. 키보드 행은 경로 7개, 파일 1,594개, 명령 10개다. 나머지 13개 행은 직전 보고서와 같다. 전체 경로 83개에서 파일 7,258개와 명령 112개를 확인한다.

- [재현 결과](replay.json)의 종료 코드는 0이다.
- [엄격 판정](strict.json)의 종료 코드는 2다. 통과 31건, 실패 2건, 부분 3건, 판정 차단 5건, 해당 없음 1건이다. 모바일 기본 글꼴 이름이 Chrome과 달라 두 플랫폼의 CSS 비교는 계속 실패한다.
- 이 검사는 고정한 원본을 읽는다. 실기기, 다른 입력기, 모바일 JS의 동기 선택 조회와 선택 이벤트는 판정하지 않는다.

```sh
node --test tools/conformance/check.test.mjs
node tools/conformance/check.mjs --json
node tools/conformance/check.mjs --strict --json
```
