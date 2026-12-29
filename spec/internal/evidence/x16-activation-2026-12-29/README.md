# X16 · 링크와 버튼의 입력, 접근성 이름과 개발 앱

2026-12-29 · 0.1.0-draft · [시나리오 계약](../../../0009-conformance-scenarios.md) · [이전 결과](../x16-selection-2026-12-29/README.md)

- SC-INPUT-001은 [앱 이벤트](../j12-routed-click-2026-12-29/README.md)의 변경 전과 후, Svelte 마운트 순서와 UIKit 동작을 비교한다. 10개 폴더의 935개 파일에 비교 16개다. 웹에서 터치를 중단한 경우와 모바일에서 표시한 프레임 전체를 증명하지 못해 부분 판정을 유지한다.
- SC-ASYNC-001은 [현재 번들](../j12-routed-async-2026-12-29/README.md)의 웹·모바일 개발 앱 여섯 개와 이전 기록을 대조한다. 9개 폴더의 1,042개 파일에 비교 9개다. 공개 완료 신호는 미정이다.
- SC-A11Y-001은 [새 수집](../j12-activation-names-2026-12-29/README.md)을 같은 기준으로 비교한다. 초기 재검사에서는 UIKit 도구 지문이 달라진 이전 자료를 거부했다. 당시 입력과 새 입력을 구분한 뒤 원래 자료와 Android 전환 검사까지 비교 5개가 통과했다.

[재현](replay.json)은 14개 시나리오, 77개 폴더, 6,495개 파일과 99개 비교로 종료 코드 0이다. [엄격 판정](strict.json)은 통과 31, 실패 2, 부분 3, 차단 5, 해당 없음 1로 종료 코드 2다. 두 실패는 Android와 iOS에서 기본 글꼴 이름이 기준 브라우저와 다른 기존 결과다.

```sh
node tools/conformance/check.mjs --json
node tools/conformance/check.mjs --strict --json
node --test tools/conformance/check.test.mjs
```
