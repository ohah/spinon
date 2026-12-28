# E07 · 모바일 앱 반복 실행과 입력 복구

[판정 기준](../../../../plan/e07-lifecycle.md) · [입력 계약](../../0144-button-click.md#연속-입력) · [실행 도구](../../../../packages/cli/scripts/lifecycle/run.mjs) · [재검사](../../../../packages/cli/scripts/lifecycle/check.mjs) · [측정 소스 식별값](sources.sha256)

2026-12-29 01:31~01:43 KST. macOS 26.5.1 M4 Max, Xcode 26.2, NDK 27.1.12297006, Node 24.20.0, React 19.2.8, Vite 8.3.1이다. `0ee5376f8` 위의 이 변경에서 [회전 앱](../../../../packages/cli/scripts/rotation/app/App.jsx)을 전용 기기별로 새로 설치했다. 개발 세션의 실제 OS 입력과 화면을 사용했다. 두 세션과 별도 검증이 같은 호스트에서 겹쳤다. 속도 비교용 표본으로 사용하지 않는다.

## 30회씩 반복한 결과

| 관찰 | [Android 17 API 37.1, ARM64 16 KiB AVD](android/run.json) | [iPhone 17 Pro, iOS 26.2 ARM64 Simulator](ios/run.json) |
|---|---:|---:|
| 첫 관찰부터 반복 종료까지 | 607.357초 | 612.798초 |
| 가로·홈·복귀·세로 | 30회 | 30회 |
| 한 번에 4회씩 탭 / 타이머 / 프레임 콜백 | 120 / 120 / 120 | 120 / 120 / 120 |
| 회전 중 프로세스·앱 표시·버튼 교체 | 0회 | 0회 |
| 빌드 실패 중 유지 / 실행 실패 뒤 재시작 | 1 / 1 | 1 / 1 |
| 복구 후 탭 / 타이머 / 프레임 콜백 | 1 / 1 / 1 | 1 / 1 / 1 |
| 화면 | [처음](android/initial.png) · [종료](android/end.png) · [복원](android/recovered.png) | [처음](ios/initial.png) · [종료](ios/end.png) · [복원](ios/recovered.png) |

Android는 셸 입력과 UiAutomator, iOS는 [XCTest](../../../../packages/cli/scripts/lifecycle/Rotation.swift)를 사용했다. 정상 실행 중에는 기존 세션의 정지 횟수가 매번 1씩 증가했고 같은 버튼으로 복귀했다. 1세대의 빌드 실패는 기존 화면을 유지했다. 2세대에서 소스를 고친 뒤 3세대 첫 실행에 심은 App.jsx 둘째 줄 오류를 확인했다. 이때 트리 조회는 STALE이었고 3세대 제출 알림이 없었다. 4세대에서는 새 표시와 첫 입력을 확인했다. 복구 과정의 의도한 프로세스 교체는 반복 구간에서 제외했다.

## 메모리와 수명

세로로 돌아온 뒤 6~10회와 26~30회 중앙값을 비교했다. 결함을 넣어 재시작하기 전까지 같은 프로세스였다.

| 지표 | 앞 구간 | 뒤 구간 | 차이 |
|---|---:|---:|---:|
| Android RSS KiB | 212224 | 212672 | +448 |
| Android PSS KiB | 84598 | 85051 | +453 |
| Android 네이티브 힙 할당 KiB | 31099 | 31138 | +39 |
| Android 스레드 | 31 | 32 | +1 |
| iOS RSS KiB | 138144 | 133264 | −4880 |
| iOS 스레드 | 23 | 23 | 0 |

앱의 RSS와 스레드 수 증가가 사전 기준을 넘지 않았다. [참조 수명 단위 검사](../../../../crates/spinon-ffi/src/runtime_gpu/tap_history/tests.rs)는 기록이 네 개를 넘거나 번호가 끊기거나 호스트의 기록을 폐기할 때 이전 문서·장면의 약한 참조가 만료되는지 확인한다. iOS `leaks`는 [시작](ios/leaks-initial.txt)과 [종료](ios/leaks-end.txt) 모두 DYLD 정보를 읽지 못해 255로 끝났다. 이 값은 누수 0건을 뜻하지 않는다. 기기 메모리 전수 분석, 밤샘 사용, OS의 메모리 부족 종료, GPU 드라이버 영구 손실과 실기기는 미검증이다.

## 실패와 원인

- 최초 네 탭은 [Android 3회](initial/p2-android.json), [iOS 1회](initial/p1-ios.json)만 반영됐다. [Android 진단 결과](initial/p4-android.json)는 [세 번째 메인 순번 5와 렌더 순번 6](initial/dispatch-android.txt)을 보였다. [iOS 진단 결과](initial/p4-ios.json)는 [한 번은 앞 탭 처리 중에 시작하고 한 번은 시작 후 순번이 달라진 탭](initial/dispatch-ios.txt)이 빠졌다. OS 전달과 표시 순서의 진단 로그는 별도 사본으로만 수집했다.
- 네 결과의 실제 위치와 일반 버튼을 대조한 첫 수정이 한 번 성공한 뒤 [Android 3회](initial/p6-android.json)가 다시 관찰됐다. iOS [첫 장시간 시험](initial/long1-ios.json)도 15회째 60회 중 59회만 표시했다. 당시 모든 입력의 거절 지점을 기록하지 않았으므로 같은 원인으로 단정할 수 없다.
- 간격을 두고 네 탭씩 열여섯 번 넣은 진단 앱에서 [46회](initial/p7-android.json)와 [51회](initial/p8-android.json)를 기록했다. [앞 입력 처리 중 종료](initial/busy-android.txt)와 [V8의 호출 전 대상 거절](initial/actor.txt)이 확인됐다. 실행 전 거절을 별도 상태로 구별하고 앞 탭의 응답을 기다리는 한 건을 같은 입력 세대에서만 전달한다. [Android 첫 수정 후 64회](burst/android-first.json)에 이어 같은 최종 수정의 [Android 64회](burst/android.json)와 [iOS 64회](burst/ios.json)도 확인했다.
- 새 결과가 같은 버튼을 유지해야 한다. [별도 두 번들러 회귀](../e07-touch-2026-12-29/README.md)로 교체·취소를 검사했다. [공통 C++ 검사](../../../../packages/cli/scripts/platform/check.cc)에서 읽기 7건, 탭 전달 14건을 분리했다. JS 실패, 큐·시간·레이아웃 오류와 두 번째 대상 거절에서도 무한 반복하거나 처리기를 두 번 실행하지 않는다.
- 수집기 준비 중 첫 제출 전 STALE과 런타임 오류 줄 번호의 JSON 위치를 잘못 읽어 각각 `error.code`와 `data.line`으로 바로잡았다. 진단용 분리 사본에서 누락한 Cargo 경로는 동일한 저장소의 빌드 입력을 사용해 고쳤다. 이 준비 실행은 표에서 제외했다.

## 재현

전용 AVD와 XCTest에서 사용할 수 있는 깨끗한 시뮬레이터를 지정한다. 기기별 결과 폴더는 새로 생성한다. Android는 시작 시 회전 설정을 보관했다가 원래 상태로 복구한다. iOS는 세로에서 시작해 세로로 복귀한다. 두 앱 모두 테스트 종료 시 개발 세션을 종료한다.

```sh
g=packages/cli/scripts/lifecycle
root=$(mktemp -d)
node "$g/run.mjs" "$root/android" android "$avd"
SPINON_SIM_DEVICE_SET="$HOME/Library/Developer/CoreSimulator/Devices" node "$g/run.mjs" "$root/ios" ios "$udid"
node "$g/check.mjs" "$root/android" "$root/ios"
proof=spec/internal/evidence/e07-lifecycle-2026-12-29
node "$g/check.mjs" "$proof/android" "$proof/ios"
```

별도 사본에서 [진단용 반복 횟수 변경](burst/fixture.diff)을 `git apply --unidiff-zero`로 적용한 뒤 run.mjs의 기기 번호 뒤에 `probe`를 추가하면 64회 조건이다. 원래 probe는 4회다. 화면 파일은 본문에서 직접 열 수 있다. 재검사기는 PNG 서명, OS 트리와 제출 기록의 교차 조건을 대조하고 각 기록을 복사해 누락·중복·번호·시간 등을 바꾼 여덟 실패 조건을 거절한다.
