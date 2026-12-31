# E05 · 프레임을 기다리는 동안 신호를 교체할 때의 순서

2026-12-31 · 0.1.0-draft · [비교 기준](../../../../plan/e05-frame-coalescing.md) · [스케줄러](../../0006-js-task-scheduler.md#가중-순환-세션) · [호스트 신호](../../0091-frame-requests.md)

일반 명령보다 먼저 대기하던 프레임이 최신 신호를 받을 때마다 뒤로 밀렸다. 두 정책 모두 일반 등급에서 가장 먼저 준비된 작업을 고르는데, 신호를 교체할 때마다 순서 비교에 쓰는 시각도 바뀌었다. 일반 명령을 하나씩 계속 채운 입력에서 프레임을 4,096번 연속 건너뛰었다. 실제 앱에서 발생하는 빈도는 측정하지 않았다.

[대기 중인 프레임](../../../../crates/spinon-runtime/src/session/frames.rs)은 최초 접수 시각과 최신 신호를 분리한다. [선택기](../../../../crates/spinon-runtime/src/session/scheduler/select.rs)는 대기 시작 시각으로 처리 순서를 정한다. 작업자가 콜백을 실행할 때는 최신 신호의 경과 시간에 그 신호를 받은 뒤 기다린 시간만 더한다. 첫 대기 시각까지 거슬러 올라가면 콜백에 실제보다 이른 시간이 전달된다.

## 실제 대기열과 작업자

기준 커밋은 `d4ed744ea`다. 기존 검사 13개는 통과했다. [수정 전](before.log)에 새 선택기 검사 네 개를 추가하자 연속 교체, 타이머 사이의 교체, 꽉 찬 명령 큐의 세 검사가 실패했다. [수정 후](after.log)에는 새 [선택기 검사](../../../../crates/spinon-runtime/src/session/frames/tests.rs) 네 개와 [작업자 검사](../../../../crates/spinon-runtime/src/session/tests/frames.rs) 한 개를 포함해 18개 모두 통과했다. 같은 실행 파일로 20회 더 반복했다.

| 같은 등급을 4,096번 선택 | 수정 전 프레임 | 수정 전 일반 명령 | 수정 후 프레임 | 수정 후 일반 명령 |
| --- | ---: | ---: | ---: | ---: |
| 엄격한 우선순위 | 0 | 4,096 | 2,048 | 2,048 |
| 가중 순환 | 0 | 4,096 | 2,048 | 2,048 |

- 프레임이 먼저 기다리고 새 일반 명령은 직전 명령을 소비한 경우에만 넣는다. 매번 선택 전에 더 높은 번호의 신호를 넣었다. 수정 후 프레임과 명령이 차례로 번갈아 실행됐다. 위 비율은 이 입력에 한정한다.
- 먼저 또는 동시에 만료된 타이머가 프레임을 앞선다. 대기 중 교체, 중복 신호 거부와 같은 세대의 재활성화는 프레임의 차례를 바꾸지 않는다. 선택, 보류와 세대 변경 뒤에는 이전 위치를 재사용하지 않는다.
- 대기 명령이 64개이고 추가 명령을 거절해도 신호 교체에 명령 공간을 쓰지 않았다. 입력 명령 8건이 먼저 실행됐다. 가중 순환에서 프레임도 일반 등급 한 차례를 썼다.
- Rust 작업자와 대역 V8에서는 앞선 일반 명령, 최신 프레임 한 건, 뒤따른 일반 명령 순이었다. 대역이 반환한 프레임 오류는 바로 뒤 명령의 응답에 한 번만 포함됐다.

## 모바일 V8

[프레임 실험](../../../../spikes/js-compat/weighted/frame-order.inc)은 프레임을 요청한 뒤 실행 중인 JS가 다음 작업을 막는 동안 일반 명령, 첫 신호, 일반 명령, 교체 신호 순으로 넣는다. 첫 신호는 경과 시간이 `u64::MAX`여서 세션 시계로 바꾸면 0이 된다. 두 번째 신호는 0µs로 넣었다. 대기 수가 1과 2가 되는 것을 각각 확인한 뒤 신호를 접수했다. 차단 명령을 취소하고 새 신호의 콜백 시각이 0보다 크고 현재 시각 이하인지 검사했다.

| 실행 환경 | 엄격한 우선순위 | 가중 순환 | 모든 실행에서 확인한 순서 |
| --- | ---: | ---: | --- |
| [iPhone 16 Simulator · iOS 26.2](ios.log) | 10/10 | 10/10 | before, frame, after |
| [Pixel 7 AVD · Android API 37](android.log) | 10/10 | 10/10 | before, frame, after |

각 실행은 별도 프로세스다. [기록 대조](replay.mjs)로 정책별 순서, 스크립트 5회 접수와 회수, 최대 대기 2건, 프레임 선택 1회, 나머지 출처 0건과 최종 빈 큐를 확인했다. iOS와 Android 모두 ARM64 실행 파일을 사용했다. Android의 첫 시도에서는 디스크 여유가 부족해 가상 기기를 시작하지 못했다. 임시 RAM 디스크에 별도 AVD를 만들어 부팅한 뒤 실행한 20건을 기록했다.

## 다시 검사하기

[Rust 결과](results.log)는 Rust 1.100.0으로 검사한 로컬 결과다. 전체 런타임의 842개 검사가 통과했고 릴리스 전용 성능 검사 두 개는 기본 설정대로 제외했다. 네트워크와 설정 호스트를 함께 켠 빌드에서도 18개가 통과했다. 이 빌드에서 실제 네트워크 트래픽과 설정 응답을 동시에 발생시키지는 않았다. [CI 실행 명령](../../../../tools/ci/runtime-document.sh)은 새 다섯 검사 중 하나라도 성공 기록이 없으면 실패한다.

```sh
export CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
cargo test --locked -p spinon-runtime --lib
cargo test --locked -p spinon-runtime --lib -- session::frames::tests:: session::scheduler:: session::tests::frames::
cargo test --locked -p spinon-runtime --lib --features weighted-app-scheduler,settings-host,network-host -- session::frames::tests:: session::scheduler:: session::tests::frames::
cargo test --locked -p spinon-runtime --test priority_policy_comparison
cargo fmt --all -- --check
cargo clippy --locked -p spinon-runtime --lib --tests -- -D warnings
sh tools/ci/runtime-document.sh
node --test tools/ci/runtime-document.test.mjs
node --test spikes/js-compat/weighted/check.test.mjs
node spec/internal/evidence/e05-frame-coalescing-2026-12-31/replay.mjs
```

[고정한 V8](../../../../tools/v8/v8-revision.txt), iOS Simulator SDK 26.2와 Android NDK 27.1.12297006으로 [실행 파일](../../../../spikes/js-compat/weighted/build.sh)을 빌드했다. 다음 명령의 `out`은 새 출력 경로다. `device`는 부팅한 Simulator의 식별자, `serial`은 AVD의 일련번호, `remote`는 AVD에 복사해 실행 권한을 준 android 파일의 경로다. 별도 기기 집합을 쓴 경우 simctl에 해당 경로를 지정한다.

```sh
export CARGO_PROFILE_RELEASE_OPT_LEVEL=1 CARGO_PROFILE_RELEASE_CODEGEN_UNITS=32
export CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=off
bash spikes/js-compat/weighted/build.sh "$out"
for index in $(seq 1 10); do
  for policy in strict weighted; do
    xcrun simctl spawn "$device" "$out/ios" "$policy" --frame-order
    adb -s "$serial" shell "$remote" "$policy" --frame-order
  done
done
```

이 실험은 호스트 신호를 직접 전달한다. 화면 표시, OS 프레임 공급 주기, 일반적인 앱 부하에서의 빈도와 실기기 입력 지연은 측정하지 않았다. 엄격한 우선순위에 입력만 계속 들어오면 일반 등급의 프레임도 기다릴 수 있다. 앱의 기본 정책은 바꾸지 않았다.
