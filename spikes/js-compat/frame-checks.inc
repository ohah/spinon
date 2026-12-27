void CheckFrames(const std::string &source) {
  {
    auto plain = Open();
    Check(Eval(plain, "if(typeof requestAnimationFrame!=='undefined'||"
                      "typeof cancelAnimationFrame!=='undefined') throw Error('leak')") == 0 &&
              spinon_runtime_session_set_frame_epoch(plain.get(), 1) == -1, "일반 세션");
  }
  auto open = []() {
    Session session(spinon_runtime_session_new_with_animation_frames(report, sizeof(report)),
                    spinon_runtime_session_free);
    Check(session != nullptr, "프레임 세션");
    return session;
  };
  {
    auto replay = open();
    constexpr uint64_t id = 2524032215610ULL;
    auto submit = [&](uint64_t epoch, uint64_t time, uint64_t age) {
      return spinon_runtime_session_try_submit_frame(replay.get(), epoch, time, age);
    };
    Check(spinon_runtime_session_set_frame_epoch(replay.get(),4) == 0 &&
          Eval(replay, "globalThis.seen=0;requestAnimationFrame(()=>{++seen;"
                       "requestAnimationFrame(()=>++seen)})") == 0, "시각 재현 시작");
    DisplayFrameSource host;
    Check(host.Submit(4,id,1918,submit) == 0 && Eval(replay, "if(seen!==1)throw Error(seen)") == 0 &&
          submit(4,id,10102) == -1 && Eval(replay, "if(seen!==1)throw Error(seen)") == 0,
          "같은 시각의 세션 거부");
    std::puts("raw_repeat=accepted,refused callbacks=1");
    Check(host.Submit(4,id,10102,submit) == 1 && host.Submit(4,id-1,0,submit) == 1 &&
          host.Submit(4,0,0,submit) == -1 && host.Submit(3,id,0,submit) == -1 &&
          Eval(replay, "if(seen!==1)throw Error(seen)") == 0, "호스트 중복과 역순");
    constexpr uint64_t next = id + 16666666;
    Check(host.Submit(4,next,0,[](uint64_t,uint64_t,uint64_t){return -5;}) == -5 &&
          host.Submit(4,next,0,submit) == 0 &&
          Eval(replay, "if(seen!==2)throw Error(seen)") == 0 &&
          spinon_runtime_session_set_frame_epoch(replay.get(),5) == 0 &&
          host.Submit(5,id,0,submit) == 0, "경합 뒤 같은 시각 재시도와 새 세대");
    std::puts("host_repeat=defer reverse=defer invalid=refused busy=retry callbacks=2 reset=accepted");
  }
  auto session = open();
  auto epoch = [&](uint64_t n) { return spinon_runtime_session_set_frame_epoch(session.get(), n); };
  auto tick = [&](uint64_t generation, uint64_t id, uint64_t age = 0) {
    return spinon_runtime_session_try_submit_frame(session.get(), generation, id, age);
  };
  Check(spinon_runtime_session_try_submit_frame(nullptr, 1, 1, 0) == -1 &&
            spinon_runtime_session_set_frame_epoch(nullptr, 1) == -1, "빈 세션");
  Check(Eval(session, source) == 0 && tick(1, 1) == -1, "보류 중 등록");
  Check(Eval(session, "setTimeout(()=>globalThis.turn=true,0)") == 0, "타이머 등록");
  Wait(session, "globalThis.turn");
  Check(Eval(session, "if(frameCheck.events.join()!=='invalid,sync') throw Error('early')") == 0,
        "프레임 신호 없음");
  Check(epoch(1) == 0 && tick(1, 1) == 0, "첫 신호");
  Check(Eval(session, R"(
    if (frameCheck.events.join() !== 'invalid,sync,first,micro,last' ||
        frameCheck.times[0] !== frameCheck.times[1] ||
        !(0 <= frameCheck.times[0] && frameCheck.times[0] <= performance.now()))
      throw Error(JSON.stringify(frameCheck));
  )") == 0 && std::strstr(report, "frame_failures=1 frame_status=-4") &&
       std::strstr(report, "frame-example"), "예외와 후속 콜백");
  Check(tick(1, 1) == -1 && epoch(0) == 0 && tick(1, 2) == -1 && epoch(1) == -1 &&
            epoch(2) == 0 && tick(1, 3) == -1, "오래된 신호");
  std::this_thread::sleep_for(5ms);
  Check(tick(2, 1) == 0, "새 세대의 첫 신호");
  Check(Eval(session, R"(
    if (!frameCheck.done || frameCheck.events.join() !== 'invalid,sync,first,micro,last,next' ||
        !(frameCheck.times[2] > frameCheck.times[1])) throw Error(JSON.stringify(frameCheck));
    for(const invalid of [() => cancelAnimationFrame(), () => cancelAnimationFrame(Symbol())]) {
      try { invalid(); throw Error('accepted'); }
      catch(e) { if(!(e instanceof TypeError)) throw e; }
    }
    const ids = Array.from({length:1024},()=>requestAnimationFrame(()=>{}));
    try { requestAnimationFrame(()=>{}); throw Error('limit'); }
    catch (e) { if(!(e instanceof RangeError)) throw e; }
    if(new Set(ids).size!==1024) throw Error('dup');
    ids.forEach(cancelAnimationFrame);
    requestAnimationFrame(t => { if(t !== frameCheck.times[2]) throw Error('regression'); });
  )") == 0 && !std::strstr(report, "frame_failures="), "중첩 요청과 한도");
  Check(tick(2, 2, UINT64_MAX) == 0 && Eval(session, "1") == 0 &&
        !std::strstr(report, "frame_failures="), "경과 시간 상한");
  Check(Eval(session, "requestAnimationFrame(()=>{throw Error('disposed')})") == 0, "종료");
  session.reset();
  session = open();
  Check(epoch(1) == 0 && tick(1, 1) == 0 &&
        Eval(session, "if(typeof frameCheck!=='undefined') throw Error('stale')") == 0 &&
        !std::strstr(report, "frame_failures="), "재생성 격리");
  std::puts("frames=invalid,sync,first,micro,last,next fault=1 quota=1024 stale=refused isolated=1");
}
