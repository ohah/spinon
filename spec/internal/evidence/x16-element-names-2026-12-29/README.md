# X16 · 일반 요소 생성과 이름공간 회귀 검사

2026-12-29 · 0.1.0-draft · [SC-DOM-001](../../../0009-conformance-scenarios.md) · [실행 기록](../j10-element-names-2026-12-29/README.md)

[이전 묶음](../x16-create-element-ns-2026-12-29/README.md)에 일반 요소 생성과 이름공간 생성 결과를 추가했다. SC-DOM-001은 폴더 12개, 원본 936개, 비교 19개를 확인한다. 첫 Android 실행에서 열거 가능 여부가 바뀐 위치와 수정한 뒤의 첫 탭을 확인한다. 두 생성 함수에 대해 각자 Chrome 인수 개수와 Rspack의 iOS 입력 해시를 바꿔 재검사에서 거절되는지도 확인한다.

- [재현](replay.json)은 시나리오 14개, 폴더 73개, 파일 5,346개, 비교 92개로 종료 코드 0이다.
- [엄격 판정](strict.json)은 통과 31, 실패 2, 부분 3, 차단 5, 해당 없음 1로 종료 코드 2다. 모바일 기본 글꼴 차이, 입력, 비동기와 수명 주기 판정은 유지했다.

```sh
node tools/conformance/check.mjs --json
node tools/conformance/check.mjs --strict --json
node --test tools/conformance/check.test.mjs
```
