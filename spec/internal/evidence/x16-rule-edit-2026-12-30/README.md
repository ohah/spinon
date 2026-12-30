# 규칙 편집과 기존 CSSOM 적합성 재검사

2026-12-30 KST · 0.1.0-draft · [시나리오](../../../0009-conformance-scenarios.md#sc-cssom-001--인라인-선언과-계산값) · [비교와 재현](../c29-rule-edit-2026-12-30/README.md) · [직전 결과](../x16-stylesheet-list-2026-12-30/README.md)

- SC-CSSOM-001에 규칙 편집과 비활성화, 변환 중 목록 편집을 추가했다. 같은 앱 환경에서 기존 시트 조회·인라인 선언·번호·복제도 확인했다. 이 행은 경로 18개, 원본 파일 1,437개, 검사 31개다. 나머지 13개 행은 직전 결과와 같다.
- [일반 실행](replay.json)은 종료 0, [엄격 실행](strict.json)은 종료 2다. 전체 경로 94개, 원본 파일 10,318개, 검사 136개다. 플랫폼별 통과 31개, 기본 글꼴 차이로 실패 2개, 입력의 부분 확인 3개, 미정 계약으로 보류 5개, 비대상 1개다.
- 전체 체크아웃에서 `node tools/conformance/check.mjs --json`과 `node tools/conformance/check.mjs --strict --json`으로 재현한다. [검사기 테스트](../../../../tools/conformance/check.test.mjs)는 여러 브라우저 기록의 너비와 오류를 함께 바꾸거나 삭제된 규칙의 소유 관계, 번호 변환 도중의 변경, 모바일 기록과 입력 해시를 바꿨을 때 실패하는지 확인한다.
