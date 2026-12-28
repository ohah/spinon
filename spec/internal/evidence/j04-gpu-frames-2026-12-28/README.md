# J04 · 문서 앱의 프레임과 OS 복귀

2026-12-28 · [계획](../../../../plan/j04-gpu-frames.md) · [내부 계약](../../0122-gpu-frames.md) · [입력](../../../../packages/cli/scripts/frame-input.js) · [검사기](../../../../packages/cli/scripts/check-timer.mjs) · [해시](hashes.json)

전용 AVD와 SPINON_SIM_DEVICE_SET에 등록한 Simulator에서 실행했다. 각 JSON 옆에 같은 이름의 PNG를 보존했다. 관찰 시각은 앱 실행 명령 반환 이후 밀리초이며 프레임 지연 시간이 아니다.

| Vite 프로덕션 Vue 문서 | 대기 중 | 갱신 완료와 저장 버튼 활성 | 반복 요청 후 홈 복귀 |
| --- | --- | --- | --- |
| Chrome 159 | [6](web-initial.json) | [4091](web-timer.json) | 대상 밖 |
| Android 37.1 ARM64 AVD | [2004](android-initial.json) | [8029](android-timer.json) | [15562](android-resumed.json) |
| iPhone 17 Pro iOS 26.2 Simulator | [2694](ios-initial.json) | [6992](ios-timer.json) | [13021](ios-resumed.json) |

첫 타이머 안에서 요청 하나를 취소했다. 첫째 콜백, Promise 반응, 같은 시각의 둘째 콜백이 던진 예외, 셋째 콜백, 더 늦은 시각의 다음 프레임을 거쳤다. 입력 없이 [웹](web-timer.png), [Android](android-timer.png), [iOS](ios-timer.png) 모두 갱신 완료를 표시했다. 첫 관찰과 대기 이후 화면 사이에 다른 입력을 보내지 않았다.

모바일에서 저장을 눌러 프레임마다 다음 요청을 하나씩 등록했다. 약 350ms 뒤 홈으로 나가 4.2초 대기한 뒤 다시 열었다. 이전에 한 번 이상 호출됐고 연속 콜백 시각이 3초 이상 벌어졌으며 탭 이후 3.6초 이상 지났을 때 복귀 성공으로 바꿨다. 2.5초가 지나도록 계속 호출되면 조기 만료로 판정한다. OS가 프로세스 전체를 정지한 효과는 이 관찰만으로 분리할 수 없다.

```sh
node packages/cli/scripts/check-timer.mjs "$OUT" "$AVD" "$SIMULATOR" "$IDB_SOCKET" --frames
cargo test --locked -p spinon-runtime --lib session::tests::frames::
```

[세션 단위 검사](../../../../crates/spinon-runtime/src/session/tests/frames.rs)는 모의 V8에서 같은 바이너리로 [50회 반복](repeat.txt)했다. 대기 콜백이 없거나 등록 뒤 취소되면 활성화 때 알리지 않았다. 요청이 남은 세대를 바꾸면 다시 한 번 알렸고, 이전 신호를 거부했다. 잠금 해제와 중복 알림, 입력 우선순위와 종료 뒤 거부도 확인했다.
