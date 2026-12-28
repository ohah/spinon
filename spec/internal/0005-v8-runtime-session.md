# 내부 인터페이스 0005 · V8 런타임 세션 실험

**상태:** 실험 전용 · **인터페이스 버전:** `0.1.0-draft` · **공개 API:** 아님 · **분리 후 검증:** 저장 공간 확보 뒤 Bun 1개·Rust 33개 테스트, Android ARM64 빌드·에뮬레이터 실행, iOS 시뮬레이터 빌드·자동 실행 통과. 후속 실제 V8 우선순위 단일 배치 검증은 Android 16 에뮬레이터와 iPhone 17 Pro / iOS 26.2 시뮬레이터에서 통과했다. 장기 기아·공정성, 실기기와 JITless 검증은 미완료

이 문서는 한 JavaScript 런타임 세션이 V8 Isolate 하나를 소유하는 실험 인터페이스다. `spinon-runtime`이 Rust 전용 OS 스레드에서 V8을 초기화하고 일반 V8 호출을 직렬 처리한다. `spinon-ffi`는 플랫폼용 C ABI의 인자·버퍼·불투명 핸들을 검사하고 런타임 호출에 위임한다. Android와 iOS 개발 화면에서 입력·취소·재사용·종료 경계를 확인한다. 이 구현은 제품 스레드 정책이나 R06 완료를 뜻하지 않는다. 결정된 기본 실행 방향과 미정 구현 경계는 [UI 트리·이벤트 명세](../0002-ui-tree-events.md)를 따른다.

## 검증 대상

- Android ARM64 앱 경로: V8 소스의 `out/boson-android-mac/args.gn`에서 `v8_jitless = false`를 확인했다. Android 16 에뮬레이터에서 백그라운드 입력, 실제 V8 취소 후 같은 Isolate 재사용, Activity 종료·세션 재생성, 플랫폼 작업 대기열 압력을 확인했다.
- Android 취소 UI: 기본 APK에서 긴 평가 시작·취소 버튼의 활성 전이와 실행 중 UI 입력을 확인했다. 취소 요청 `status=0`, 실제 평가 종료 `status=-8`, 취소 중 접수한 dispatch `status=0`을 확인하고 화면에는 `취소 완료`를 표시한다. 상세 원본은 [Android 긴 JavaScript 입력·취소 근거](evidence/s03-android-long-js-ui-2026-10-05.md)에 둔다. 이는 진단 화면 상태 검증이며 장시간 작업을 계속 실행하면서 JS 이벤트를 선점 처리하는 기능은 아니다.
- iOS ARM64 시뮬레이터: iPhone 17 Pro / iOS 26.2에서 백그라운드 부팅, 수동 UIKit 입력, 실제 V8 무한 평가 취소 후 대기 이벤트 처리, 세션 종료·재생성을 확인했다. 분리 후 빌드에서도 자동 시나리오를 다시 통과했다. 시뮬레이터 V8 GN 설정은 `v8_jitless = false`다. 실기기 실행과 JITless 기기 정책은 확인하지 않았다.
- 우선순위 선택: Android 16 ARM64 에뮬레이터와 iPhone 17 Pro / iOS 26.2 시뮬레이터에서 실제 V8 차단 작업을 취소한 뒤 섞어서 접수한 여섯 작업의 strict-priority 선택 및 등급별 FIFO를 확인했다. 두 환경의 V8 GN 설정은 `v8_jitless = false`다. 추가로 Android 16 ARM64 에뮬레이터에서 별도 세션을 열어 높은 등급 작업 159개가 먼저 실행되고 먼저 접수된 `background` 작업이 마지막에 선택되는 유한 유입 사례를 최종 코드로 다섯 번 확인했다. 무한 유입 기아·공정성 정책은 검증하지 않았다. [기본 단일 배치 기록](evidence/r06-priority-simulators-2026-09-30.md) · [Android 유한 유입 기록](evidence/r06-priority-fairness-android-2026-10-08.md).
- 공개 DOM·HostDocument·GPU·React·Fetch·Promise·타이머 API는 범위 밖이다.
- 스레드 수·공정성·성능에 관한 비교 결론은 내리지 않는다.

