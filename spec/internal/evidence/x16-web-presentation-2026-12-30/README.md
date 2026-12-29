# X16 · 웹 입력과 Chrome 표시 비교

2026-12-30 · 0.1.0-draft · [시나리오 계약](../../../0009-conformance-scenarios.md) · [직전 결과](../x16-web-terminal-2026-12-30/README.md)

SC-INPUT-001은 [웹 48개 문서](../s08-web-presentation-2026-12-30/README.md)를 추가해 폴더 12개, 파일 957개와 비교 18개다. 144건 중 11건은 번호가 어긋나거나 도중에 다른 그리기가 있었다. 브라우저 내부의 입력 선택 프레임은 미확인이다. 모바일에도 제출과 실제 표시를 연결하는 작업이 남았다.

[재현](replay.json)은 시나리오 14개, 폴더 80개, 파일 6,555개와 비교 103개로 종료 코드 0이다. [엄격 판정](strict.json)은 통과 31, 실패 2, 부분 3, 차단 5, 해당 없음 1로 종료 코드 2다. 실패는 Android와 iOS의 기본 글꼴 이름 차이 두 건이다. 완료 신호와 영구 표면 손실 정책은 미정이다.

```sh
node tools/conformance/check.mjs --json
node tools/conformance/check.mjs --strict --json
node --test tools/conformance/check.test.mjs packages/cli/test/presentation.test.mjs
```
