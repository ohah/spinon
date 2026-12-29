# X16 · HTML 요소의 생성과 이름공간 재검사

2026-12-29 · 0.1.0-draft · [SC-DOM-001](../../../0009-conformance-scenarios.md) · [실행 기록](../j10-create-element-ns-2026-12-29/README.md)

[기존 묶음](../x16-button-taps-2026-12-29/README.md)에 HTML 요소 생성과 이름공간 조회, 이름공간별 검색, 복제, 선택자 결과를 추가했다. SC-DOM-001은 폴더 11개, 원본 841개, 비교 17개를 확인한다. 별도 복사본에서 Chrome의 메서드 인수 개수와 Rspack의 iOS 입력 해시를 각각 변조하면 거절하고 복원하면 통과한다.

- [재현](replay.json)은 시나리오 14개, 폴더 72개, 파일 5,251개, 비교 90개로 종료 코드 0이다.
- [엄격 판정](strict.json)은 통과 31, 실패 2, 부분 3, 차단 5, 해당 없음 1로 종료 코드 2다. 모바일의 기본 글꼴 이름, 세 플랫폼의 입력, 비동기와 수명 주기 판정은 이전과 같다.

```sh
node tools/conformance/check.mjs --json
node tools/conformance/check.mjs --strict --json
node --test tools/conformance/check.test.mjs
```
