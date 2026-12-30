# 숨기거나 비운 이미지 상자의 적합성 검사

2026-12-31 KST · 0.1.0-draft · [시나리오](../../../0009-conformance-scenarios.md#sc-html-001--아홉-요소의-저장과-초기화) · [앱 실행 기록](../r01-image-boxes-2026-12-31/README.md) · [직전 결과](../x16-image-dimensions-2026-12-31/README.md)

- SC-HTML-001에서 visibility로 숨긴 이미지와 면적이 없는 이미지의 좌표, 원본 교체와 복원을 대조했다. 이 행에는 경로 3개, 원본 파일 545개, 검사 11개가 있다.
- 14개 시나리오 전체는 경로 101개, 원본 파일 12,496개, 검사 183개다. [일반 검사](replay.json)는 종료 코드 0, [엄격 검사](strict.json)는 2다. 플랫폼별 통과 31개, 기본 글꼴 불일치로 실패 2개, 부분 확인 3개, 계약 미정 5개, 비대상 1개다.
- 저장소 루트에서 `node tools/conformance/check.mjs --json`과 `node tools/conformance/check.mjs --strict --json`을 실행한다. [변조 검사](../../../../tools/conformance/check.test.mjs)에서는 숨긴 뒤 위치와 원본, 교체 후 가시성과 내용 상자, 앱의 오류와 설치 기록을 바꾼 20개 사례를 거부한다.
