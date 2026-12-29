# S08 · 접근성 이름과 입력별 프레임의 재검사

2026-12-29 · 0.1.0-draft · [적합성 기준](../spec/0009-conformance-scenarios.md)

## 변경 전 판정

[기존 목록](../spec/internal/evidence/x16-dom-collections-2026-12-29/README.md)의 Android 버튼은 전환을 처음 읽을 때 이전 값과 새 값이 섞여 부분 검증이었다. 두 번들러로 만든 동일 입력의 [수정 전후 기록](../spec/internal/evidence/s08-android-accessibility-transitions-2026-12-29/README.md)을 첫 기록과 함께 검증한다. Android 17 ARM64 AVD의 수정 후 56단계 모두 최초·지연·캐시 제거 뒤의 이름과 호출 수가 맞고, 추가 28단계에서 즉시 재조회와 변경 이벤트, 숨기거나 제거한 버튼 실행 거부를 재현할 때만 이 입력을 통과로 둔다. iOS와 웹에는 기존 판정을 유지한다.

두 모바일의 [개발 앱 프레임](../spec/internal/evidence/s08-tap-frames-2026-12-29/README.md)은 성공한 탭과 제출의 연관만 입증한다. 보류 중 취소와 대상 교체 전체를 포함하지 않아 SC-INPUT-001은 계속 부분 검증이다. 이전 실패와 수정 후 지문을 함께 고정한다. 재현 입력은 macOS ARM64, Node 24.20.0에서 각 기록의 원본과 비교기를 묶어 사용한다. 파일 하나가 바뀌거나 검증이 누락되면 해당 행의 모든 판정을 빼고 종료값 1을 내야 한다. 다른 행을 계속 검사하고, 엄격 검사에서는 남아 있는 실패·부분·차단을 별도 집계한다.
