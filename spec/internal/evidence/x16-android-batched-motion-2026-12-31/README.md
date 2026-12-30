# Android의 왕복 이동과 대기 중 취소에 대한 적합성 검사

2026-12-31 KST · 0.1.0-draft · [시나리오](../../../0009-conformance-scenarios.md#sc-input-001--단일-tap과-취소된-pan) · [앱 실행 기록](../s08-android-batched-motion-2026-12-31/README.md) · [직전 결과](../x16-image-boxes-2026-12-31/README.md)

- SC-INPUT-001에 한 번의 이동 이벤트에서 한계를 넘었다 돌아온 접촉과 대기를 취소하는 세 가지 입력을 추가했다. 이 행은 경로 14개, 원본 파일 1,297개, 검사 20개다. 실제 OS가 묶은 입력과 모든 취소의 표시를 검증하지 않아 부분 확인을 유지한다.
- 14개 시나리오 전체는 경로 102개, 원본 파일 12,572개, 검사 184개다. [일반 검사](replay.json)는 종료 코드 0, [엄격 검사](strict.json)는 2다. 플랫폼별 통과 31개, 기본 글꼴 이름 불일치로 실패 2개, 부분 확인 3개, 계약 미정 5개, 비대상 1개다.
- 저장소 루트에서 `node tools/conformance/check.mjs --json`과 `node tools/conformance/check.mjs --strict --json`을 실행한다. [변조 검사](../../../../tools/conformance/check.test.mjs)는 이동 이력과 포인터, 폐기와 재검사, 제출과 화면 및 APK 격리 기록이 달라진 21가지 경우를 거부한다.
