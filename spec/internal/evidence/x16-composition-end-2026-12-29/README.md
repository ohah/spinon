# X16 · 조합 종료와 키보드 재검사

2026-12-29 · 0.1.0-draft · [계획](../../../../plan/x16-composition-end.md) · [SC-KEYBOARD-001](../../../0009-conformance-scenarios.md#sc-keyboard-001--한-줄-입력의-키보드와-enter-키)

## 추가된 검사

[이전 묶음](../x16-attribute-namespace-2026-12-29/README.md)에 [조합 종료 전후의 원본](../u06-composition-end-2026-12-29/README.md) 152개를 연결했다. 입력 모드와 Enter 키, iOS의 실제 키 표시를 포함한 기존 자료 세 묶음도 유지했다. 키보드 시나리오에서 총 669개 파일을 비교기 다섯 개로 확인한다.

모바일에서는 변경 전 Android의 불일치와 iOS의 편집 중복도 재현해야 한다. 변경 후에는 원문, 제어 값, 편집 횟수와 키보드 설정을 대조한다. [검사기 시험](../../../../tools/conformance/check.test.mjs)은 이전 키보드 화면을 훼손하거나 변경 전후의 값을 바꾼 경우를 각각 거부한다. 웹 조합이나 실기기에서 새로 측정한 결과는 없다.

## 판정

- [저장 자료 재현](replay.json)은 14개 시나리오, 70개 기록 폴더, 4,975개 파일과 85개 비교를 확인해 종료 코드 0을 반환했다.
- [엄격 판정](strict.json)은 통과 31, 실패 3, 부분 2, 차단 5, 해당 없음 1로 종료 코드 2를 반환했다. 모바일 두 플랫폼의 기본 글꼴 이름과 웹의 교체 중 클릭은 여전히 실패한다. 모바일 입력 취소 범위는 부분이며 비동기 처리와 수명 주기의 차단을 유지했다.
- 두 명령은 저장소 루트에서 실행한다. 기록 재현 성공과 출시 적합성은 별개다.

```sh
node tools/conformance/check.mjs --json
node tools/conformance/check.mjs --strict --json
```
