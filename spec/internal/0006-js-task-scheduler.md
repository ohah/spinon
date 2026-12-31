# 내부 설계 0006 · JavaScript 작업 스케줄러

**상태:** Chromium식 우선순위 선택 기준을 R06 실험 런타임에 반영 · **분리 후 테스트:** 저장 공간 확보 뒤 Bun 1개·Rust 33개 통과 · **플랫폼 빌드:** Android ARM64와 iOS Simulator 성공 · **시뮬레이터 실행:** Android 16 에뮬레이터와 iPhone 17 Pro / iOS 26.2 시뮬레이터에서 실제 V8 혼합 우선순위 단일 배치 및 등급별 FIFO, 취소·대기 이벤트·owner thread를 확인. iOS heartbeat·세션 재생성 확인 · **Android 실기기:** Android 16/API 36 ARM64 한 기기에서 실제 V8 우선순위 3회, 긴 JS 대기·취소 5회, `simpleperf --trace-offcpu` 5회 확인 · **대기열 유지 유입:** 실제 V8에서 각 시뮬레이터마다 1,087개 user-blocking 작업이 먼저 실행되는 유한 입력을 5회 확인. 결정론적 정책 모델은 strict priority에서 4,096회 안에 background 0회, aging 17번째, 8:4:1 순환 13번째 background 선택을 확인. [정책 비교와 교차 플랫폼 근거](evidence/r06-priority-policy-comparison-2026-10-08.md) · **미검증:** 무한 유입 공정성 보장·제품 정책 선택, iOS 실기기, release 성능 · **공개 API:** 아님 · **제품 지원:** 아님

이 문서는 앱 JavaScript 작업의 우선순위를 설계하기 위한 내부 기준이다. 웹의 작업 스케줄러 우선순위 이름과 Chromium의 기본 큐 선택 규칙을 참고한다. Blink의 내부 큐 구성이나 시점별 정책을 복제한다고 약속하지 않는다. 제품 API와 구현 상태의 원본은 각각 `spec/` 문서와 [상태 대장](../STATUS.md)이다.

## 가중 순환 세션

2026-12-29 · `0.1.0-draft` · [비교 모델](../../plan/e05-weighted-session.md) · [선택기](../../crates/spinon-runtime/src/session/scheduler/select.rs) · [실행 기록](evidence/e05-weighted-2026-12-29/README.md)

- 기본 세션과 기존 프레임 세션은 엄격한 순서를 유지한다. C의 `spinon_runtime_session_new_with_weighted_animation_frames(report, sizeof(report))`와 Rust의 `RuntimeSession::new_with_weighted_animation_frames()`는 가중 순환으로 시작한다. 프레임 세대는 처음에 보류다. [버퍼와 소유권](0005-v8-runtime-session.md), [세대와 프레임 신호](0091-frame-requests.md)는 기존 생성 함수와 같다. 시작 보고의 queue_policy는 각각 strict-priority-fifo와 weighted-8-4-1-fifo다. C에서 버퍼가 없거나 작으면 null이다.
- 내부 문서 앱은 spinon-ffi의 `weighted-app-scheduler` 기능으로 선택한다. 일반·네트워크·설정 문서 앱에서 같은 선택기를 쓴다. 예를 들어 `SPINON_CLI_WEIGHTED_TASKS=1 spinon dev --platform android`로 순환 방식을 시험한다. CLI의 이 환경 변수는 iOS와 Android 문서 앱 개발 빌드에서만 읽는다. 웹, 일반 세션, 앱 배포 기본값과 공개 JS API는 변경하지 않는다.
- 시작 위치부터 매번 입력 8자리, 일반 4자리, 배경 1자리를 순회한다. 비어 있는 등급을 건너뛰고 실제 선택한 자리 다음으로 진행한다. 모든 등급이 빈 경우 대기하며 위치를 유지한다. 같은 등급의 명령은 접수 순이다. 일반 등급에서 설정 응답, 전송 응답, 일반 명령, 만료 타이머, 최신 프레임을 준비 시각이 빠른 순으로 처리한다. 같은 시각이면 이 나열 순서다. 보류 중인 타이머와 응답은 선택하지 않는다.
- 선택이 계속되는 동안 대기 중인 등급의 다음 기회는 입력 6회, 일반 10회, 배경 13회 이내다. 이 수는 현재 등급을 뽑는 회차까지 포함한다. 같은 등급에 앞선 작업이 있거나 긴 JS가 실행 중이면 개별 작업 대기는 더 길 수 있다. 명령 대기 64개를 공유하며 초과 호출은 -5로 거절한다. 거절된 작업에는 순번 보장이 없다. 종료 시에는 새 작업을 받지 않고 기존 종료 경로가 남은 명령을 처리한다.

두 정책 모두 일반 등급에서 [프레임의 첫 신호가 대기하기 시작한 시각](evidence/e05-frame-coalescing-2026-12-31/README.md)으로 차례를 정한다. 선택 전에 같은 세대의 더 최신 신호가 도착하면 콜백에 쓸 시각만 바꾼다. 선택 횟수는 한 번이다. 선택, 일시 정지 또는 세대 변경으로 대기가 끝나면 다음 신호는 새로 줄을 선다. 이 규칙은 같은 등급 안에서의 순서만 정한다. 엄격한 우선순위에서 입력이 계속되는 동안 일반 등급의 실행 기회는 보장하지 않는다.

