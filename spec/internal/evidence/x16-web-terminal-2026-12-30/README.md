# X16 · 웹 터치 종료와 비동기 동작 재검사

2026-12-30 · 0.1.0-draft · [시나리오 계약](../../../0009-conformance-scenarios.md) · [직전 결과](../x16-activation-2026-12-29/README.md)

- SC-INPUT-001의 [웹 터치](../s08-web-terminal-2026-12-30/README.md)는 번들 10개의 Chrome 입력 100단계와 별도 콜백 시험 72건이다. 전체 11개 폴더, 946개 파일과 비교 17개다. 세 플랫폼에서 표시한 프레임을 모두 추적하지 못해 부분 판정을 유지한다.
- SC-ASYNC-001의 [웹 개발 앱](../s08-terminal-async-2026-12-30/README.md)은 현재 버전과 이전 버전의 번들을 구분한다. 전체 10개 폴더, 1,080개 파일과 비교 11개다. 공개 완료 신호의 의미가 미정이라 판정을 보류한다.

[재현](replay.json)은 시나리오 14개, 폴더 79개, 파일 6,544개와 비교 102개로 종료 코드 0이다. [엄격 판정](strict.json)은 통과 31, 실패 2, 부분 3, 차단 5, 해당 없음 1로 종료 코드 2다. 기존 실패 두 건은 Android와 iOS의 기본 글꼴 이름이 기준 브라우저와 다른 경우다.

```sh
node tools/conformance/check.mjs --json
node tools/conformance/check.mjs --strict --json
node --test tools/conformance/check.test.mjs
```
