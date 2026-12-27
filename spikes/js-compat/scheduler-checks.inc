void CheckScheduler(const std::string &input) {
  auto session = Open();
  Check(spinon_runtime_session_set_timers_paused(session.get(), 1) == 0, "시계 비교 준비");
  Check(Eval(session, input) == 0, "스케줄러 로드");
  Check(Eval(session, "if (liveScheduler.movedBack) throw Error('scheduler-clock-regressed')") == 0,
        "벽시계 후퇴");
  Check(Eval(session, R"(
    if (typeof MessageChannel !== 'undefined' || typeof setImmediate !== 'undefined')
      throw Error('host-queue');
    let last = 0;
    for (let i=0; i<10000; ++i) {
      const current = performance.now();
      if (!Number.isFinite(current) || current < last || !Number.isInteger(current * 10))
        throw Error('clock');
      last = current;
    }
    try { performance.now.call({}); throw Error('receiver'); }
    catch (e) { if (!(e instanceof TypeError)) throw e; }
    globalThis.startTime = performance.now();
    liveScheduler.start();
  )") == 0, "세션 시계");
  std::this_thread::sleep_for(15ms);
  Check(Eval(session, R"(
    if (liveScheduler.trace.length || performance.now() <= startTime) throw Error('held');
  )") == 0, "보류 중 시계");
  Check(spinon_runtime_session_set_timers_paused(session.get(), 0) == 0, "스케줄러 재개");
  Wait(session, "liveScheduler.trace.includes('delayed')");
  Check(Eval(session, R"(
    if (liveScheduler.trace.join() !== 'input,normal,yield,micro,continued,delayed')
      throw Error(liveScheduler.trace);
  )") == 0, "스케줄러 작업 순서");
  std::puts("clock_samples=10000 moved_back=0 held=1 input,normal,yield,micro,continued,delayed");
}
