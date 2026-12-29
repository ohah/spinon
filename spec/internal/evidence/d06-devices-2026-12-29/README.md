# D06 · 전용 가상 기기 회귀와 자료 재검사

2026-12-29 · 0.1.0-draft · [실행 조건](../../../../tools/ci/README.md#전용-가상-기기-회귀) · [판정 계획](../../../../plan/d06-mobile-regression.md) · [명령 구현](../../../../tools/ci/devices.mjs)

## 프로덕션 앱의 화면과 로컬 업데이트

macOS ARM64, Rust 1.100.0, Bun 1.4.2, Node 24.20.0, Vite 8.3.1, Rspack 2.2.7, Chrome 159, Android 17 API 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator를 사용했다. 전용 AVD의 해상도는 1080×2400, 배율은 2.625이고 iOS 배율은 3이다. [실행 요약](summary.json)과 records의 166개 파일을 보관했다.

- PNG 시험은 두 번들러와 세 플랫폼의 프로덕션 앱에서 각각 6단계다. 요청과 완료 순서, 교체 전후의 크기와 색, 원본 바이트, 오류 뒤 복구와 다시 받기를 확인했다. 실제로 입력한 뒤의 화면과 앱별 기록을 함께 대조한다.
- 개발용 서명으로 로컬 업데이트를 설치하는 시험은 두 모바일에서 두 번들러별로 21번씩 화면을 관찰했다. [판정 코드](../../../../tools/ci/update-result.mjs)가 시작, 적용, 재실행과 거부, 세 차례의 복구, CSS 부분 변경과 손상된 상태를 검사한다. JS 오류, 기한 초과와 시작 도중 중단 시 대체본은 모두 B였다. F는 spacing.css만 바뀌고 버튼 위치가 달라졌다. 출시 키와 외부 배포는 사용하지 않았다.
- 보관본은 [자동 실행](../../../../tools/ci/regression.sh)에서 실제 파일 수·지문·의미를 다시 검사한다. 지문은 바뀐 자료를 검출하는 수단이며 출처 인증을 제공하지 않는다. 기존 앱 자료는 실행 당시의 결과다. 저장소에서 다시 읽은 결과는 최신 빌드가 기기에서 실행됐다는 증거가 아니다.

## 장시간 검사에서 중단한 실행

[중단 기록의 대조](verify.mjs)는 표에 나온 실패가 실제로 기록에 남았는지 확인한다. 개발 서버가 정상 종료돼 exit가 0이더라도 수집기의 검사가 실패하면 전체 명령은 실패다. 앞서 보관한 [Android 장면 파일 읽기 실패](../e07-android-tree-2026-12-29/README.md)와 [iOS 보류 입력 문제](../e07-ios-burst-2026-12-29/README.md)도 있다.

| 실행 | 관찰 결과와 변경 |
| --- | --- |
| iOS [14회](interrupted/ios-55.json)와 [24회](interrupted/ios-95.json) | 입력·타이머·프레임 횟수가 각각 55/56과 95/96이다. 접촉마다 원인 기록이 없어 [별도 재현](../e07-moving-content-2026-12-29/README.md)과 구분한다. |
| Android [첫 회전](interrupted/android-rotate.json) | 세로 화면에 가로 화면의 버튼 높이 147과 여백이 남았다. 같은 앱의 더 새로운 GPU 제출이 해당 방향인지 확인한 뒤 OS 트리를 읽는다. |
| Android [홈 복귀](interrupted/android-active.json) | 가로에서 활성 0, 세로에서 활성 1이었다. 이제 홈 진입 직전의 최신 제출을 따로 보관한다. |
| Android [13회](interrupted/android-51.json) | 52번 중 51번이 반영됐다. 이때의 개별 입력 처리 경로는 미확정이다. |
| Android [진단 앱 18회](interrupted/android-stopped.json) | 72번 모두 전달됐지만 정지 18에 이어 활성 18이 관찰됐다. 전면 전환을 기다리도록 시작 명령에 -W를 추가했다. 단독 효과는 미확정이다. |

## iOS 홈 전환

- [9회차 시도](interrupted/ios-home.txt)는 탭 36번을 반영하고 복귀 후 활성 9를 표시했다. 홈으로 나간 뒤 XCTest의 백그라운드 확인이 실패해 [앞선 정상 회차](interrupted/ios-home.json)까지만 저장됐다. 실행 중인 백그라운드와 일시 정지를 각 조회 시점에 함께 검사했을 때도 [전면 상태 뒤 시간 초과](interrupted/ios-poll.txt)가 발생했다.
- [상태를 추가로 읽은 실행](interrupted/ios-diagnosis.txt)에서는 시간 초과 직후 앱은 2, 홈 앱은 4였고 직접 확인한 캡처는 홈 화면이었다. 시스템 화면은 보관 대상에서 제외했다. [당시 진단 변경](interrupted/ios-diagnosis.patch)에서도 화면 출력 코드는 제외했다. 메인 실행 루프에서 상태 변경을 처리하도록 수정하니 [단축 검사](interrupted/ios-loop.json)는 성공했지만 [반복 중 4회차](interrupted/ios-fourth.txt)는 다시 실패했다.
- [추가 진단](interrupted/ios-trace.patch)은 기존 앱, 홈 앱, 동일 식별자의 새 앱 객체, 기존 앱 순으로 상태를 읽었다. [8회](interrupted/ios-trace.txt) 모두 첫 표본은 4·4·4·4였으며 647~703ms 뒤 3·4·3·3을 관찰했다. 각 행은 회차, 표지, 경과 ms와 네 상태다. [터치와 복구](interrupted/ios-trace.json)를 함께 확인했다. 시험용 변경은 각각 별도 사본에서 git apply --unidiff-zero로 적용한다.
- [변경 후 단축 검사](interrupted/ios-combined.json)에서 홈 앱의 전면 상태와 기존·새 참조 각각에서 백그라운드 상태를 확인했다. 시간 제한은 5초로 유지했다. 서로 다른 조회가 원자적으로 이뤄지지는 않는다. 두 도구의 호출이 실제 시각에 미친 영향과 과거 전환 실패의 원인은 미확정이다.

한 플랫폼이 실패해도 다른 플랫폼은 계속 수집한다. iOS에서 홈 전환을 확인하지 못한 두 실행에서 Android는 [609,628ms](interrupted/continued/run.json)와 [609,596ms](interrupted/continued-loop/run.json) 동안 각각 30회 회전, 120회 탭과 복구를 마쳤다. 스레드 수 중앙값은 31→32와 31→34였다. 두 실행 모두 전체 종료값은 1이며 전체 성공 요약이 없다.

## 누수 도구의 한계

Simulator에서 실행한 leaks가 대상 프로세스의 동적 로더 정보를 얻지 못했다. 별도 [진단 사본](leaks/host.patch)에서 전용 앱의 설치 경로와 PID를 다시 대조한 뒤 macOS에서도 같은 앱을 검사했다. [네 표본](leaks/run.json) 모두 상태 255였고 [시작](leaks/host-initial.txt)과 [종료](leaks/host-end.txt)에 같은 오류였다. 같은 호스트에서 별도로 띄운 작은 sleep 프로세스에서는 결과를 읽을 수 있었다. 접근 설정은 변경하지 않았다. 앱 누수는 미판정으로 유지하며 제품 수집기에는 호스트 검사를 추가하지 않았다.

## 두 플랫폼 장시간 실행

2026-12-29 11시 29분 KST 종료 · [요약과 지문](soak/summary.json) · [재검사](../../../../packages/cli/scripts/lifecycle/check.mjs)

| 개발 앱 | 초기 관찰부터 종료 표본까지 | 회전·복귀 | 탭 반영 | RSS 중앙값(KiB) | 스레드 중앙값 |
| --- | ---: | ---: | ---: | --- | --- |
| [iOS](soak/records/ios/run.json) | 606,693ms | 30회 | 120/120 | 299,952 → 302,048 | 22 → 22 |
| [Android](soak/records/android/run.json) | 612,096ms | 30회 | 120/120 | 212,032 → 212,432 | 30 → 32 |

초기와 후기 중앙값은 각각 6~10회차와 26~30회차에서 구했다. iOS의 30회 모두 전면 → 홈 → 백그라운드를 기록했다. Android에서 추가된 스레드는 두 개 모두 Binder였다. Android PSS 중앙값은 87,113 → 87,510 KiB였다. 두 플랫폼 모두 수치상 조사 기준 아래였다. 다른 실행에서 관찰한 스레드 증가와 간헐적인 입력·상태 누락의 원인은 미확정이다.

두 앱에서 빌드와 실행 오류를 차례로 주입하고 복구한 뒤 [iOS](soak/records/ios/recovered.png)와 [Android](soak/records/android/recovered.png)에서 탭 한 번씩을 추가로 확인했다. 이 장시간 실행은 [Android 보류 입력 만료 변경](../e05-android-expiry-2026-12-29/README.md) 전에 구성한 앱을 사용했다. 입력 만료 검사는 별도 실행이다. iOS 누수 도구가 두 번 모두 255로 끝나 새 실행과 보관본 재검사의 종료값은 모두 2다. Android 힙 누수도 판정하지 않았다.

```sh
proof=spec/internal/evidence/d06-devices-2026-12-29
node tools/ci/devices.mjs --verify "$proof"
node "$proof/verify.mjs"
node packages/cli/scripts/lifecycle/check.mjs "$proof/interrupted/continued" "$proof/interrupted/continued-loop"
node tools/ci/devices.mjs --verify-soak "$proof/soak"
```
