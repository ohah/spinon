# X16 · 문서 앱의 터치 대상 재검사

2026-12-29 · 0.1.0-draft · [SC-INPUT-001](../../../0009-conformance-scenarios.md) · [웹의 변경 전후](../s08-button-taps-2026-12-29/README.md)

[이전 묶음](../x16-composition-end-2026-12-29/README.md)의 교체 중 클릭과 수동 등록·해제 자료를 유지했다. 기본 설정으로 빌드한 React·Vue·Svelte 문서 앱에서 교체 중 새 버튼을 실행하지 않는지, browser 설정에서 이전 동작을 재현하는지 추가로 확인한다. 시작한 버튼을 개발 서버에서도 비교한다.

- [재현](replay.json)은 시나리오 14개, 폴더 71개, 파일 5,074개, 비교 86개로 종료 코드 0이다.
- [엄격 판정](strict.json)은 통과 31, 실패 2, 부분 3, 차단 5, 해당 없음 1로 종료 코드 2다. 웹의 버튼 교체 실패는 해소했다. 모든 취소와 중복 종료, 표시 프레임의 식별자는 확인되지 않아 웹 입력도 부분으로 남겼다. 모바일 기본 글꼴 이름 차이와 비동기·수명 주기 판정은 이전과 같다.

```sh
node tools/conformance/check.mjs --json
node tools/conformance/check.mjs --strict --json
```
