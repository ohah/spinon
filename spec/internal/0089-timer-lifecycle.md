# 내부 인터페이스 0089 · 호스트의 타이머 보류와 재개

**0.1.0-draft** · J02 · [판정 기준](../../plan/j02-timer-lifecycle.md) · [실행 근거](evidence/j02-timer-lifecycle-2026-12-27/README.md) · [작업 순서](0084-runtime-tasks.md)

```c
int32_t status = spinon_runtime_session_set_timers_paused(session, 1);
/* 호스트가 복귀를 받으면 같은 세션에서 호출한다. */
if (status == 0) status = spinon_runtime_session_set_timers_paused(session, 0);
```

- [Rust](../../crates/spinon-runtime/src/session.rs)의 RuntimeSession::set_timers_paused는 bool을, [C 경계](../../crates/spinon-ffi/src/runtime_session.rs)는 1 또는 0을 받는다. 성공은 0이다. C의 NULL 포인터나 다른 정수는 -1, 종료 중이거나 작업자가 정지한 세션은 -6이다. 이미 해제한 주소를 쓰거나 같은 포인터의 free와 겹치면 안 된다.
- 초기값은 타이머 실행 허용이다. 중복 호출은 성공한다. [작업 선택](../../crates/spinon-runtime/src/session/scheduler.rs)과 같은 잠금으로 변경하며 이미 선택한 작업이나 그 안의 마이크로태스크는 취소하지 않는다. JS 완료나 큐 공간을 기다리지 않는다. 호스트는 세션별 직렬 경로에서 순서대로 호출한다.
- 보류 중에는 타이머를 대기 기한과 작업 선택에서 제외한다. 일반 명령, 타이머 등록·해제와 종료는 계속 처리한다. 기한을 다시 쓰지 않는다. 재개 시 소유 스레드를 깨운다. 만료된 단발은 기존 우선순위로 한 번 처리하고 반복은 호출이 끝난 뒤부터 다음 기한을 정한다. 중단 시간에 비례한 반복 작업을 만들지 않는다.
- Android 시험 앱은 Activity.onPause와 onResume을 쓴다. iOS 시험 앱은 UIApplicationDelegate의 백그라운드 진입과 포그라운드 전환을 쓴다. 두 알림의 시점은 다르다. 전환과 직렬 작업자의 적용 사이에 이미 선택된 작업이 있을 수 있다. 웹은 브라우저가 자체 정책을 적용한다.

이 경계는 타이머만 제어한다. GPU 표시, Promise 전체의 일시정지, 앱의 모든 세션에 대한 정책과 공개 오류 이벤트는 별도로 결정한다.
