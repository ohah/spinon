# C24.1 · 기본 HTML의 전환

2027-01-02 · [비교 기준](../../../../plan/c24-1-root-html-transitions.md) · [계약 0081](../../0081-c04-12-root-html-default-runtime.md#값이-바뀌는-동안의-전환) · [앱 예제](../../../../packages/cli/examples/transition/App.jsx) · [검사 도구](../../../../packages/cli/scripts/transition/check.mjs)

## 중간 화면

누르는 즉시 가운데 값으로 가서 30초 동안 머무는 `steps(2, start)` 전환으로, 기기의 속도와 관계없이 전환 중의 화면을 찍었다. 가운데 단추를 눌러 일곱 상자의 불투명도, 배경색, 이동, 너비, 회전과 축소, 지연한 불투명도, 펼친 높이를 함께 바꿨다.

| 실행 환경 | 처음 | 전환의 가운데 | 짧은 전환을 세 번 마친 뒤 |
| --- | --- | --- | --- |
| Chrome 159, 배율 1 | [화면](web-initial.png) | [화면](web-held.png) | [화면](web-played.png) |
| Android 17 API 37 ARM64 에뮬레이터, 배율 2.625 | [화면](android-initial.png) | [화면](android-held.png) | [화면](android-played.png) |
| iPhone 17 Pro iOS 26.2 시뮬레이터, 배율 3 | [화면](ios-initial.png) | [화면](ios-held.png) | [화면](ios-played.png) |

화면을 찍은 뒤 [Grid 트랙의 음수를 막는 수정](../../../../vendor/stylo/PATCHES.md#2027-01-02)을 더했다. 이 예제에는 Grid가 없다.

색이 고른 지점 47,398곳의 RGB가 Chrome과 모두 같다. 글자와 비스듬한 가장자리는 글꼴과 배율에 따라 달라 제외했다.

## 프레임마다 읽은 값

0.6초짜리 전환을 세 번 실행하면서 `requestAnimationFrame`마다 `getComputedStyle`로 불투명도를 읽었다. 서로 다른 값이 차례대로 늘거나 줄었고 끝 값도 같았다.

| 실행 환경 | 읽은 서로 다른 값의 수 |
| --- | --- |
| Chrome | 27, 37, 37 |
| Android | 27, 35, 38 |
| iOS | 27, 36, 36 |

처음 구현에서는 Android 5~11개, iOS 2~6개만 읽혔다. 화면은 [약 17ms마다 새로 제출](android-frames.txt)됐지만 OS 프레임 신호가 JS와 계산을 함께 깨워 조회가 잠금과 겹쳤고, 그때마다 `InvalidStateError`가 났다. [조회 계약](../../0142-layout-read.md#소유와-비용)을 고친 뒤의 값이 위 표다.

## 전환 중의 입력

0.6초짜리 전환이 진행되는 동안 같은 단추를 세 번씩 이어 눌렀다. 누를 때마다 방향이 바뀌므로 끝 값과 횟수로 빠진 입력을 확인할 수 있다.

| 실행 환경 | 누른 간격 | 처리한 입력 |
| --- | --- | --- |
| Android | 약 0.2초 | 9번 가운데 9번 |
| iOS | 세 번에 약 0.4초 | 36번 가운데 36번 |

iOS에서 터치 명령을 서로 겹쳐 보낸 앞선 실행의 첫 묶음은 세 번 가운데 두 번만 처리됐다. 명령을 차례대로 보낸 위 실행에서는 다시 나타나지 않았다. 움직이는 단추를 누르는 경우는 [탭 기록 검사](../../../../crates/spinon-ffi/src/runtime_gpu/tap_history/tests.rs)에서만 확인했다.

## 계산 시간

작은 문서도 한 번 계산하는 데 약 20ms가 걸렸다. 계산마다 시스템 글꼴을 다시 찾았기 때문이다. 글꼴 엔진을 작업 스레드에 보관한 뒤의 [측정](frame-cost.txt)은 다음과 같다. macOS 호스트의 릴리스 빌드이며 기기의 성능을 나타내지 않는다.

| 요소 수 | 프레임 하나, 이전 | 프레임 하나, 이후 |
| ---: | ---: | ---: |
| 49 | 19.6ms | 1.3ms |
| 201 | 24.3ms | 4.8ms |
| 1,001 | 42.1ms | 23.1ms |

요소 1,001개를 모두 그리는 문서는 아직 60Hz의 한 프레임인 16.7ms를 넘는다. 바뀐 요소만 다시 계산하지 않고 문서 전체를 계산한다.

## 다시 검사하기

```sh
node tools/css-reference/verify-root-html-transitions.mjs
node packages/cli/scripts/transition/check.mjs --verify spec/internal/evidence/c24-transitions-2027-01-02
cargo test --locked -p spinon-runtime --lib -- transitions:: a_transition_recomputes
cargo test --locked -p spinon-ffi --lib --features ota-preview a_button_keeps_receiving_taps
```

첫 명령은 Chrome 159와 `agent-browser`로 기준을 다시 읽는다. 두 번째는 보관한 화면과 [실행 기록](report.json)을 대조한다. 앱을 다시 실행하려면 `check.mjs <새 폴더> <에뮬레이터> <시뮬레이터> <idb 소켓>`을 쓴다.

실기기, 화면에 실제로 표시된 시각과 전력, 전환 중 접근성 탐색은 확인하지 않았다.
