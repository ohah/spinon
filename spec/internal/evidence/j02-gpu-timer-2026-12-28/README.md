# J02 · 입력 없이 변경된 문서의 화면과 접근성

2026-12-28 · [판정 기준](../../../../plan/j02-gpu-timer.md) · [계약](../../0121-gpu-document-wakeup.md) · [재현 입력](../../../../packages/cli/scripts/check-timer.mjs)

Chrome 159, Android 37.1 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator에서 Vue와 Vite의 프로덕션 앱을 사용했다. [각 산출물의 SHA-256](hashes.json)에서 변경 전후 플랫폼별 app.js가 같다. 관찰 시각은 실행 명령 반환부터 트리를 읽기까지의 경과 밀리초다. 디스플레이 지연 측정에 쓰지 않는다.

| 환경 | 02b438106 첫 관찰 → 재확인 | 수정 후 첫 관찰 → 재확인 | 수정 후 실제 탭과 홈 복귀 |
| --- | --- | --- | --- |
| Chrome | 12 → 4098 [갱신 완료](before/web-timer.json) | 8 → 4087 [갱신 완료](after/web-timer.json) | 대상 밖 |
| Android | 2125 → 8154 [대기 중](before/android-timer.json) | 1996 → 8047 [갱신 완료](after/android-timer.json) | 15583 [복귀 성공](after/android-resumed.json) |
| iOS | 1808 → 6091 [대기 중](before/ios-timer.json) | 2134 → 6413 [갱신 완료](after/ios-timer.json) | 12512 [복귀 성공](after/ios-resumed.json) |

각 JSON 옆에 같은 이름의 PNG가 있다. 문서 렌더러가 상태를 바꾸면 두 플랫폼 모두 새 문구와 활성 버튼을 노출했다. [Android](after/android-timer.png)와 [iOS](after/ios-timer.png)에서 활성 버튼 중앙을 실제로 눌러 두 번째 타이머를 걸었다. 약 350ms 후 홈으로 나가 4.2초 뒤 같은 앱에 돌아왔다. 2초 타이머가 실행될 때 3.6초 이상 지났고 버튼은 다시 비활성 상태였다. 중단 중 스레드가 실행됐는지 구별하는 대조군은 [이전 보류 실험](../j02-timer-lifecycle-2026-12-27/README.md)을 참조한다.

첫 검사에서는 [iOS 첫 관찰](early/ios-initial.json)과 [재확인](early/ios-timer.json) 사이가 827ms여서 2.4초 만료를 보장할 수 없었다. 이 실패를 별도로 보존했다. 표의 두 실행은 첫 관찰 뒤 4초를 기다린다. 변경 전 기록은 당시 빌드한 앱을 다시 설치해 동일한 관찰 절차로 수집했다.

```sh
node packages/cli/scripts/check-timer.mjs "$OUT" "$AVD" "$SIMULATOR" "$IDB_SOCKET"
```

전용 AVD와 SPINON_SIM_DEVICE_SET 아래의 시뮬레이터를 사용한다. 빌드 입력을 고정하고 각 플랫폼의 앱을 설치해 검사한 뒤 이 실행이 설치한 앱만 제거한다. 변경 전 코드에 같은 검사기를 적용할 때는 마지막에 --baseline을 붙여 모바일의 두 번째 관찰까지만 기록한다. 실기기 성능, 모든 프레임워크와 타이머 오류 처리는 이번 판정 범위에 포함하지 않았다.
