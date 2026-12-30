# 단일 터치와 표시 복원의 적합성 재검사

2026-12-30 · 0.1.0-draft · [SC-INPUT-001](../../../0009-conformance-scenarios.md#sc-input-001--단일-tap과-취소된-pan) · [원본](../c20-tap-state-2026-12-30/README.md) · [이전 기록](../x16-editor-eligibility-2026-12-30/README.md)

- 입력 행에 웹과 모바일의 단일 탭 경로와 레이아웃 복원을 추가했다. 이 행은 13개 경로, 1,221개 파일과 19개 검사다. 클릭과 취소에 사용한 모든 프레임의 동일성, 실기기 표시와 다중 접촉의 전체 경로는 남아 있어 세 플랫폼 모두 partial이다.
- [일반 실행](replay.json)은 종료 0, [엄격 실행](strict.json)은 종료 2다. 14개 시나리오의 91개 경로, 9,621개 파일과 120개 검사에서 31개 통과, 모바일 기본 글꼴 차이 2개 실패, 3개 부분 확인, 5개 계약 미정, 1개 비대상이다. 입력 이외 13개 행은 이전 기록과 동일하다.
- 전체 체크아웃에서 `node tools/conformance/check.mjs --json`과 `node tools/conformance/check.mjs --strict --json`으로 재검사한다. [변조 검사](../../../../tools/conformance/check.test.mjs)는 이벤트 신뢰 여부, 적중 대상, 시간대별 활성 경로, 표시 이력과 복원, 이전 앱의 결과를 바꾼 사본을 거부한다.
