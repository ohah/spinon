# 이미지 크기와 아홉 요소의 저장·초기화 재검사

2026-12-31 KST · 0.1.0-draft · [시나리오](../../../0009-conformance-scenarios.md#sc-html-001--아홉-요소의-저장과-초기화) · [앱 실행 기록](../r01-image-dimensions-2026-12-31/README.md) · [직전 결과](../x16-group-fields-2026-12-31/README.md)

- SC-HTML-001에서 기존 아홉 요소의 저장과 초기화를 변경한 렌더러로 다시 확인했다. 이미지의 자연 크기와 표시 크기, 원본 교체와 복원, 관련 회귀 기록을 추가했다. 이 행은 경로 2개, 원본 파일 373개, 검사 7개다.
- 전체 14개 시나리오는 경로 100개, 파일 12,324개, 검사 179개다. [일반 검사](replay.json)는 종료 코드 0, [엄격 검사](strict.json)는 2다. 플랫폼별 판정은 통과 31개, 기본 글꼴 불일치로 실패 2개, 부분 확인 3개, 계약 미정 5개, 비대상 1개다.
- 저장소 루트에서 `node tools/conformance/check.mjs --json`과 `node tools/conformance/check.mjs --strict --json`으로 결과를 대조한다. [변조 검사](../../../../tools/conformance/check.test.mjs)에서는 이미지의 정수 변환, 배율별 바깥 크기, 원본 복원, 앱 설치와 변경 전 오류 기록 등을 바꾼 28개 사례를 각각 거부한다.
