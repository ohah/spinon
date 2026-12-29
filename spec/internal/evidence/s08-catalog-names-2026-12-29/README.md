# S08 · 터치 취소 및 이름 속성 변경 뒤 재검사

2026-12-29 · 0.1.0-draft · [시나리오](../../../0009-conformance-scenarios.md)

[이전 기록](../x16-dom-observer-options-2026-12-29/strict.json)에서 사용한 56개 폴더의 지문은 그대로 유지했다. [Android 취소와 중복 종료](../s08-android-cancel-2026-12-29/README.md)의 두 차례 실행과 [이름 속성 변경 뒤의 비동기 순서](../j10-names-async-2026-12-29/README.md)를 추가했다. 13개 시나리오의 58개 폴더, 파일 3,579개를 비교기 66회로 검사했다. [이름 검색 21행](../j10-document-names-2026-12-29/README.md)은 별도 검사다.

- [기록 재현](replay.json)은 종료 0이다. 최신 비동기 실행은 현재 번들을 다시 빌드한다.
- [엄격 판정](strict.json)은 종료 2다. 39개 결과 중 통과 28개, 실패 3개, 부분 확인 2개, 계약 대기 5개, 해당 없음 1개다. 모바일의 기본 글꼴 이름과 기본 웹의 대상 교체 중 클릭 차이가 유지된다. 취소된 모든 입력의 프레임을 추적하지 못해 모바일 입력 판정도 유지했다.

```sh
node tools/conformance/check.mjs --json
node tools/conformance/check.mjs --strict --json
```