Android의 한 칸짜리 보류 경로에서 발생한 누락은 [연속 입력 변경 뒤](evidence/e07-android-burst-2026-12-29/README.md) 두 정책으로 다시 검사했다. 아래 R06 관찰은 엄격한 순서의 기준 세션에 해당한다. 기본 정책 채택, 화면 응답 성능과 실행기 구조는 별도 판정한다.

## 두 Isolate의 실행 스레드

2026-12-29 · `0.1.0-draft` · [실험 결과](evidence/e05-isolates-2026-12-29/README.md) · [소유 스레드의 생성과 처리](../../crates/spinon-runtime/src/session/actor.rs)

세션마다 전용 스레드를 사용하는 구현을 유지한다. 한 스레드에서 두 큐를 번갈아 처리하는 [비교 프로그램](../../spikes/js-compat/isolates/main.cc)은 한쪽의 긴 동기 JS가 끝나거나 취소될 때까지 다른 쪽의 실행도 지연시켰다. 같은 스레드에 배치된 두 Isolate의 대기열을 공정하게 선택해도 실행 중인 호출을 선점할 수 없다. 전용 스레드의 관찰 결과는 다른 작업이 항상 일정 시간 안에 실행된다는 보장이 아니다.

각 Isolate를 만든 스레드가 평가·콜백·취소 상태 복원·해제를 담당한다. 외부 제어 스레드는 살아 있는 Isolate에 종료 요청만 보낸다. 실험에서 A를 취소해도 B의 값과 실행이 보존됐다. 이 근거는 두 가상 기기의 V8 브리지 범위다. 공유 풀을 제품의 실행 경로로 제공하지 않는다.

## 정한 방향

- 앱 작업을 브라우저의 `user-blocking`, `user-visible`, `background` 세 우선순위 개념에 맞춰 분류한다. 일반 작업의 기본값은 `user-visible`을 우선 후보로 둔다. 이는 OS thread QoS나 하드 실시간 마감 보장을 뜻하지 않는다.
- 우선순위는 실행 대기 중인 앱 작업 가운데 다음 작업을 고르는 기준이다. 실행 중인 JavaScript는 다른 작업이 제출되어도 선점되지 않는다. 긴 작업이 입력 응답을 막지 않게 하려면 작업을 나눠 양보하는 API·프레임워크 협력이 별도로 필요하다.
- 일반 앱 JavaScript와 입력 핸들러는 UI 메인 스레드 밖의 JS 실행 경로에서 실행한다. GPU 프레임·표시 작업은 GPU 소유 경로에서 별도로 처리하고 앱 JS 완료를 동기 대기하지 않는다.
- 각 V8 Isolate는 한 번에 한 OS 소유 스레드에서만 V8 API를 사용한다. 실행기 풀을 채택해도 같은 Isolate를 서로 다른 OS 스레드로 옮겨 실행하지 않는다.
- 취소·종료 제어는 UI 메인 스레드에서 실행하지 않는다. 별도 플랫폼 제어 실행기가 취소 요청을 전달할 수 있지만, 소유자 밖에서는 고정 V8 헤더가 허용한 `TerminateExecution()`만 호출한다. 일반 V8 객체 접근·취소 상태 복구·Isolate 해제는 소유 스레드가 맡는다.

## Chromium에서 가져온 기본 큐 규칙

R06 런타임 세션은 한 Isolate의 명령을 세 개의 FIFO에 넣는다. 작업 경계마다 가장 높은 등급 중 대기 작업 하나를 꺼내며, 같은 등급에서는 먼저 접수한 작업을 먼저 실행한다. 실행을 시작한 JavaScript는 선점하지 않는다. 상위 우선순위가 계속 들어오면 하위 우선순위가 굶을 수 있으며 일반적인 aging이나 기아 방지 정책은 두지 않는다. 이 규칙은 Chromium `TaskQueueSelector`의 현재 우선순위 선택과 같은 우선순위의 enqueue 순서 유지에서 가져왔다. 별도의 후보 비교는 [R06 공정성 정책 비교 모델](evidence/r06-priority-policy-comparison-2026-10-08.md)에 두며 제품 큐 정책은 바꾸지 않는다.

현재 기본 매핑은 실험용 `spinon-ffi` ABI가 적용하고, 작업 큐와 세션 실행은 `spinon-runtime`이 소유한다. 기존 `dispatch`는 사용자 입력 핸들러로 간주해 `user-blocking`, 기존 `eval`은 일반 앱 작업으로 간주해 `user-visible`에 넣는다. 내부 호출자는 실험용 `*_with_priority` C ABI에서 세 등급 중 하나를 직접 고를 수 있다. [0084의 타이머](0084-runtime-tasks.md)는 기한에 도달하면 일반 등급으로 처리한다. 네트워크·프레임워크 작업 출처의 매핑과 앱 공개 스케줄러 API는 미정이다.

Chromium selector에 있는 지연 작업 대 즉시 작업의 제한된 starvation 보정은 복제하지 않는다. 세션 소유자가 가장 이른 타이머의 만료 시점과 일반 작업의 도착 시점을 비교하고 한 건씩 처리한다. 이는 전체 Chromium/Blink 스케줄러를 복제한다는 뜻이 아니다.

## 기준 어휘와 경계

