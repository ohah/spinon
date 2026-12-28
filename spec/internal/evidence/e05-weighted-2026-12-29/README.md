# E05 · 가중 순환과 대기열 포화

2026-12-29 · `0.1.0-draft` · [계약](../../0006-js-task-scheduler.md#가중-순환-세션) · [사전 판정](../../../../plan/e05-weighted-session.md)

## 작업 선택과 실행

[독립 모델](../../../../crates/spinon-runtime/tests/priority_policy_comparison.rs)과 [세션 선택기 시험](../../../../crates/spinon-runtime/src/session/scheduler/select/tests.rs)에서 매번 세 등급을 보충해 4,096회 선택했다. 기존 순서는 4,096·0·0건, 가중 순환은 2,521·1,260·315건이었다. 실제 선택기에 13개 시작 위치와 비어 있지 않은 7개 조합을 입력했다. 특정 등급이 계속 준비됐지만 아직 선택되지 않은 모든 경로를 따라가면 입력 6회, 일반 10회, 배경 13회가 끝날 때 남은 경로가 없다. 이는 대기 시간과 JS 자체의 종료를 보장하지 않는다.

[V8 시험기](../../../../spikes/js-compat/weighted/main.cc)는 고정 V8 7b50b62cb18f28617959e8452e2cd18195b38bcf와 Rust 1.100.0 릴리스 정적 라이브러리를 연결한다. iOS 26.2 iPhone 17 Pro Simulator와 Android 17 API 37.1 ARM64 AVD에서 매번 새 프로세스를 사용했다. [바이너리 해시](v8/programs.sha256) · [시작 시각](v8/starts.txt)

| 대상 | 엄격한 순서에서 첫 배경 작업 | 가중 순환에서 첫 배경 작업 |
| --- | --- | --- |
| iOS | [59](v8/ios-strict-1.txt)·59·59·59·59 | [13](v8/ios-weighted-1.txt)·13·13·13·13 |
| Android | [59](v8/android-strict-1.txt)·58·58·59·58 | [13](v8/android-weighted-1.txt)·13·13·13·13 |

배경 등급의 차단 작업이 시작한 뒤 입력·일반·배경 등급으로 각각 42·16·7건을 요청했다. 매번 한 건이 -5로 거절됐다. 거절된 등급에 따라 기존 방식의 첫 배경 순번이 달랐다. 차단 작업 취소 -8 뒤 요청별 seq로 구성한 FIFO 예상 순서와 JS 안에서 매긴 실행 순번이 1,280건 모두 같았다. 소유 스레드와 콜백 스레드가 일치했고 새 호출에서 65번째 증가만 관찰했다. [검사기](../../../../spikes/js-compat/weighted/check.mjs)는 헤더와 각 호출 결과, 거절·취소·재호출까지 검사한다.

```sh
bash spikes/js-compat/weighted/build.sh "$out/bin"
bash spikes/js-compat/weighted/run.sh "$out/bin" "$out/runs" "$serial" "$udid"
node spikes/js-compat/weighted/check.mjs "$out/runs"
node spikes/js-compat/weighted/check.mjs spec/internal/evidence/e05-weighted-2026-12-29/v8
```

## 문서 앱에서 관찰한 한계

Vite 8.3.1의 React 개발 문서 앱에서 `SPINON_CLI_WEIGHTED_TASKS=1`로 [E07 단축 실행](../../../../packages/cli/scripts/lifecycle/run.mjs)의 probe를 사용했다. [iOS](ios/run.json)에서는 회전 후 4건과 오류 복구 뒤 1건을 입력·타이머·프레임에서 각각 확인했다. leaks는 상태 255로 실패했다. [Android](android/run.json)는 4건 중 3건만 표시해 실패했다. exit 0은 개발 프로세스 종료 상태다. 이 관찰로 누락 원인을 확정할 수 없다.

- [별도 Android 진단 64건](android/e05d4.json)과 [순서 로그](android/e05d4.txt)에서 down 64건 가운데 dispatch 47건, 이미 대기 중인 탭이 있는 press 14건, 다른 터치 중 대기 탭을 놓친 show 3건을 확인했다. JS 실행 전 거절을 다시 검사한 38건은 모두 성공했다.
- [기존 순서에 지연을 더한 대조](android/e05d5.json)와 [로그](android/e05d5.txt)에서는 컨트롤 순번이 같은 탭의 렌더 처리 직전에 190ms 기다려 4건 중 2건을 전달했다. 한 건만 보관하는 Android 터치 경로가 두 정책에서 누락을 만들 수 있다. 별도 복사본의 초기 두 실행은 각각 Cargo 경로와 이전 트리 수신 코드 문제로 입력 전에 중단됐다. 진단 로그와 지연은 앱에 넣지 않았다.

모바일 문서 앱은 기본 정책을 유지한다. 이 실험은 실제 화면 합성 지연, 실기기 성능과 공유 실행기 비교를 판정하지 않는다.
