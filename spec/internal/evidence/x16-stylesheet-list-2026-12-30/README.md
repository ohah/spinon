# 문서 시트와 규칙의 적합성 재검사

2026-12-30 · 0.1.0-draft · [시나리오](../../../0009-conformance-scenarios.md#sc-cssom-001--인라인-선언과-계산값) · [두 종류의 문서](../c29-stylesheet-list-2026-12-30/README.md) · [직전 결과](../x16-font-family-2026-12-30/README.md)

- SC-CSSOM-001에서 연결 순서·규칙 소유·재연결을 추가하고 인라인 선언·번호·복제를 다시 확인했다. 이 행의 경로는 17개, 파일은 1,172개, 검사는 25개다. 나머지 13개 행은 직전과 같다.
- [일반 실행](replay.json)은 종료 0이고 [엄격 실행](strict.json)은 종료 2다. 경로 93개, 원본 파일 10,053개, 검사 130개다. 플랫폼별 통과 31개, 기본 글꼴 차이로 실패 2개, 입력의 부분 확인 3개, 계약 미정 5개, 비대상 1개다.
- 전체 체크아웃에서 `node tools/conformance/check.mjs --json` 및 `node tools/conformance/check.mjs --strict --json`으로 재현한다. [변조 검사](../../../../tools/conformance/check.test.mjs)는 각 배율의 브라우저 기준을 같이 변경한 경우, 기존 시트의 연결이 유지된 경우, 입력 해시와 변경 전후 실행 결과를 바꾼 경우를 검출한다.