웹 Prioritized Task Scheduling 명세는 `user-blocking`·`user-visible`·`background`와 `scheduler.postTask()`·`scheduler.yield()`·취소/우선순위 신호 모델을 제안한다. 확인일 기준 WICG Community Group 초안이며 W3C 표준 트랙 문서는 아니다. 이 어휘는 Spinon의 설계 기준일 뿐, Spinon이 해당 API를 지원한다는 선언은 아니다.

Chromium의 현행 `TaskQueue` 문서는 우선순위가 낮은 큐에 일반적인 기아 방지가 없으며, 높은 등급의 지속적인 작업이 낮은 등급을 막을 수 있다고 명시한다. 현재 `TaskQueueSelector`는 활성 등급 중 가장 높은 등급을 고르고, 같은 등급에서는 가장 오래된 작업을 고른다. selector의 starvation 카운터는 같은 등급의 지연 작업이 즉시 작업을 계속 밀어내는 경우를 제한하며 우선순위 등급 사이의 aging은 아니다. [과거 selector revision](https://chromium.googlesource.com/chromium/src/+/aa595e0ebb8c5ecd64e1598bf1359f0cf076b818/base/task/sequence_manager/task_queue_selector.h)에는 우선순위 starvation score가 있었으므로 현행 동작과 구분한다. Blink는 입력·컴포지터 상황에 맞춘 정책을 위에 추가한다. 이번 R06 기본 구현은 일반 우선순위 선택만 가져오며 Blink 동적 정책은 가져오지 않는다.

따라서 아래를 분리한다.

- **작업 우선순위:** 다음 JS 작업을 고르는 논리적 분류.
- **실행기 배치:** 작업이 도는 JS 소유 OS 스레드. 우선순위가 스레드를 만들거나 Isolate 이동을 허용하지 않는다.
- **백그라운드 실행 경로:** UI 메인 스레드와 분리된 JS 실행기라는 뜻이다. 우선순위 값 `background`나 앱이 OS 백그라운드 상태라는 뜻은 아니다.
- **GPU 프레임:** JS 작업 큐와 별도의 렌더링·표시 경로. JS가 트리를 갱신하면 revision이 붙은 데이터가 렌더링 단계로 전달된다.
- **제어 경로:** 취소와 종료를 진행시키는 경로. UI 메인 스레드와 JS 일반 작업 큐에 막히지 않아야 하지만 허용된 V8 호출은 제한한다.
- **마이크로태스크:** Promise reaction과 `queueMicrotask`를 포함하는 실행 순서. 우선순위별 일반 작업 큐와 섞는 시점은 별도 이벤트 루프 계약으로 정한다.

## 명령 출처와 포화 조회

2026-12-29 · 0.1.0-draft · [계획](../../plan/e05-task-sources.md) · [작업 출처](../../crates/spinon-runtime/src/session/scheduler/sources.rs) · [호출자와 실행 순서 대조](evidence/e05-sources-2026-12-29/README.md)

모바일 문서의 JS 작업자에서 세 등급을 선택하는 내부 계약이다. 화면에서 승인된 버튼(button)과 장면의 활성화(presented), 텍스트 입력(text), 현재 구간 변경(viewport)은 입력 등급이다. 개발 스타일 교체(style)와 내부 문서 확인(snapshot)은 일반 등급이다. 스크립트(script)·모듈(modules)·외부 이벤트(external)는 지정한 등급을 따른다. 외부 숫자 이벤트와 화면의 확인된 대상은 별개다. 화면 읽기와 프레임 그리기는 각자의 실행 경로를 유지한다. 한 작업 도중 실행한 마이크로태스크는 따로 세지 않는다.

```c
char report[4096];
int32_t result = spinon_runtime_session_try_scheduler_report(session, report, sizeof(report));
if (result == 0) puts(report);
```

Rust의 RuntimeSession::try_scheduler_report()와 [내부 C 함수](../../crates/spinon-ffi/src/runtime_session/scheduler.rs)는 JS를 부르지 않고 큐 잠금을 한 번 시도한다. 잠금이 없으면 고정 크기 계수를 복사한 뒤 잠금을 풀고 UTF-8 JSON을 만든다. 잠금 경합은 None 또는 -5다. C에서 널 세션·널 버퍼·길이 0은 -1, 끝 NUL을 포함한 용량 부족은 -3이다. 쓰기 가능한 버퍼가 있으면 실패 시 첫 바이트는 0이다. 세션 해제와 겹치지 않는다. 웹은 브라우저의 실행 경로를 사용한다.

- version은 0.1.0-draft, capacity는 64, peak는 최대 명령 대기 수, depth는 입력·일반·배경 순서의 현재 명령 대기 수, stopped는 정지 여부다. 실행을 시작한 명령은 대기 수에 없다.
- commands의 각 출처에 수락 accepted, 용량 초과 full, 선택기로 꺼낸 removed, 작업자 실패 때 대기열에서 회수한 failed가 있다. removed에는 취소되거나 JS 오류가 난 작업, 종료 중 꺼내어 거부하는 작업도 포함된다. full에는 큐 잠금을 얻기 전에 거부한 요청과 잘못된 인수, 정지 후 제출은 포함하지 않는다. 누적 계수는 u64 최댓값에서 멈춘다.
- selected의 timer, frame, settings, network는 일반 등급에서 실제 선택한 횟수다. 병합된 이전 프레임과 대기 중에 취소한 응답은 세지 않는다. 이 네 종류는 명령 용량과 독립적이다. 이 보고에는 요청 본문·주소·식별자가 없다. UI와 모듈의 별도 대기열은 합산하지 않는다.

### 프레임 신호의 교체와 폐기

2026-12-31 · 0.1.0-draft · [비교 기준](../../plan/e05-frame-pressure.md) · [두 가상 기기의 V8 포화 실험](evidence/e05-frame-pressure-2026-12-31/README.md) · [개발 CLI의 수신](0113-document-inspect.md#모바일-js-대기열)

[접수기](../../crates/spinon-runtime/src/session/frames.rs)가 프레임 신호의 세대와 번호를 한 번이라도 검사하면 [같은 통계](../../crates/spinon-runtime/src/session/scheduler/sources.rs)에 frameSignals를 포함한다. 일반 명령 대기열이 가득 차도 신호는 별도의 한 칸을 사용한다. 제출 때와 마찬가지로 일시정지와 종료 때도 스케줄러 잠금 아래에서 갱신한다. 조회는 같은 시점의 계수를 복사하고 잠금을 놓은 뒤 직렬화한다.

| 필드 | 세는 시점 |
| --- | --- |
| accepted | 활성 세대에서 직전보다 큰 번호를 받았다. 교체한 신호도 포함한다. |
| replaced | 대기 중이던 한 건을 새 신호로 바꿨다. 먼저 대기한 시각은 유지한다. |
| discarded | 세대 변경, 일시정지나 종료로 대기 한 건을 버렸다. 이미 빈 경우 추가하지 않는다. |
| rejected | 비활성, 세대 불일치나 증가하지 않은 번호로 거절했다. 잠금 경합, 정지, 프레임이 없는 세션의 거절과 세대 설정 오류는 포함하지 않는다. |
| pending | 아직 선택되지 않은 신호 수로 0 또는 1이다. |

계수는 세대를 넘어서 세션 동안 유지되며 u64 최댓값에서 멈춘다. 포화 전에는 `accepted = selected.frame + replaced + discarded + pending`이 성립한다. 선택은 작업자가 대기열에서 꺼냈다는 뜻이다. 실제 JS 콜백 실행 여부나 화면 제출은 별도 기록에서 확인한다.

## 버튼 대기열에서 유효 기간이 지난 입력

2026-12-29 · 0.1.0-draft · [계획](../../plan/e05-android-tap-expiry.md) · [AVD 기록](evidence/e05-android-expiry-2026-12-29/README.md)

JS 명령과 별도로 [Android UI 스레드](../../packages/cli/native/SpinonPendingTaps.java)에서 완료한 단일 접촉을 세 건까지 보류한다. 예를 들어 첫 탭의 작업자가 800ms 동안 실행하며 0~40ms에 다음 세 입력이 끝나고 600ms에 마지막 입력이 끝나면, 마지막 도착 시점에 앞의 세 건은 기한을 넘었다. 이들을 제거하고 마지막 입력을 저장한다. 시계는 SystemClock.uptimeMillis이고 500ms를 초과해야 만료된다. 보류 시점과 꺼내는 시점의 시각을 각각 사용한다. 같은 화면이나 과거 화면으로 재전달하지 않는다. 종료·취소·드래그·표면 변화와 [동일한 버튼의 판정](0144-button-click.md#연속-입력)을 함께 적용한다. 이미 부작용이 발생한 작업을 되풀이하지 않는다.

세 건이 모두 유효하면 새 탭을 거절한다. 이 거절은 JS 큐에 들어가기 전이라 commands의 full에 더하지 않는다. iOS는 자체 단조 시계와 별도 대기열을 유지한다. 이 제한은 JS 우선순위 정책이나 포화 시점의 앱 API를 바꾸지 않는다.

[두 번들러와 두 정책의 비교](evidence/e05-android-inputs-2026-12-29/README.md)에서는 AVD에 보낸 입력 명령 12건에 대해 앱의 클릭 결과가 일곱 글자가 됐다. 같은 화면까지의 presented 접수와 회수는 각각 일곱 건이고 JS 큐의 최고 깊이는 1이었다. 명령 수와 앱 결과의 차이 다섯 건을 JS 포화 횟수로 세면 잘못된 진단이 된다. 각 입력이 UI 어느 단계에서 걸러졌는지와 실제 대기 시간은 이 표본으로 알 수 없다.

## 작업 출처 매핑 후보

아래 표는 FFI 어댑터가 런타임에 전달하는 현재 실험 매핑과 미정인 제품 매핑을 구분한다. 공개 동작 약속은 아니다.

| 작업 출처 | 현재 R06 실험 매핑 | 남은 제품 결정 |
| --- | --- | --- |
| 기존 실험 `dispatch` | `user-blocking` | 제품에서 직접 사용자 입력에 한정할지 |
| 기존 실험 `eval` | `user-visible` | 제품 기본 호출·프레임워크 렌더에 적용할지 |
| 내부 실험 `*_with_priority` | 호출자가 세 등급 중 선택 | 제품 코드의 task source별 기본 매핑 |
| 로깅·정리·비긴급 사전 계산 | 현재 제출 경로 없음; 향후 `background` 후보 | 앱이 백그라운드일 때 계속 실행할 수 있는지 |
| 포인터 이동·스크롤 진행 중 반복 이벤트 | 현재 제출 경로 없음 | 이벤트 병합 기준, 눌림·해제 보존, 취소·접근성 의미 |
| 레이아웃·렌더 snapshot 및 GPU 제출 | JS 우선순위에 직접 합치지 않는 별도 프레임 경로 | 프레임 마감, snapshot 병합, stale revision 폐기 |
| 취소·종료 | JS 작업 우선순위 큐 밖의 제어 경로 | 종료 순서·join 제한·pending 요청 결과 |

입력 이벤트를 높은 우선순위로 제출해도 이미 실행 중인 JS를 중단할 수 없다. 비동기 JS 핸들러는 웹의 `preventDefault()` 같은 동기 기본 동작 취소를 자동으로 제공하지 않는다. 두 의미는 [UI 트리·이벤트 명세](../0002-ui-tree-events.md)의 적합성 범위에서 따로 결정한다.

## 미결정 설계 목록

1. **공개 JS API와 프레임워크 연결:** `scheduler.postTask()`·`scheduler.yield()`·`TaskController`/`TaskSignal`을 제공할지, 기존 `MessageChannel`·타이머 기반 연결만 둘지, 앱 내부 모듈 API로 한정할지. [R12에서 조사한 버전](evidence/r12-js-compat-2026-12-27/README.md)의 버튼은 [실제 타이머로 실행](evidence/j02-runtime-timers-2026-12-27/README.md)했다. 지원 버전과 공개 API는 미정이다.
2. **제품 기본값과 우선순위 변경:** R06 FFI 어댑터의 기본값은 `dispatch=user-blocking`, `eval=user-visible`이다. 제품의 기본값, 동적 priority 변경, 일반 기아 방지 도입 여부는 미정이다. 실제 유한 유입과 분석 모델은 현재 strict-priority의 기아 가능성을 보여 주지만 허용 대기시간이나 공정성 보장 기준을 결정하지 않는다.
3. **작업 출처 매핑:** [내부 명령 출처](#명령-출처와-포화-조회) 밖의 포인터 이동·키와 접근성 입력 세분화, 프레임워크 렌더와 네이티브 모듈 응답의 공개 기본 등급은 미정이다.
4. **실행기 구조:** Isolate마다 전용 OS 스레드를 둘지, 여러 Isolate를 고정된 worker 스레드에 배치할지. 풀을 쓰면 Isolate를 한 worker에 고정해도 되는지, head-of-line blocking·공정성·메모리·종료 격리를 어떻게 측정할지.
5. **큐와 역압력:** 현재 R06 내부 구현은 세 우선순위가 공유하는 대기 용량 64개를 사용한다. 실제 V8 probe에서 65번째 제출은 blocker 실행 중 `-5`로 반환되고, 64개 수락 작업은 취소 후 모두 완료되며 drain 뒤 새 eval을 받는 것을 확인했다. 이는 현행 내부 경계의 관찰값이다. 등급별 예약 슬롯, 플랫폼 adapter와의 단일 접수 경계, 공개 포화 오류와 거부·병합·폐기 정책은 미정이며 여러 단계 큐의 총량도 미측정이다.
6. **입력 이벤트 병합:** `pointermove`·스크롤을 어느 프레임까지 합칠지, 최신 좌표·timestamp를 어떻게 보존할지, `down`·`up`·`cancel`·키보드·접근성 이벤트의 순서와 누락 금지 조건.
7. **프레임/문서 경계:** HostDocument 소유자, 변경 commit 및 `DocumentRevision` 충돌 복구, 레이아웃 snapshot 병합, 렌더러의 stale revision 폐기와 프레임 마감.
8. **이벤트 루프 순서:** JS task 종료 뒤 microtask checkpoint, 타이머·Promise·host callback 순서, `scheduler.yield()` 양보 후 continuation 우선순위, 작업 중 예외 전달.
9. **취소·종료와 앱 수명:** 대기 작업 취소, 실행 중 JS 종료 요청 시점, 종료 제한 시간, 강제 종료 뒤 Isolate 재사용 가능성, 앱 pause/background/foreground에서 task를 보류·제한·폐기하는 기준.
10. **오류와 자원 고갈:** 큐 포화·메모리 할당 실패·Rust panic·C++ 예외의 복구 단위, 비동기 오류의 JS 전달과 진단 보존 기간.

## 현재 검증과 남은 검증 관문

### Android 실기기 wake 원인 확인

2026-10-08 Android 16/API 36 실기기에서 Perfetto `linux.ftrace` 없이 `atrace sched` 이벤트를 직접 기록했다. 독립 캡처 5개 모두에서 JS owner 대상 `spinon-platform-call` wake 요청이 관측됐고, 앱 표식 캡처는 scheduler enqueue와 요청 순서를 연결했다. 이는 Rust 큐 삽입 뒤 `Condvar::notify_one()` 및 owner의 빈 큐 `Condvar::wait()`와 일치한다. 두 trace에서는 V8 DefaultWorker의 추가 wake도 관측됐지만 내부 callsite는 미확정이다. owner wake 후 첫 CPU 실행은 관측별 15–691µs였으며 ATrace를 켠 소표본이므로 성능 기준으로 쓰지 않는다. 취소 trace에서는 실행 중인 owner가 V8 종료 요청 뒤 `status=-8`로 반환해 큐 대기로 복귀했고, 해당 취소 호출 뒤 owner 대상 scheduler wake는 없었다. 세부 이벤트와 한계는 [Android 실기기 wake 원인 근거](evidence/r06-android-physical-scheduler-2026-10-08.md#android-atrace-직접-wake-원인)에 둔다.

분리 전에는 가짜 V8 혼합 우선순위 테스트에서 실행 순서를 확인했다. 분리 후에는 `mise exec -- bun run test`(Bun 1개·Rust 33개), Android ARM64 debug APK 빌드와 Android 16 에뮬레이터 취소·대기 이벤트 실행, iOS Simulator 빌드와 iPhone 17 Pro 자동 시나리오를 통과했다. 후속 실제 V8 단일 배치 검증에서 두 시뮬레이터 모두 `user-blocking` → `user-visible` → `background` 순서와 각 등급 FIFO를 통과했다. iOS에서 취소·대기 이벤트, heartbeat, owner thread 일치와 세션 재생성도 확인했다. Android 16/API 36 ARM64 실기기에서는 실제 V8 우선순위 probe를 3회 통과했고, 긴 동기 JavaScript 평가 중 입력·취소와 dispatch 대기를 5회 기록했다. 추가 `simpleperf --trace-offcpu` 5회에서 owner thread의 101개 schedule-out→schedule-in 구간은 p50 15.117µs, p95 69.102µs, 최대 730.976µs였다. 별도 한 번은 `/proc/<pid>/task/<tid>/schedstat`을 읽어 8.8초 동안 CPU 시간 8.711520849초, runqueue 대기 0.228829ms 증가를 교차 확인했다. 이 누적 카운터는 개별 스케줄 원인을 나타내지 않으며 off-CPU 구간 표본과 합치지 않았다. 같은 긴 JS 조건의 dispatch queue residence p50 1,100,059µs보다 OS off-CPU 구간이 짧아 이 실험에서 OS 재스케줄 대기는 긴 JS 이벤트 대기의 주원인이 아니었다. 이전 Android·iOS Simulator 유한 유입에서는 159개 높은 등급 작업을 확인했다. 이번 후속 실험은 높은 등급 producer가 큐를 보충하는 중 실제 V8에서 1,087개가 연속 실행되고 background가 1,088번째에 실행되는 유한 사례를 각 Simulator에서 5회 재현했다. 큐 residence는 Android 3,454,452–3,605,723µs, iOS 3,260,388–3,263,081µs였다. 별도 동일 입력 모델은 strict-priority·aging·가중 순환의 서비스 횟수를 비교했다. 이 값들은 성능 비교값이 아니며 무한 유입 공정성이나 제품 정책 선택을 확정하지 않는다. 상세 결과는 [R06 검증 기록](evidence/r06-task-scheduler-2026-09-30.md), [실제 V8 우선순위 시뮬레이터 검증](evidence/r06-priority-simulators-2026-09-30.md), [Android 실기기 스케줄링 계측](evidence/r06-android-physical-scheduler-2026-10-08.md), [이전 Android 우선순위 유입 검증](evidence/r06-priority-fairness-android-2026-10-08.md), [이전 교차 플랫폼 유한 유입](evidence/r06-priority-fairness-simulators-2026-10-08.md), [공정성 정책 비교와 후속 교차 플랫폼 V8 검증](evidence/r06-priority-policy-comparison-2026-10-08.md)에 둔다.

### Android·iOS 시뮬레이터의 유한한 높은 등급 유입

Android 16/API 36 ARM64 에뮬레이터와 iPhone 17 Pro / iOS 26.2 시뮬레이터에서 실제 V8 세션의 64개 대기 슬롯을 채운 뒤 높은 등급 작업 96개를 추가 접수하는 이전 진단을 각 5회 실행했다. 열 번 모두 먼저 접수한 `background`보다 높은 등급 작업 159개가 먼저 dequeue됐고, background는 실행 순서 160번이었다. 높은 등급 FIFO와 V8 owner/callback thread 일치도 통과했다. queue residence는 Android 501,074–584,811µs, iOS 476,795–477,286µs였다. 이는 두 Simulator의 유한한 진단 입력 관찰값으로 성능 비교값이나 사용자 표시 지연이 아니다. 무한 유입 공정성 보장, iOS 실기기와 release 빌드는 미검증이다. [이전 실행 방법·로그·화면·한계](evidence/r06-priority-fairness-simulators-2026-10-08.md).

### 대기열 유지 유입과 공정성 후보 비교

실제 V8 producer가 높은 등급 task를 계속 추가하는 중 낮은 등급 작업이 선택되는지 확인하기 위해 초기 63개와 후속 1,024개 `user-blocking` 작업을 한 `background` 작업과 함께 실행했다. Android와 iOS Simulator에서 각각 5회, 총 10회 모두 높은 등급 1,087개 뒤 background가 선택됐다. 결정론적 모델에서 동일한 세 등급 지속 입력을 4,096회 처리한 결과 strict-priority는 background를 선택하지 않았고, 비교용 aging은 17번째, 8:4:1 가중 순환은 13번째 선택에 background를 처리했다. 후보값은 제품 큐나 공개 계약에 반영하지 않았다. [입력·모델·원본 로그·캡처·한계](evidence/r06-priority-policy-comparison-2026-10-08.md).

### 큐 포화·거부·복구

Android 16/API 36 ARM64 에뮬레이터와 iPhone 17 Pro / iOS 26.2 Simulator에서 고정된 실제 V8 입력을 각각 5회 실행했다. 열 번 모두 동기 blocker가 실행되는 동안 대기 queue를 64개로 채웠고, 별도 제출 thread의 65번째 요청이 취소 전에 `-5`로 반환됐다. 거부 후 queue는 64개를 유지했고, blocker는 `-8`로 취소됐다. 수락된 64개는 같은 priority FIFO로 모두 완료되고 거부 side effect는 나타나지 않았다. queue drain 뒤의 새 eval도 성공했다. 실행 환경, 로그, 대표 화면과 checksum은 [R06 큐 포화·복구 실행 근거](evidence/r06-queue-saturation-2026-10-08.md)에 보존한다. 이는 한 에뮬레이터와 한 시뮬레이터의 내부 admission 진단이며 성능 결과·제품 오류 정책·adapter 역압력 보장은 아니다.

명령별 결과와 테스트 범위: [R06 Chromium 참고 우선순위 큐 구현 확인](evidence/r06-task-scheduler-2026-09-30.md).

- 장시간 JS 실행 중 입력을 넣어 UI 입력·GPU frame 제출이 JS 반환을 기다리지 않는지 확인한다. 높은 우선순위 JS callback도 현재 JS 작업 종료 전에는 실행되지 않는 사실을 별도 기록한다.
- 각 우선순위 대기 작업을 동시에 넣어 선택 순서, 같은 등급 안의 순서, 반복 입력 아래 `background`의 기아 여부를 확인한다. 결과는 미리 정한 공정성 계약에 대조한다.
- 큐 포화에서 각 접수 경계의 거부·병합·완료 수가 보존되는지 재현하고 UI 메인 스레드에 blocking wait가 없는지 확인한다.
- Isolate owner thread와 cancellation control thread를 따로 기록한다. `TerminateExecution()` 이외 V8 핸들·Context 접근 및 Isolate 해제가 소유 스레드에 남는지 확인한다.
- JS 작업·문서 commit·snapshot·GPU frame의 revision을 함께 기록해 지연 계산과 입력이 오래된 화면에 잘못 적용되지 않는지 확인한다.
- 에뮬레이터·시뮬레이터 확인과 실기기 성능·메모리 결과를 분리한다. UI 응답 확인만으로 성능 우위를 주장하지 않는다.

## 참고 기준

- [WICG Prioritized Task Scheduling 초안](https://wicg.github.io/scheduling-apis/) — 우선순위 이름, `postTask()`·`yield()` 및 제어 신호 제안. 2026-09-30 확인.
- [Chromium `TaskQueue`](https://chromium.googlesource.com/chromium/src/+/refs/heads/main/base/task/sequence_manager/task_queue.h) — 현행 우선순위 큐에서 일반 기아 방지를 보장하지 않는다는 설명. 2026-10-08 확인.
- [Chromium `TaskQueueSelector`](https://chromium.googlesource.com/chromium/src/+/refs/heads/main/base/task/sequence_manager/task_queue_selector.h) — 현행 selector의 최고 활성 등급 선택 및 제한된 지연/즉시 작업 starvation 보정. 2026-10-08 확인.
- [Blink 메인 스레드 스케줄러](https://chromium.googlesource.com/chromium/src/+/f10bbdb7693a6ab4f54dd4a73cf68e3c218507a2/third_party/blink/renderer/platform/scheduler/main_thread/main_thread_scheduler_impl.cc) — 입력·컴포지터 중심의 별도 동적 정책. 2026-09-30 확인.
- [Chromium Blink의 작업 스케줄링 지침](https://chromium.googlesource.com/chromium/src/+/master/third_party/blink/renderer/platform/scheduler/TaskSchedulingInBlink.md) — task source 분류, 입력 우선순위, 비선점 작업, starvation·백그라운드 정책에 관한 내부 문서. 2026-09-30 확인.
- [WHATWG HTML 이벤트 루프](https://html.spec.whatwg.org/multipage/webappapis.html) — task와 microtask의 별도 실행 모델 참고. 이 문서로 Spinon 이벤트 루프 적합성을 주장하지 않는다.

## Android의 단일 탭 통계

개발 앱에서 대상 Activity에 spinon-taps 인수를 하나만 지정해 dump를 요청하면 메인 스레드에서 PID와 현재 계수를 읽는다. 좌표, 시간, 기기 식별자와 텍스트는 포함하지 않는다. 통계는 Activity 생성 때 0부터 시작한다. 조회는 만료나 꺼냄을 실행하지 않는다.

- attempts는 단일 탭으로 분류해 press에 보낸 터치 수다. 접근성 동작, 드래그와 취소된 접촉은 포함하지 않는다. direct는 바로 전달, queued는 보류, full은 용량 초과, unavailable은 비활성·표시 순번 없음·대기 불가를 센다. 네 수의 합은 attempts와 같다.
- queued는 taken(꺼냄), expired(500ms 초과), stale(대기한 순번이 현재 순번보다 앞서지 않음), cleared(취소·비활성 등으로 제거), depth(잔여)의 합이다. peak는 보류 깊이의 최댓값이다. 기한은 보류하거나 꺼내는 시점에 검사한다.
- direct와 taken은 렌더 단계로 넘기는 수다. 이후 대상이 바뀌거나 렌더 단계에서 거부할 수 있다. [같은 버튼을 유지하는 통제 실험](evidence/e05-android-tap-counters-2026-12-29/README.md)에서 안정된 단계마다 이 합, 클릭 결과와 JS의 presented 접수 수를 별도로 대조한다. 두 대기열의 계수는 같은 시점에 읽은 값이 아니다.

## iOS 시뮬레이터의 단일 탭 통계

[네 개발 앱](evidence/e05-ios-tap-counters-2026-12-29/README.md)에서 UIKit의 탭 인식기가 콜백을 보낸 뒤의 요청을 센다. 인식 전 취소된 접촉이나 접근성 동작은 제외한다. unavailable에는 접촉 시작 순번 불일치와 앱 비활성 등으로 받아들이지 않은 요청이 들어간다. 보류한 탭이 표시 순번 조건을 만족하지 못해 빠지면 stale로 센다. 두 단계의 수를 섞지 않는다. 보류한 탭의 만료와 꺼냄은 [Android에서 쓰는 집계 방식](#android의-단일-탭-통계)을 따른다.

개발 시뮬레이터에서 SPINON_CLI_TAP_PROBE를 1로 지정한 경우에만 수집한다. 기존 개발용 타이머가 화면이 활성화된 동안 UI 스레드에서 수치를 복사하면 렌더 큐가 앱의 임시 디렉터리에 최신 표본을 교체해 쓴다. PID와 누적 수치만 남긴다. 렌더 큐가 멈춘 동안은 이전 값이 남을 수 있다. 이 경로는 개발 검사에만 쓰며 개별 입력의 지연이나 화면에 표시된 시각의 근거로 삼지 않는다.

## 렌더 큐에서 거절한 단일 탭

2026-12-30 · `0.1.0-draft` · [장면 보관과 좌표의 경계](evidence/e05-tap-window-2026-12-30/README.md)

[제출 장면](0113-document-inspect.md#제출-장면의-크기)의 기록 한도는 문서 전체 256노드, 렌더 상자 256개, 이미지 0개다. 초과한 장면은 기존 기록도 비운다. 일반 버튼을 누르던 중에 바깥 문구만 바뀐 경우 상자 6개·이미지 0개에서 256노드는 한 번 전달됐다. 257노드에서는 `[3,2,3,-3]`, 14노드에서 버튼이 원래 위치를 벗어나면 `[3,2,3,-6]`을 기록했다. 둘 다 UI가 직접 받은 입력 중 하나가 JS 명령에 들어가지 않았다.

2026-12-29 · `0.1.0-draft` · [판정 기준](../../plan/e05-tap-reasons.md) · [모바일 관찰과 재생](evidence/e05-tap-reasons-2026-12-29/README.md)

개발용 문서 검사에서 `spinon_runtime_gpu_host_check_button(host, from, to, x, y)`는 터치를 시작할 때 읽은 제어 순번과 현재 제어 순번 사이에서 같은 일반 버튼을 유지했는지 판정한다. 호스트의 렌더 큐에서만 호출한다. 호스트를 해제하거나 다른 스레드에서 동시에 사용하지 않는다. 좌표는 화면상의 물리 픽셀이다. 반환값 1은 허용이다. 거절 시 최초로 실패한 항목의 음수를 반환한다. 제품에서 쓰는 `spinon_runtime_gpu_host_same_button`은 같은 판정으로 허용 1, 거절 0을 반환한다.

| 코드 | 의미 |
| --- | --- |
| -1 | null 호스트, 0 또는 역순 제어 순번, 음수 또는 유한하지 않은 좌표 |
| -2 | 현재 순번에 해당하는 제출 장면이 없음 |
| -3 | 보관한 연속 구간이 없거나 시작 순번에 닿지 못함 |
| -4 | 최신 제어 순번 불일치, 장면 순번 역행, 새 제출 없이 같은 제어 순번 재검사 |
| -5 | 세대, 스크롤 상태, 페이지 배율 또는 뷰포트 변경 |
| -6 | 해당 좌표에 비교 가능한 일반 버튼이 없음. 비활성 버튼과 플랫폼 동작 버튼 포함 |
| -7 | 다른 버튼 노드 |
| -8 | 같은 버튼의 렌더 상자 변경 |
| -9 | 같은 버튼의 노드 내용 또는 텍스트 변경 |
| -10 | 새로 제출한 장면에 대응하는 문서를 가져오지 못함 |
| -11 | 비교가 끝나기 전 현재 장면 순번이 바뀜 |

보관한 장면보다 새 장면이 있으면 문서를 조회하고 마지막 보관 장면까지 포함해 다시 비교한다. 최신 장면에서 과거로 거슬러 올라가며 중간에만 달라졌어도 거절한다. 상자와 내용이 함께 달라지면 상자부터 비교한다. JS가 핸들러 실행 전에 대상 변경을 알린 뒤 다시 그린 경우에도 같은 검사를 거친다. 거절한 재검사를 JS 접수나 큐 포화 횟수에 더하지 않는다.

두 플랫폼의 개발 앱에서 `SPINON_CLI_FRAME_PROBE`를 켜면 프레임 기록의 네 번째 배열에 거절한 재검사만 최대 여덟 행 보관한다. 예를 들어 `[3,2,3,-7]`은 세 번째 제출까지 진행된 상태에서 제어 순번 2와 3의 버튼 노드가 달랐다는 뜻이다. 제출 16건이나 거절 8건을 초과하면 기록을 닫고 초과 표시를 남긴다. 기록을 쓸 수 없을 때는 이전 파일을 지운다. 세 칸을 쓰던 과거 자료는 지정한 경로와 원래 소스 지문으로만 대조하며 이유 코드를 소급 부여하지 않는다. UI 취소, 재검사까지 도달하지 않은 입력, 전체 명령의 동시 포화와 OS 표시 지연은 이 코드로 구분할 수 없다.