## 소유권과 호출 순서

1. `spinon_runtime_session_new`는 `spinon-js-runtime` OS 스레드를 만들고 그 스레드에서 V8 Isolate와 Context를 생성한다.
2. 해당 세션의 `eval`, 이벤트 `dispatch`, Isolate 해제는 이 스레드에서만 실행한다. Rust 콜백도 현재 동기 호출이므로 같은 스레드에서 실행된다.
3. C ABI `eval`과 `dispatch`는 결과를 기다리는 동기 함수다. 플랫폼 UI 스레드에서 직접 호출하지 말고 별도 실행기에서 호출해야 한다.
4. [가중 순환 세션](0006-js-task-scheduler.md#가중-순환-세션)을 따로 선택할 수 있다. 다음은 기존 생성 함수의 규칙이다. 런타임 명령 큐는 `spinon-runtime`에서 소유하고 `spinon-core::PriorityQueue`의 세 FIFO를 사용한다. 각 작업 경계에서 `user-blocking`, `user-visible`, `background` 순으로 처음 비지 않은 큐의 앞 작업을 고른다. 같은 등급에서는 접수 FIFO를 유지하고, 실행 중 JavaScript는 선점하지 않는다. 일반 기아 방지는 두지 않으므로 높은 등급의 작업이 이어지면 낮은 등급이 굶을 수 있다. 지연 작업 큐가 없어 Chromium selector의 지연/즉시 작업 보정은 포함하지 않는다. 총 대기 용량 64개는 실험 설정이며 포화 시 새 작업을 즉시 거부한다. Android/iOS 플랫폼 대기열과는 별도 용량이고, 단계 간 backpressure는 미정이다.
5. 보고서에는 호출자·소유자·마지막 콜백 OS thread ID와 제출 잠금, 제어 잠금, scheduler 잠금, 큐 체류, V8 호출, 응답 대기 시간을 별도로 기록한다. `queue_residence_us`는 scheduler 잠금과 용량 검사를 지난 뒤 큐 삽입 직전부터 worker 수신까지다. 구버전 `queue_wait_us`는 제출 시작부터 worker 수신까지 재서 scheduler 잠금 대기를 포함할 수 있으므로 새 값과 직접 비교하지 않는다. `v8_call_us`는 C++ V8 구간의 wall time이며 CPU 시간은 Perfetto scheduler trace로 별도 확인한다. 취소 요청과 실제 V8 종료는 별도 값이다. `-8`은 요청이 있었고 V8 `TryCatch::HasTerminated()`도 참일 때만 반환한다.

## 취소와 종료

- `spinon_runtime_session_cancel`은 실행 중인 JS에만 취소를 요청한다. 대기 중인 명령은 취소하지 않는다. 실행이 없으면 `1`, 요청을 보냈으면 `0`이다.
- 고정된 V8 헤더는 `TerminateExecution()`을 V8 lock을 얻지 않은 다른 스레드에서도 부를 수 있다고 명시한다. 이 실험은 이 함수만 소유자 밖에서 호출한다. 다른 V8 핸들·Context 조작은 외부에서 하지 않는다.
- 취소 제어 경로는 플랫폼 UI 메인 스레드가 아니라 JS 소유 스레드와 분리된 플랫폼 제어 실행기다. 여기서 허용하는 외부 V8 호출은 고정한 V8 API가 명시적으로 허용하는 실행 중단 요청뿐이다. `CancelTerminateExecution()`, 다른 V8 핸들 조작과 Isolate 해제는 소유자 스레드에서 처리한다.
- 작업자가 JS 호출에서 돌아온 뒤 소유자 스레드가 `CancelTerminateExecution()`을 호출해 다음 명령을 허용한다. 가짜 엔진 단위 테스트 외에도 Android 에뮬레이터와 iOS 시뮬레이터에서 실제 V8 무한 평가를 취소한 뒤 같은 Isolate로 대기 이벤트를 실행하고 성공을 확인했다. 실기기 및 JITless 구성은 미검증이다.
- `RuntimeSession::shutdown()`은 제출 잠금으로 `Closing` 전환과 새 접수 사이의 순서를 고정하고, 활성 JS를 취소한 뒤 큐를 닫는다. 이미 큐에 있던 명령은 owner 작업자가 종료 오류 `-6`으로 응답한 뒤 V8 세션을 해제한다. 종료 요청은 같은 `shutdown_gate`에서 직렬화되며 작업자를 join한다. `Drop`도 이 경로를 호출한다. join 제한 시간은 없다.
- unwind을 사용하는 Rust 빌드에서 작업자 thread가 panic하면 join 오류를 반환하고 아직 대기 중인 호출은 `-7`로 끝낸다. 세션의 runtime pointer를 비워 이후 cancel이 stale pointer에 접근하지 않게 한다. owner가 사라진 V8 객체는 다른 thread에서 해제하지 않으므로, panic 시점에 따라 V8 자원이 프로세스 종료까지 남을 수 있다. mobile release의 panic=abort나 C ABI 경계를 넘는 panic 복구를 보장하지 않는다.
- `spinon_runtime_session_free`는 raw C ABI 포인터를 해제하므로 다른 eval/dispatch/cancel/memory-pressure 호출과 동시에 호출하면 안 된다. 플랫폼 어댑터는 세션 포인터가 유효한 동안 진행 중 호출을 취소·대기한 뒤 `free`해야 한다. 내부 Rust shutdown 검증은 세션 소유 객체를 살려 둔 채 닫기와 제출이 경합하는 경우를 검사하며, raw 포인터 해제와 FFI 호출의 동시 실행을 허용하지 않는다.
- 실제 V8 개발 진단 `spinon_runtime_shutdown_probe()`는 활성 무한 평가 1개와 대기 eval 3개를 만든 뒤 별도 Rust thread에서 shutdown을 시작한다. 활성 작업의 `-8`, 대기·종료 후 eval/dispatch의 `-6`, 반복 종료, runtime 포인터 해제와 작업자 join을 검사한다. Android·iOS 시뮬레이터 실행 근거는 [S03.3 종료 경합 기록](evidence/s03-shutdown-2026-10-05.md)에 있다. 이 진단은 pending Promise/native host 작업이나 강제 프로세스 종료를 포함하지 않고, R06 또는 S03.3 제품 완료를 뜻하지 않는다.
- 두 모바일 시뮬레이터를 함께 빌드·실행하는 명령은 `mise exec -- bun run verify:s03-shutdown:simulators`다. 검증기는 저장소 내 고정 V8 checkout을 기본으로 사용하며, 별도 경로라면 `SPINON_V8_DIR`에 지정한다. `SPINON_S03_SHUTDOWN_OUTPUT_DIR`로 새 증거 폴더를 지정할 수 있다. pinned revision과 Android·iOS Simulator의 `v8_jitless=false`를 빌드 전에 확인한다. 종료 응답 deadline을 넘기면 취소를 다시 요청하고 진단은 실패한다. OS thread를 강제 종료할 수 없으므로 V8 호출이 반환하지 않는 경우 background 종료 thread가 남을 수 있으며, 제품 shutdown 자체의 join에도 제한 시간은 없다.
- [세션 예약 작업](0084-runtime-tasks.md)은 소유 스레드에서 타이머와 마이크로태스크를 처리한다. 비동기 네이티브 결과 전달, 앱 백그라운드 전환과 종료 중 전달은 미정이다.

실험의 제어 실행기와 64개 대기 용량을 제품 스케줄러 계약으로 일반화하지 않는다. 기본 우선순위 선택은 [0006 JavaScript 작업 스케줄러](0006-js-task-scheduler.md)의 Chromium 참고 규칙을 따른다.

## Rust 내부 API

아래 API는 `crates/spinon-runtime`이 같은 Cargo 워크스페이스의 `spinon-ffi`에 제공하는 내부 Rust 인터페이스다. 앱 작성자용 API가 아니며, 버전 있는 외부 호환성 약속도 아니다.

| 항목 | 시그니처·결과 | 동작 |
| --- | --- | --- |
| 세션 생성 | `RuntimeSession::new() -> Result<(RuntimeSession, String), String>` | 전용 OS 스레드와 V8 Isolate 준비를 기다리고 시작 보고를 반환한다. 초기화 실패는 오류 문자열로 돌려준다. |
| JavaScript 평가 | `eval(&self, source: &str, priority: TaskPriority) -> OperationResponse` | 작업을 제한된 우선순위 큐에 넣고 완료를 기다린다. Rust 문자열에 NUL이 있으면 인자 오류 `-1`을 돌려준다. |
| 이벤트 전달 | `dispatch(&self, node_id: i32, priority: TaskPriority) -> OperationResponse` | 지정한 노드 ID 이벤트를 같은 Isolate 소유 스레드에서 처리한다. |
| 메모리 압박 통지 | `notify_memory_pressure(&self, level: MemoryPressureLevel) -> i32` | 호스트가 선택한 단계를 V8 Isolate에 전달한다. 자동 OS 신호 연결이나 압박 판단 시점은 포함하지 않는다. |
| 우선순위 진단 | `run_priority_probe() -> Result<String, String>` | 새 세션에서 실제 V8 단일 배치의 세 등급 선택·등급별 FIFO와 callback owner thread를 검사한다. 앱 API가 아닌 개발용 진단이다. |
| Android 유한 유입 진단 | `run_priority_fairness_probe() -> Result<String, String>` | Android 개발 화면에서 별도 세션의 64개 큐 용량, 높은 등급 159개 FIFO, 먼저 접수한 낮은 작업이 마지막에 선택되는지를 검사한다. 무한 유입·공정성 보장은 검증하지 않는다. 공개 앱 API가 아니다. |
| 종료 진단 | `run_shutdown_probe() -> Result<String, String>` | 실제 V8의 활성 평가 취소, 큐 명령 거부, 종료 후 접수 거부, 반복 종료와 worker join을 검사한다. 앱 API가 아닌 개발용 시뮬레이터 진단이다. |
| 취소 | `cancel(&self) -> i32` | 실행 중 평가 취소 요청은 `0`, 실행 중 작업 없음은 `1`, 실패는 음수다. 대기 작업은 취소하지 않는다. |
| 응답 | `OperationResponse { status, report }` | Rust 상태 코드와 진단 보고 문자열이다. C 버퍼 복사는 FFI 어댑터가 맡는다. |
| 종료 | `Drop for RuntimeSession` | 새 작업을 막고 활성 JS 취소를 요청한 뒤 큐를 닫고 작업자 스레드를 join한다. 제한 시간은 없다. |

`TaskPriority`는 `spinon-core`에서 정의하며 Rust API에서는 열거형으로 전달한다. 정수 값 변환, 원시 포인터, NUL 종료 버퍼 계약은 `spinon-ffi`만 소유한다.

`MemoryPressureLevel`은 V8의 `MemoryPressureLevel::{kNone, kModerate, kCritical}`에 대응한다. V8 고정 헤더의 동작 설명은 다음과 같다([`v8-isolate.h`](https://github.com/v8/v8/blob/7b50b62cb18f28617959e8452e2cd18195b38bcf/include/v8-isolate.h#L174-L182), [알림 API](https://github.com/v8/v8/blob/7b50b62cb18f28617959e8452e2cd18195b38bcf/include/v8-isolate.h#L865-L870)).

| 단계 | V8에 전달하는 뜻 |
| --- | --- |
| `None` | 압박이 없다는 상태를 알린다. 즉시 회수를 요청하지 않는다. |
| `Moderate` | 점진적 회수를 앞당길 수 있으며 GC pause가 커질 수 있다. |
| `Critical` | 가능한 빨리 메모리를 회수하라는 강한 힌트이며 pause가 클 수 있다. |

통지는 강제 GC가 아니며 수거 시점·수거량을 보장하지 않는다. 고정 V8 헤더는 긴 JavaScript 실행 중에도 다른 스레드에서 호출하도록 허용한다. 플랫폼 어댑터 호출은 동기이므로 UI 응답성과 함께 사용할 때는 플랫폼 control/background queue에서 전달한다.

## 내부 C ABI

세션·실행기 구현은 `crates/spinon-runtime`에 있고, 플랫폼 C ABI 선언과 얇은 어댑터는 `crates/spinon-ffi/include/spinon_ffi.h` 및 `crates/spinon-ffi/src/runtime_session.rs`에 있다. 의존 방향은 `spinon-ffi → spinon-runtime → spinon-core`다.

| 함수 | 결과 | 주요 제약 |
| --- | --- | --- |
| `spinon_runtime_session_new` | 불투명 세션 포인터 또는 `NULL` | 성공 보고에 owner TID와 큐 용량을 기록 |
| `spinon_runtime_session_eval` | 성공 `0`, 인자 `-1`, 출력 부족 `-3`, JS 오류 `-4`, 큐 포화 `-5`, 종료 중 `-6`, 작업자 오류 `-7`, 취소 `-8` | 기본 `user-visible`; NUL 종료 UTF-8 원본, 동기 대기 |
| `spinon_runtime_session_eval_with_priority` | eval과 같은 상태 코드 | 내부 실험용으로 세 등급 중 지정 |
| `spinon_runtime_session_dispatch` | eval과 같은 상태 코드 | 기본 `user-blocking`; 등록 이벤트 핸들러에 노드 ID 전달 |
| `spinon_runtime_session_dispatch_with_priority` | eval과 같은 상태 코드 | 내부 실험용으로 세 등급 중 지정 |
| `spinon_runtime_session_notify_memory_pressure` | 성공 `0`, 인자·알 수 없는 단계 `-1`, 종료 중·종료 세션 `-6` | `SpinonMemoryPressureLevel`을 V8 알림으로 전달한다. 동기 알림이며 GC 완료를 기다리거나 보장하지 않는다. |
| `spinon_runtime_priority_probe` | 성공 `0`, 인자 오류 `-1`, 출력 부족 `-3`, 검증 실패 `-7` | 새 실제 V8 세션에서 여섯 작업 단일 배치를 검사하는 개발용 진단; 제품 API 아님 |
| `spinon_runtime_priority_fairness_probe` | 성공 `0`, 인자 오류 `-1`, 출력 부족 `-3`, 검증 실패 `-7` | Android 앱의 내부 화면에서만 호출하는 실제 V8 유한 유입 진단; 제품 API 아님 |
| `spinon_runtime_shutdown_probe` | 성공 `0`, 인자 오류 `-1`, 출력 부족 `-3`, 검증 실패 `-7` | 실제 V8 세션 종료와 명령 접수·거부 상태를 검사하는 개발용 진단; 제품 API 아님 |
| `spinon_runtime_session_cancel` | 취소 요청 `0`, 실행 중 아님 `1`, 오류 음수 | 별도 제어 스레드에서 호출 가능 |
| `spinon_runtime_session_free` | 반환값 없음 | 다른 세션 호출자와 동시 호출 금지, 취소·join으로 기다릴 수 있음 |

모든 함수는 개발 실험 내부 ABI다. 이 오류 코드나 큐 크기를 앱 작성자에게 약속하지 않는다.

### 호스트 메모리 압박 통지

Android JNI의 `nativeSessionMemoryPressure`와 iOS `SpinonRunner.notifyRuntimeMemoryPressure`는 같은 C ABI를 호출할 수 있는 연결 지점이다. 현재 두 어댑터에는 OS 메모리 콜백, 임계값, 알림 시점 또는 자동 호출을 추가하지 않았다. 앱·플랫폼 정책이 정해지기 전까지 호출자는 단계를 명시적으로 넘겨야 한다. raw 세션 포인터는 기존처럼 `free`와 동시 사용하지 않는다. 내부 런타임은 통지 중 Isolate 해제를 막기 위해 control 잠금을 유지한다.

이 알림은 `TerminateExecution()`이나 JS 이벤트 dispatch를 요청하지 않는다. V8은 전달된 힌트를 회수 휴리스틱에 반영하고, 실행 중이면 안전 지점에서 GC를 수행할 수 있다. 따라서 JS 이벤트 큐에 쌓인 버튼 작업을 처리하는 스케줄러 기능으로 간주하면 안 된다. V8 메모리 회수는 큰 일시 정지를 만들 수 있으며 알림만으로 즉시 해제나 정해진 회수량을 약속하지 않는다.

## Android 개발용 화면

기본 부팅 화면과 R10 화면은 유지한다. 실행 Intent에 `spinon_runtime_threads=true`를 주면 별도 스레드 실험 화면을 연다.

```sh
adb shell am start -n dev.spinon.bootstrap/.MainActivity --ez spinon_runtime_threads true
adb logcat -s SpinonBootstrap:I
```

화면에서 이벤트 전송, 무한 JS 평가, 취소, 0.5초 뒤 네이티브가 JS를 다시 넣는 모의를 실행한다. 이 모의는 비동기 JS API 계약이나 실제 네트워크 응답을 검증하지 않는다. Android 에뮬레이터에서 2026-10-05 재현 시 긴 JS 중 화면 탭 수와 UI 상태는 갱신됐지만, 같은 세션의 JS dispatch는 현재 실행이 취소된 뒤 처리됐다. [실행 로그·화면·버튼 상태](evidence/s03-android-long-js-ui-2026-10-05.md)를 참고한다. 이는 UI 입력 처리가 멈춘 현상이 아니라 단일 Isolate에서 동기 JS 실행이 다음 JS 이벤트보다 앞선 결과다. Android 화면에서는 대기 상태에 긴 JS 시작만 활성화하고, 긴 평가 중에는 취소만 활성화한다. 실행 중 접수된 dispatch가 반환되기 전에는 긴 JS 시작을 다시 활성화하지 않는다. 취소 후 로그에서 같은 `owner_tid`와 `callback_tid`도 비교한다.

회수 검증 버튼은 검증 전용 `SPINON_ENABLE_S03_DOM_GC_FIXTURE=1` 빌드에서만 노출한다. 기본 빌드에 버튼과 강제 GC hook이 없는 것은 의도된 격리다. Android 에뮬레이터에서 fixture-enabled 빌드를 실행해 `dom_gc=PASS`와 버튼 노출을 확인한 기록은 [별도 근거](evidence/s03-android-dom-gc-visible-2026-10-05.md)에 있다.

## iOS 시뮬레이터 개발용 화면

iOS Objective-C++ `SpinonRunner.mm`가 세션 생성·eval·dispatch·cancel·free를 감싼다. Swift 화면은 동시 백그라운드 queue를 사용하되 semaphore로 접수된 eval/dispatch 전체를 최대 64개로 제한한다. 취소는 별도 직렬 제어 queue에서 요청하며, 세션 종료·재생성은 `DispatchGroup`이 이미 접수한 호출의 반환을 확인한 뒤 `free`한다. 대기 제한 시간은 없다.

```sh
xcrun simctl launch booted dev.spinon.bootstrap --spinon-runtime-threads
xcrun simctl launch --terminate-running-process booted dev.spinon.bootstrap --spinon-runtime-threads --spinon-r06-auto
```

첫 실행 인자는 수동 검증 화면을 연다. 두 번째는 긴 JS, UIKit 타깃 액션, 취소, 메인 UI heartbeat와 대기 이벤트 처리를 자동 확인한다. 별도 수동 검증에서 시뮬레이터 터치 입력도 확인했다. 12초 watchdog은 취소를 요청할 뿐 V8 반환 전에 시나리오를 완료 처리하지 않는다. 분리 전 근거는 [런타임 세션 실험 기록](evidence/r06-v8-runtime-thread-2026-09-30.md), 분리 후 최신 로그·캡처와 검증 내용은 [우선순위 큐 재검증 기록](evidence/r06-task-scheduler-2026-09-30.md) 및 [iOS 원본 로그](https://github.com/ohah/spinon/blob/main/spec/internal/evidence/r06-ios-simulator-post-split-2026-09-30.log)에 있다. 이 화면은 제품 API가 아니다.

`--spinon-r06-auto`로 시작하면 자동으로 0.30초 뒤 이벤트를 보내고 0.75초 뒤 취소를 요청한다. 자동 모드의 취소 버튼 활성 구간은 짧다. `finishScenarioIfReady()`는 평가·이벤트 보고·취소 결과가 모두 돌아온 뒤 시작 버튼을 다시 켠다. 따라서 자동 검증 모드에서 이벤트 보고와 함께 시작 버튼이 다시 켜지는 것은 이벤트가 평가를 취소해서가 아니라 자동 취소와 대기 작업 완료가 끝났기 때문이다. 수동 UI 확인은 `--spinon-runtime-threads`만 사용한다.

## 미결정 사항

- 기본 실행 방향은 UI 트리·이벤트 명세에서 백그라운드 기본값으로 정했지만, 앱마다 전용 OS 스레드를 둘지 공용 런타임 스레드 풀을 둘지, 메모리·공정성·다중 앱 종료 격리를 비교하지 않았다.
- iOS 시뮬레이터의 세션 owner thread, 입력·취소·대기 이벤트와 재생성은 확인했다. iOS 플랫폼 대기열 포화, 실기기 JITless 동작은 미검증이다.
- HostDocument 소유자, UI 커밋 경계, revision 충돌과 JS-visible 동기 조회는 연결되지 않았다.
- 분리 전 배치에서는 우선순위 선택기·세션 작업자 Rust 단위 테스트(가짜 V8 혼합 우선순위 실행 순서 포함), Android/iOS Simulator 앱 빌드와 iOS R06 자동 시나리오를 통과했다. 분리 후 저장 공간 확보 뒤 `mise exec -- bun run test`(Bun 1개·Rust 33개), Android ARM64 앱 빌드와 Android 16 에뮬레이터 실행, iOS Simulator 빌드와 자동 수명 시나리오를 통과했다. iOS에서 취소·대기 이벤트·heartbeat·owner thread 일치·세션 종료와 재생성을 확인했다. 후속 실제 V8 단일 배치 우선순위 검증은 Android 에뮬레이터와 iOS 시뮬레이터에서 통과했다. 지속 유입 시 기아·공정성과 실기기 동작은 확인하지 않았다. 제품 task-source 기본 매핑, 이벤트 병합, 프레임 snapshot 병합은 미정이다. 상세 내용은 [R06 검증 기록](evidence/r06-task-scheduler-2026-09-30.md) 및 [실제 V8 우선순위 시뮬레이터 검증](evidence/r06-priority-simulators-2026-09-30.md)을 따른다.
- `free` 대기 시간 제한, 강제 종료 후 Isolate 복구, pending Promise·플랫폼 요청 오류 보존은 미정이다.
- 메모리 할당 실패·Rust panic·C++ 예외의 복구와 진단 보존을 보장하지 않는다.
