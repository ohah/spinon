# Android 표면 연결 실패와 복귀의 적합성 확인

2026-12-31 KST · 0.1.0-draft · [시나리오](../../../0009-conformance-scenarios.md#sc-life-001--surface-재생성과-stale-frame-차단) · [Android 시험](../s11-android-attach-2026-12-31/README.md) · [직전 기록](../x16-ios-pending-taps-2026-12-31/README.md)

- SC-LIFE-001은 기존 두 배율의 표면 교체와 회전, Android 문서 앱의 응답 전 분리와 실패 후 복귀를 대조한다. 자료 경로 2개에 파일 113개, 검사 3개다. 영구 손실 시 정책이 미정이므로 Android와 iOS 모두 판정은 차단이다.
- 전체 14개 시나리오는 자료 경로 104개에 파일 12,647개와 검사 186개다. 통과 31개, 모바일 기본 글꼴 이름 불일치로 실패 2개, 부분 3개, 계약 대기 5개, 비대상 1개다.
- 저장소 루트에서 `node tools/conformance/check.mjs --json`은 [재현 결과](replay.json)로 종료 코드 0, `node tools/conformance/check.mjs --strict --json`은 [엄격 결과](strict.json)로 종료 코드 2다. [변조 검사](../../../../tools/conformance/check.test.mjs)는 응답 순서와 실행 코드, Home 전환과 복귀에서 변경한 22건을 거절한다.
