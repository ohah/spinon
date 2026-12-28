void CheckTimerLifecycle() {
  auto session = Open();
  auto pause = [&](int value) {
    return spinon_runtime_session_set_timers_paused(session.get(), value);
  };
  Check(spinon_runtime_session_set_timers_paused(nullptr, 1) == -1 &&
            pause(-1) == -1 && pause(2) == -1, "잘못된 보류 요청");
  Check(pause(1) == 0 && pause(1) == 0, "중복 보류");
  Check(Eval(session, R"(
    globalThis.wakes = [];
    queueMicrotask(() => wakes.push('micro'));
    setTimeout(() => wakes.push('once'), 0);
    const cancelled = setTimeout(() => wakes.push('stale'), 0);
    const repeating = setInterval(() => {
      clearInterval(repeating);
      wakes.push('interval');
      queueMicrotask(() => wakes.push('after'));
    }, 2);
  )") == 0, "보류 중 등록");
  std::this_thread::sleep_for(30ms);
  Check(Eval(session, R"(
    if (wakes.join() !== "micro") throw Error(wakes);
    clearInterval(cancelled);
  )") == 0, "만료 뒤 해제");
  Check(pause(0) == 0 && pause(0) == 0, "중복 재개");
  Wait(session, "wakes.length >= 4");
  Check(Eval(session, "if(wakes.join() !== 'micro,once,interval,after') throw Error(wakes)") == 0,
        "재개 순서와 반복 중단");
  Check(pause(1) == 0 && Eval(session, R"(
    const delivered = [];
    onunhandledrejection = e => { delivered.push(e.reason); e.preventDefault(); };
    onrejectionhandled = e => delivered.push('handled');
    const suppressed = Promise.reject('suppressed');
    const remaining = Promise.reject('remaining');
  )") == 0, "거절 보류");
  Check(Eval(session, "suppressed.catch(()=>{}); if(delivered.length) throw Error('early')") == 0,
        "통지 작업 전 처리");
  Check(pause(0) == 0, "거절 통지 재개");
  Wait(session, "delivered.join() === 'remaining'");
  Check(pause(1) == 0 && Eval(session, "remaining.catch(()=>{})") == 0, "후속 알림 보류");
  Check(Eval(session, "if(delivered.length!==1) throw Error('early')") == 0 &&
            pause(0) == 0, "후속 알림 재개");
  Wait(session, "delivered.join() === 'remaining,handled'");
  Check(pause(1) == 0 && Eval(session, R"(
    onunhandledrejection = () => { while(true){} };
    Promise.reject(42);
    setTimeout(()=>{while(true){}},0);
  )") == 0, "재보류 뒤 종료 준비");
  session.reset();
  session = Open();
  Check(Eval(session, "setTimeout(()=>globalThis.ready=true,0)") == 0, "재생성");
  Wait(session, "globalThis.ready === true");
  Check(Eval(session, "if(typeof wakes !== 'undefined') throw Error('stale')") == 0, "재생성 뒤 격리");
  std::puts("rejection_pause=1 suppressed=1 resumed=remaining,handled discarded=1");
  std::puts("timer_pause=1 invalid=3 before=micro after=micro,once,interval,after resumed_new=1");
}
