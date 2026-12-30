# 조건에 맞는 형제 중 순번과 화면 배치

2026-12-30 · 0.1.0-draft · [구현 전 기준](../../../../plan/c20-filtered-position.md) · [동작](../../../0008-css-compatibility.md#조건에-맞는-형제의-순번) · [명시도](../../0117-source-locations.md#형제의-순번)

macOS ARM64에서 Chrome 159.0.8154.113과 Rust 1.100.0의 문서 세션을 같은 HTML로 실행했다. 뷰포트는 320×480 CSS px, 배율 1이다. [기준 원본](chrome.json)에는 HTML, 실행 파일 해시, 검색 결과와 다섯 상자의 가로 위치·너비·높이가 있다. 텍스트와 span은 조건에서 빠진다.

| .pick에 속하는 div | 앞에서 둘째 | 뒤에서 둘째 | 홀수 |
| --- | --- | --- | --- |
| acde | c | d | ad |
| abcde | b | d | ace |
| abcd | b | c | ac |
| 없음 | 없음 | 없음 | 없음 |
| acde | c | d | ad |

- [수정 전](before.log)에는 첫 세 검색 결과가 맞아도 CSS 파싱 때 cascade_failed가 발생했다. [개발 도구](cli-before.log)는 첫 선택자의 명시도를 계산하지 못했다.
- [수정 후](after.log) 앞에서 둘째인 항목의 너비는 72, 뒤에서 둘째인 항목의 높이는 28, 홀수의 가로 위치는 6이었다. 원래 값은 각각 40, 18, 0이다. 이전 계산을 유지한 작업자와 매 단계 새로 만든 작업자의 모든 프레임을 대조했다.
- [파서 설정](scope.log)과 [명시도 및 회귀 명령](cli.log)도 검사했다. 세 Rust 로그는 해당 명령 출력에서 진단과 관찰 행 및 결과만 발췌했다. 앱의 GPU 표면, 실기기와 다른 상호작용은 확인하지 않았다.

Ubuntu에서 시스템 글꼴이 없는 경우를 재현한 뒤, [고정 글꼴 대조](font/README.md)에서 텍스트와 span을 유지하고 같은 결과를 확인했다. 아래 명령은 고정 글꼴을 사용한다.

저장소 루트에서 [비교 입력](../../../../crates/spinon-runtime/src/session/ua_cascade/partial_layout_tests/filtered_position.rs)과 기록을 확인한다. 첫 명령은 브라우저 결과를 표준 출력에 쓴다.

```sh
node tools/css-reference/filtered-position.mjs
CARGO_INCREMENTAL=0 cargo test --locked -p spinon-runtime --lib filtered_child_positions -- --nocapture
CARGO_INCREMENTAL=0 cargo test --locked -p spinon-style --lib -- filtered_positions_are_scoped document_queries_keep
node --test packages/cli/test/css-rules.test.mjs tools/ci/runtime-document.test.mjs
node tools/css-reference/verify-filtered-position.mjs
```
