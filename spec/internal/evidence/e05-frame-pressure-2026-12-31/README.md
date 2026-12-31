# E05 · 일반 명령 대기열이 가득 찬 동안의 프레임 신호

2026-12-31 KST · 0.1.0-draft · [사전 기준](../../../../plan/e05-frame-pressure.md) · [명령과 프레임의 통계](../../0006-js-task-scheduler.md#프레임-신호의-교체와-폐기) · [CLI에서 읽기](../../0113-document-inspect.md#모바일-js-대기열)

## 대조 방법

[모바일 V8 실행 코드](../../../../spikes/js-compat/weighted/frame-pressure.inc)는 콜백 등록 뒤 JS 스레드에서 한 명령을 실행 중인 상태로 유지한다. 별도 호출자 65개가 같은 등급의 명령을 한 건씩 보낸다. 한 건만 용량 초과로 거절되고 일반 명령 64개가 대기할 때 신호를 보낸다. 큐 경합은 별도로 재시도한다. 통계 호출 자체로 JS 명령을 넣지 않는다.

1. 세대 1에 신호 1과 2를 보내고 같은 번호와 미래 세대로 각각 한 번 더 시도한다.
2. 일시정지로 대기 한 건을 버린 다음 이전 세대의 신호를 보낸다.
3. 세대 2에서 256개를 보낸다. 255개에는 최댓값의 경과 시간을, 마지막 한 건에는 0을 전달한다. JS 차단을 취소하고 대기하던 명령과 프레임을 실행한다. 첫 신호의 시간이 전달되면 콜백 시각이 0으로 잘려 검사에 실패한다.
4. 실행 후 JS에서 명령 64개가 끝난 뒤 양수 시각의 콜백이 딱 한 번 실행됐는지 확인한다. 통계에는 준비, 차단과 결과 확인까지 스크립트 67개 접수·회수와 1개 거절이 남는다. 첫 단계와 마지막 단계에서 C 버퍼가 한 바이트 부족할 때의 거절과 정확한 용량의 끝 NUL도 확인한다.

| 관찰 시점 | 명령 대기 | 신호 접수 | 교체 | 폐기 | 신호 거절 | 신호 대기 | 선택 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 첫 세대 | 64 | 2 | 1 | 0 | 2 | 1 | 0 |
| 일시정지 | 64 | 2 | 1 | 1 | 3 | 0 | 0 |
| 두 번째 세대 | 64 | 258 | 256 | 1 | 3 | 1 | 0 |
| 실행 후 | 0 | 258 | 256 | 1 | 3 | 0 | 1 |

[iPhone 16 iOS 26.2 시뮬레이터](ios.log)와 [Pixel 7 API 37 AVD](android.log)에서 엄격한 우선순위와 가중 순환을 각 5회, 총 20개 독립 프로세스로 확인했다. [기록 검사](replay.mjs)는 네 시점의 전체 통계를 CLI로 읽고 위 수치와 대조한다. 거절 수, 합계가 같은 교체와 폐기, 남은 신호를 변조한 경우 각각 거절했다. 기존 명령 대기열과 탭 자료도 재검사했다. 새 통계를 실제 개발 앱의 UI 트리나 실기기에서 수집한 결과는 없다. OS 신호 발생률, 클릭 지연과 화면 표시를 측정하지 않았다.

## 실패와 회귀 검사

[수정 전과 후](results.txt)에는 필드가 없던 Rust의 실패 세 건과 기존 CLI의 거절, 수정 후 실행 결과를 기록했다. 첫 검증을 통과한 뒤 재실행에서 [세대 변경 검사](../../../../crates/spinon-runtime/src/session/frames/tests.rs)가 실패했다. 접수 직후에 읽은 시각을 타이머 기한으로 넣어 프레임이 먼저 선택될 것이라고 가정했는데, 시각이 같으면 타이머가 먼저다. 접수 시각과 정확히 같은 기한을 넣어 타이머가 먼저 선택되고 프레임이 남는지 검사한 뒤, 타이머 없이 프레임을 꺼내도록 수정했다. 두 빌드에서 각 100회 재확인했다. 추가 런타임 검사 436개는 큰 Grid 자동 배치와 기본 문서 그리기 관련 412개를 필터로 제외했고 릴리스 전용 성능 검사 두 개는 무시했다.

```sh
export CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
cargo test --locked -p spinon-runtime --lib -- session::frames::tests:: session::scheduler:: session::tests::frames::
cargo test --locked -p spinon-runtime --lib --features weighted-app-scheduler,settings-host,network-host,cli-document-inspect -- session::frames::tests:: session::scheduler:: session::tests::frames::
cargo test --locked -p spinon-runtime --test priority_policy_comparison
sh tools/ci/runtime-document.sh
node --test packages/cli/test/tree.test.mjs tools/ci/runtime-document.test.mjs spikes/js-compat/weighted/check.test.mjs
node spec/internal/evidence/e05-frame-pressure-2026-12-31/replay.mjs
```

## 모바일 실행

[고정한 V8](../../../../tools/v8/v8-revision.txt)과 SDK로 [ARM64 실행 파일](../../../../spikes/js-compat/weighted/build.sh)을 만든다. 아래의 out은 새 디렉터리 경로다. device는 부팅한 iOS 시뮬레이터, serial은 실행 중인 AVD다. remote는 android 파일을 복사하고 실행 권한을 준 AVD 내 전용 경로다. 별도 기기 집합이나 ADB 서버를 쓸 때는 각각 전용 경로와 포트를 지정한다.

```sh
export CARGO_INCREMENTAL=0 CARGO_PROFILE_RELEASE_OPT_LEVEL=1 CARGO_PROFILE_RELEASE_DEBUG=0
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=32 CARGO_PROFILE_RELEASE_LTO=off
bash spikes/js-compat/weighted/build.sh "$out"
for i in 1 2 3 4 5; do
  for policy in strict weighted; do
    xcrun simctl spawn "$device" "$out/ios" "$policy" --frame-pressure
    adb -s "$serial" shell "$remote" "$policy" --frame-pressure
  done
done
```
