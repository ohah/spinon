// 프레임과 별도로 일반 명령을 64건 채운다. 차단 중에만 접수·교체·폐기 수를 고정한다.
static int frame_pressure(SpinonRuntimeSession *session, const char *policy) {
  auto eval = [session](Result &result, const char *js) {
    result.status = spinon_runtime_session_eval_with_priority(
        session, js, SPINON_TASK_PRIORITY_USER_VISIBLE, result.report, sizeof(result.report));
  };
  auto epoch = [session](uint64_t value) {
    return spinon_runtime_session_set_frame_epoch(session, value) == 0;
  };
  auto pulse = [session](uint64_t generation, uint64_t id, int expected, uint64_t age = 0) {
    const auto until = Clock::now() + 1s;
    for (;;) {
      int status = spinon_runtime_session_try_submit_frame(session, generation, id, age);
      if (status != -5 || Clock::now() >= until) return status == expected;
      std::this_thread::yield();
    }
  };
  if (!epoch(1)) return 8;
  Result setup, blocker, check;
  eval(setup, R"(
    globalThis.executed = 0;
    globalThis.frames = [];
    requestAnimationFrame(t => frames.push([executed, t]));
  )");
  if (setup.status != 0) return 9;
  std::thread worker([&] {
    eval(blocker, "for (let until = performance.now() + 10000; performance.now() < until;) {}");
  });
  bool ok = wait_for(session, R"("removed":2)");
  std::array<Result, 65> requests{};
  std::vector<std::thread> callers;
  std::atomic<int> returned = 0;
  for (auto &result : requests) {
    callers.emplace_back([&eval, &result, &returned] {
      eval(result, "executed++");
      ++returned;
    });
  }
  const auto until = Clock::now() + 3s;
  while (!returned && Clock::now() < until) std::this_thread::sleep_for(1ms);
  ok = ok && returned == 1 && wait_for(session, R"("depth":[0,64,0])") &&
       pulse(1, 1, 0) && pulse(1, 2, 0) && pulse(1, 2, -1) && pulse(2, 3, -1) &&
       sample(session, "full", true) && epoch(0) && pulse(1, 3, -1) &&
       sample(session, "paused") && epoch(2);
  for (uint64_t i = 1; ok && i <= 256; ++i)
    ok = pulse(2, i, 0, i == 256 ? 0 : UINT64_MAX);
  ok = ok && sample(session, "resumed") && returned == 1;
  const int cancel = spinon_runtime_session_cancel(session);
  worker.join();
  for (auto &caller : callers) caller.join();
  int full = 0, complete = 0;
  for (const auto &r : requests) {
    full += r.status == -5;
    complete += r.status == 0;
  }
  // 마지막 신호는 모든 명령 뒤에 접수했다. 이전 신호의 시각은 0으로 잘린다.
  eval(check, R"(
    if (executed !== 64 || frames.length !== 1 || frames[0][0] !== 64 ||
        !(frames[0][1] > 0 && frames[0][1] <= performance.now()))
      throw Error(JSON.stringify({executed, frames}));
  )");
  if (!ok || cancel != 0 || blocker.status != -8 || full != 1 || complete != 64 ||
      check.status != 0 || !sample(session, "after", true)) {
    std::fprintf(stderr, "policy=%s queued=%d cancel=%d blocker=%d full=%d complete=%d check=%d %s\n",
                 policy, int(ok), cancel, blocker.status, full, complete, check.status, check.report);
    return 10;
  }
  std::printf("policy=%s js=64,frame sample=positive full=%d cancel=%d blocker=%d\n",
              policy, full, cancel, blocker.status);
  return 0;
}
