# E07 · Android 대기열 변경 후 교체와 취소

2026-12-29 · `0.1.0-draft` · [계획](../../../../plan/e07-android-burst.md) · [재현 절차](../s08-touch-2026-12-28/README.md#재현) · [변경 전 결과](../e07-touch-2026-12-29/README.md)

Vite 8.3.1과 Rspack 2.2.7의 프로덕션 번들을 사용했다. Chrome 159.0.8154.113에서 기본 동작은 교체 중 클릭이 한 번 발생해 기존 불일치가 유지됐다. Android API 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator에서는 교체 도중 실행 0회, 새 탭은 최종 버튼만 1회였다.

| 번들러 | 웹 | Android | iOS | 취소·다중 접촉 | 두 손가락과 새 탭 |
| --- | --- | --- | --- | --- | --- |
| Vite | [일곱 단계](vite/web.json) | [다섯 단계](vite/android-steps.json) | [다섯 단계](vite/ios-steps.json) | [UiAutomation](vite/android.txt) | [XCTest](vite/ios.txt) |
| Rspack | [일곱 단계](rspack/web.json) | [다섯 단계](rspack/android-steps.json) | [다섯 단계](rspack/ios-steps.json) | [UiAutomation](rspack/android.txt) | [XCTest](rspack/ios.txt) |

[검사기](../../../../packages/cli/scripts/gesture/check.mjs)는 원본의 소스 해시와 관찰값, PNG 서명을 대조한다. [단일 명령](../s08-catalog-2026-12-28/README.md)에는 이전 관찰도 함께 남겼다. 전체 프레임 대응, iOS 강제 취소·중복 종료와 실기기는 검증하지 않았다.
