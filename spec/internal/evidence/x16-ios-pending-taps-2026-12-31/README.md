# iOS의 보류 입력과 중복 종료 적합성 검사

2026-12-31 KST · 0.1.0-draft · [시나리오](../../../0009-conformance-scenarios.md#sc-input-001--단일-tap과-취소된-pan) · [앱 기록](../s08-ios-pending-taps-2026-12-31/README.md) · [직전 결과](../x16-android-batched-motion-2026-12-31/README.md)

- SC-INPUT-001에 중복 종료 때의 보류 순서와 실제 길게 누르기 취소 및 이동의 폐기 시점을 추가했다. 경로 15개, 원본 1,358개, 검사 21개다. 실제 시스템에서의 중복 빈도와 모든 입력의 표시 시점은 확인하지 않아 부분 판정을 유지한다.
- 전체 14개 시나리오는 경로 103개, 파일 12,633개, 검사 185개다. 플랫폼별 통과 31개, 모바일 기본 글꼴 이름 불일치로 실패 2개, 부분 확인 3개, 계약 대기 5개, 비대상 1개다.
- 저장소 루트의 `node tools/conformance/check.mjs --json`은 [일반 검사](replay.json)로 종료 코드 0, `node tools/conformance/check.mjs --strict --json`은 [엄격 검사](strict.json)로 종료 코드 2다. [변조 검사](../../../../tools/conformance/check.test.mjs)는 수정 전후 입력과 폐기 순서, 화면과 제출, 호스트 및 시험 코드 격리 기록에서 변경한 23건을 거절한다.
