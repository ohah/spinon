# J02 · 콜백 예외와 Promise 거절 알림

2026-12-28 KST · 0.1.0-draft · [기준](../../../../plan/j02-events.md) · [API](../../../api/task-errors.md) · [실행 파일과 번들 SHA-256](hashes.json)

Vue 3.5.48 문서 앱에서 저장 버튼을 눌렀다. [공통 입력](../../../../packages/cli/scripts/error-input.js)은 타이머·프레임·마이크로태스크 예외 3개와 거절 이벤트를 확인한다. 이벤트의 원본·대상·취소 상태와 한 번만 실행하는 리스너, 제거한 리스너, 중첩 예외를 검사했다. 같은 작업에서 처리한 거절은 없고, 통지 중 새로 만든 거절까지 세 건이 순서대로 도착했다. 나중에 처리한 두 번째 Promise만 후속 이벤트가 왔다. 실패할 때는 화면에 첫 실패 단계를 쓴다.

[실행기](../../../../packages/cli/scripts/check-timer.mjs)는 전용 SPINON_SIM_DEVICE_SET과 idb 소켓을 쓴다.

```sh
node packages/cli/scripts/check-timer.mjs "$OUT/vite" "$AVD" "$SIMULATOR" "$IDB_SOCKET" --errors vite
node packages/cli/scripts/check-timer.mjs "$OUT/rspack" "$AVD" "$SIMULATOR" "$IDB_SOCKET" --errors rspack
node --test spikes/js-compat/task-errors.test.mjs
```

| 입력과 표시 | Vite 8.3.1 | Rspack 2.2.7 |
| --- | --- | --- |
| Chrome 159 | [성공](vite/web-events.json) | [성공](rspack/web-events.json) |
| Android 37.1 ARM64 AVD | [성공](vite/android-events.json) | [성공](rspack/android-events.json) |
| iPhone 17 Pro iOS 26.2 시뮬레이터 | [성공](vite/ios-events.json) | [성공](rspack/ios-events.json) |

각 플랫폼의 initial과 events에 DOM 또는 OS 트리 및 같은 이름의 화면이 있다. 대기 중의 활성 버튼이 오류 처리 성공 뒤 비활성으로 바뀌었다. time은 호스트 관찰 시각으로 성능 비교에 쓰지 않는다.

[Android 세션](android.txt)과 [iOS 세션](ios.txt)은 [별도 실행기](../../../../spikes/js-compat/run-session.mjs)로 확인했다. 전송 경로와 복사 로그를 제외한 프로그램 출력이다. [보류·재개 검사](../../../../spikes/js-compat/timer-lifecycle-checks.inc)는 대기 중 처리된 거절의 통지 억제, 남은 한 건과 후속 통지의 재개 및 종료 시 폐기를 검증했다. [진단 검사](../../../../spikes/js-compat/diagnostics-checks.inc)는 1,024개 타이머 등록 중의 거절, 통지 대기 128개와 초과 64개, 처리된 예외와 호출자에게 반환한 동기 오류를 구분했다. 인수를 읽으면 던지는 객체와 문자열 본문 유출도 검사했다. 실기기와 브라우저 전체 이벤트 모델은 제외한다.
