void CheckAbort(const std::string &source) {
  auto session = Open();
  Check(Eval(session, source) == 0, "취소 신호 입력");
  Wait(session, "typeof abortCheck === 'string'");
  Check(Eval(session, "compareResult()") == 0, "취소와 합성 순서");
  session = Open();
  Check(spinon_runtime_session_set_timers_paused(session.get(), 1) == 0, "취소 시계 보류");
  Check(Eval(session, R"(
    const pending = AbortSignal.timeout(1);
    performance.now = () => { throw Error('public-clock'); };
    globalThis.setTimeout = () => { throw Error('public-timer'); };
    globalThis.wakes = 0;
    pending.onabort = () => ++wakes;
    clearTimeout(1);
    clearInterval(1);
    const nested = AbortSignal.any([AbortSignal.any([pending])]);
    nested.addEventListener('abort', () => {throw Error('listener');});
    nested.onabort = () => ++wakes;
  )") == 0, "취소 예약");
  std::this_thread::sleep_for(25ms);
  Check(Eval(session, "if (wakes || pending.aborted || nested.aborted) throw Error('early')") == 0,
        "보류 중 만료");
  Check(spinon_runtime_session_set_timers_paused(session.get(), 0) == 0, "취소 시계 재개");
  Wait(session, "wakes === 2 && pending.aborted && nested.reason === pending.reason");
  Check(Eval(session, R"(
    if (wakes !== 2 || pending.reason.name !== 'TimeoutError') throw Error(wakes);
    const long = AbortSignal.timeout(2147483648);
    long.onabort = () => ++wakes;
  )") == 0, "실행 중 예외 격리와 장기 예약");
  std::this_thread::sleep_for(10ms);
  Check(Eval(session, "if (long.aborted || wakes !== 2) throw Error('overflow')") == 0,
        "지연값 상한 분할");
  session.reset();
  Check(Eval(Open(), "if (typeof wakes !== 'undefined') throw Error('leak')") == 0,
        "취소 세션 분리");
  std::puts("abort=match held=1 nested=1 protected=1 long=1 isolated=1");
}
