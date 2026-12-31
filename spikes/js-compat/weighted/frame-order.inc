// JS 호출을 더하지 않고 차단 명령의 선택과 앞뒤 명령의 접수를 확인한다.
// 이 세션에는 스크립트 이외의 명령이 없으며 보고서는 공백 없는 JSON이다.
static bool wait_for(SpinonRuntimeSession *session, const char *field) {
  const auto end = Clock::now() + 2s;
  do {
    char buffer[4096] = {};
    if (inspect(session, buffer, sizeof(buffer)) != 0) return false;
    if (std::strstr(buffer, field)) return true;
    std::this_thread::yield();
  } while (Clock::now() < end);
  std::fprintf(stderr, "대기 조건 누락 %s\n", field);
  return false;
}

static int frame_order(SpinonRuntimeSession *session, const char *policy) {
  auto eval = [session](Result &result, const char *js) {
    result.status = spinon_runtime_session_eval_with_priority(
        session, js, SPINON_TASK_PRIORITY_USER_VISIBLE, result.report, sizeof(result.report));
  };
  Result setup, blocker, before, after, check;
  if (spinon_runtime_session_set_frame_epoch(session, 1) != 0) return 5;
  eval(setup, R"(
    globalThis.order = [];
    globalThis.sample = -1;
    requestAnimationFrame(t => { order.push("frame"); sample = t });
  )");
  if (setup.status != 0) return 6;
  // 0.1ms 단위인 시계에서 새 신호와 0을 구분할 수 있게 한다.
  std::this_thread::sleep_for(1ms);
  std::thread worker([&] {
    eval(blocker, "for (let until = performance.now() + 10000; performance.now() < until;) {}");
  });
  // JS가 스스로 반환한 실행은 유효한 비교에 넣지 않는다.
  bool ok = wait_for(session, R"("removed":2)");
  std::thread first([&] { eval(before, "order.push('before')"); });
  ok = ok && wait_for(session, R"("depth":[0,1,0])") &&
       spinon_runtime_session_try_submit_frame(session, 1, 1, UINT64_MAX) == 0;
  std::thread second([&] { eval(after, "order.push('after')"); });
  ok = ok && wait_for(session, R"("depth":[0,2,0])") &&
       spinon_runtime_session_try_submit_frame(session, 1, 2, 0) == 0;
  int cancel = spinon_runtime_session_cancel(session);
  worker.join();
  first.join();
  second.join();
  // 첫 신호의 경과 시간을 사용하면 콜백 시각은 0으로 잘린다.
  eval(check, R"(
    if (order.join() !== "before,frame,after" || !(sample > 0 && sample <= performance.now()))
      throw Error(JSON.stringify({order, sample}));
  )");
  char stats[4096] = {};
  if (!ok || cancel != 0 || blocker.status != -8 || before.status != 0 || after.status != 0 ||
      check.status != 0 || inspect(session, stats, sizeof(stats)) != 0 ||
      !std::strstr(stats, R"("frame":1)") || !std::strstr(stats, R"("depth":[0,0,0])")) {
    std::fprintf(stderr, "policy=%s queued=%d cancel=%d blocker=%d before=%d after=%d check=%d %s %s\n",
                 policy, int(ok), cancel, blocker.status, before.status, after.status, check.status,
                 check.report, stats);
    return 7;
  }
  std::printf("policy=%s order=before,frame,after sample=positive cancel=%d blocker=%d %s\n",
              policy, cancel, blocker.status, stats);
  return 0;
}
