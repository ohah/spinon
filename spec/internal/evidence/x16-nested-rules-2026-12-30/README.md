# 중첩 규칙과 그룹 편집 재검사

2026-12-30 KST · 0.1.0-draft · [시나리오](../../../0009-conformance-scenarios.md#sc-cssom-001--인라인-선언과-계산값) · [비교와 재현](../c29-nested-rules-2026-12-30/README.md) · [직전 결과](../x16-rule-declaration-2026-12-30/README.md)

- SC-CSSOM-001에 중첩 규칙의 소유 관계와 편집, 조건 그룹의 조회, 삭제된 자식의 수명과 화면 반영을 추가했다. 규칙 선언·삽입·삭제와 기존 시트 조회, 인라인 선언 및 계산값 번호도 다시 확인했다. 이 행은 경로 20개, 원본 파일 2,029개, 검사 44개다. 나머지 13개 행은 직전 결과와 같다.
- [일반 실행](replay.json)은 종료 0이고 [엄격 실행](strict.json)은 종료 2다. 경로 96개에 원본 파일 10,910개와 검사 149개다. 플랫폼별 통과 31개, 기본 글꼴 차이로 실패 2개, 입력의 부분 확인 3개, 계약 미정 5개, 비대상 1개다.
- 전체 체크아웃에서 `node tools/conformance/check.mjs --json`과 `node tools/conformance/check.mjs --strict --json`으로 재현한다. [변조 검사](../../../../tools/conformance/check.test.mjs)는 브라우저의 기대 너비, 예외, 중첩 규칙의 부모 참조, 모바일 실행 결과와 입력 해시가 달라진 경우를 거부한다.
