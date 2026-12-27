# J04 동일한 OS 프레임 시각의 재예약

2026-12-27 · [판정 기준](../../../../plan/j04-repeat-timestamp.md) · [세션 검사](../../../../spikes/js-compat/frame-checks.inc) · [앱의 시각 검사](../../../../spikes/js-compat/lifecycle/frame-source.h)

[수정 전 Android 로그](android-before.txt)의 마지막 두 신호는 세대 4에서 모두 2524032215610ns였다. [당시 시험 앱 해시](before-build.txt)를 보존했다. 앱은 동일한 시각을 세션에 또 제출하고 실패로 중단했다. [Android](android-replay-before.txt)와 [iOS](ios-replay-before.txt) 실제 V8 세션에 같은 ID와 경과 시간을 다시 보내면 첫 신호만 수락하고 다음 신호는 -1로 거부했다. 두 번째 JS 콜백은 대기 상태였다.

코어의 중복 거부 규칙을 유지하고 두 시험 앱이 마지막으로 수락된 화면 시각을 세대별로 기억하게 했다. 동일하거나 더 오래된 양의 시각이면 다음 OS 신호를 기다린다. 대기열 경합은 마지막 수락 시각에 포함하지 않는다. 잘못된 세대와 0은 코어의 입력 거부로 남는다.

[Android 재현](android-replay-after.txt)과 [iOS 재현](ios-replay-after.txt)에서 각각 세 번 중복·역순·다음 고유 시각·경합 재시도·세대 전환을 확인했다. [수정 후 앱 전환과 빌드 근거](../j07-streams-2026-12-27/README.md)는 각 플랫폼에서 9회 복귀와 18건의 수락을 기록한다. 중복이 실제로 발생하는 빈도는 이 표본에서 추정하지 않는다.
