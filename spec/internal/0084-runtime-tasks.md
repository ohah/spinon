# 내부 인터페이스 0084 · 런타임 세션의 예약 작업

**0.1.0-draft** · J02, J03, S03 실험 · [비교 계획](../../plan/j02-runtime-timers.md) · [실행 원본](evidence/j02-runtime-timers-2026-12-27/README.md)

[RuntimeSession](0005-v8-runtime-session.md)이 관리하는 장기 실행 Context에 적용한다. 단발 부팅, 직접 생성한 V8 Context와 앱 공개 API는 범위에서 제외한다. 웹에서는 브라우저가 제공한다. [HTML 표준](https://html.spec.whatwg.org/multipage/timers-and-user-prompts.html#timers)의 함수 경로를 비교 대상으로 삼았다.

## 입력과 수명

```js
const id = setInterval(() => {
  clearTimeout(id);
  queueMicrotask(() => spinon.setText("한 번 실행"));
}, 20);
const cancelled = setTimeout(value => spinon.setText(value), 5, "취소됨");
clearInterval(cancelled);
```

- `setTimeout(fn, delay, ...args)`와 `setInterval(fn, delay, ...args)`는 같은 세션에서 재사용하지 않는 양의 32비트 정수 ID를 반환한다. 함수 이외의 첫 인수는 TypeError다. 문자열 코드를 컴파일하지 않는다. delay는 V8의 Int32 변환을 거치며 생략하면 0이다. 일회성은 최소 0ms, 반복은 최소 1ms다. 변환 예외는 호출자에게 전달한다. 대기 1,024개 또는 세션 ID 소진 시 RangeError다.
- `clearTimeout(id)`, `clearInterval(id)`는 같은 저장소를 지운다. 이미 취소한 ID는 무시한다. 해제와 `queueMicrotask`의 반환값은 undefined다. 콜백에는 등록한 추가 인수와 전역 수신 객체를 전달한다. 예약 중인 콜백과 인수의 V8 핸들은 Isolate 소유자가 보유하고, 해제·종료 시 폐기한다.
- 단발은 호출 직전에 대기 목록을 비운다. 반복은 자기 자신을 해제할 수 있다. 종료 요청에 의한 강제 중단은 해당 반복을 제거한다. 일반 JS 오류 뒤에는 반복을 유지한다. 반복의 다음 기한은 직전 호출과 마이크로태스크 처리 후부터 다시 계산한다. 밀린 횟수를 한꺼번에 재생하지 않는다.
- `queueMicrotask(fn)`은 함수를 V8의 마이크로태스크 큐에 넣는다. 호출 불가 값은 TypeError다. Promise 반응과 등록 순서를 공유한다. 콜백에는 인수를 넘기지 않는다. 예외는 해당 작업의 첫 마이크로태스크 오류로 기록하고 뒤의 마이크로태스크 처리를 계속한다. Promise 거절 처리와 별개다.

## 호스트 경계

[선언](../../native/v8/include/spinon_v8.h) · [V8 구현](../../native/v8/src/spinon_tasks.inc) · [Rust 실행기](../../crates/spinon-runtime/src/session/actor.rs) · [대기열](../../crates/spinon-runtime/src/session/scheduler.rs)

1. 소유 스레드에서 세션 생성 직후 첫 평가 전에 `spinon_v8_runtime_enable_tasks`를 한 번 호출한다. 성공은 0이다. 실패 또는 이중 설치는 -1이며 초기화에 실패하면 세션을 폐기한다.
2. `spinon_v8_runtime_timer_delay_us`는 가장 빠른 기한까지 남은 단조 시각 차이를 마이크로초로 올림해 반환한다. 만료 뒤에는 0 이하다. 예약 없음·무효·회수 경계 손상은 INT64_MAX다. V8과 Rust의 시계 원점은 공유하지 않는다.
3. Rust가 조건 변수에서 입력·종료 신호 또는 기한을 기다린다. [우선순위 규칙](0006-js-task-scheduler.md)에 따라 만료 작업은 일반 등급이다. [가중 순환](0006-js-task-scheduler.md#가중-순환-세션)에서는 일반 등급의 차례에 기한을 비교한다. 기존 세션은 입력 우선, 이미 대기한 일반 작업 우선, 그 뒤 만료 작업, 뒤늦은 일반 작업, 배경 작업 순이다. 대기 중인 타이머는 외부 명령 64개 한도와 별도다. 같은 기한의 타이머는 ID 순이다. 양쪽 시계 사이의 호출 비용과 반올림만큼 시간 비교 오차가 있다.
4. `spinon_v8_runtime_run_timer`는 기한을 재검사하고 한 건만 호출한다. 성공은 0, 만료된 작업 없음은 1, JS 오류·무효·경계 손상은 -1이다. 입력과 같은 실행 취소 규칙을 적용한다. 실행이 끝나면 문서의 변경 여부를 검사하고 변경된 스냅샷을 CSS 실행기에 전달한다. 활성 작업은 선점하지 않는다.
5. eval·dispatch 중 마이크로태스크 오류는 해당 호출에 JS 오류 -4로 전달한다. 타이머는 이미 등록 호출이 끝났으므로 다음에 실제 실행한 eval·dispatch 보고서에 실패 횟수 `timer_failures`, 마지막 상태 `timer_status`(-4 또는 취소 -8), 마지막 메시지 앞 256자 `timer_error`를 한 번 덧붙인다. 다음 명령의 반환 상태는 독립적이다. 후속 호출 없이 종료하면 미전달 진단은 폐기한다.

시뮬레이터 두 대상의 동작을 확인했다. 앱 비활성 전환, 실기기 절전, 브라우저의 중첩 횟수별 최소 지연, 유휴 기한, console 연결, 미처리 거절, 모듈 비동기 결과, 렌더링 프레임 자동 요청은 여기서 정하지 않는다.
