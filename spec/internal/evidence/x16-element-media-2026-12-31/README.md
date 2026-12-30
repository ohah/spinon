# HTML style 요소의 매체 조건과 시트 목록 재검사

2026-12-31 KST · 0.1.0-draft · [시나리오](../../../0009-conformance-scenarios.md#sc-cssom-001--인라인-선언과-계산값) · [앱과 문서](../c29-element-media-2026-12-31/README.md) · [직전 결과](../x16-constructed-sheets-2026-12-31/README.md)

- SC-CSSOM-001에 요소의 media 속성을 변경한 결과와 시트에서 편집한 조건, 적용 너비, 분리·복제·재연결, 값 변환 도중의 변경을 추가했다. 생성 시트, 중첩 그룹, 선언 편집과 규칙 삽입·삭제, 시트 목록, 인라인 선언과 복제도 다시 검사했다. 이 행에는 경로 22개, 원본 파일 2,819개, 검사 61개가 있다. 나머지 13개 행의 판정은 그대로다.
- 전체 결과는 경로 98개, 원본 파일 11,700개, 검사 166개다. [일반 검사](replay.json)는 종료 0이고 [엄격 검사](strict.json)는 종료 2다. 플랫폼별 통과 31개, 기본 글꼴 불일치로 실패 2개, 부분 확인 3개, 계약 미정 5개, 비대상 1개다.
- 전체 체크아웃에서 `node tools/conformance/check.mjs --json`과 `node tools/conformance/check.mjs --strict --json`을 실행한다. [변조 검사](../../../../tools/conformance/check.test.mjs)는 세 배율의 브라우저 결과를 모두 같은 오답으로 바꾸거나 속성과 목록의 독립성, 모바일의 실패·성공 기록 및 입력 해시를 훼손하면 실패한다.
