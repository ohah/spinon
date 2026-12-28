int CheckUserTiming(const std::string &source) {
  auto session = Open();
  Check(Eval(session, source) == 0, "사용자 구간의 브라우저 대조");
  Check(Eval(session, R"(
    const p = performance;
    const expect = (name, callback) => {
      try { callback(); } catch (error) { if (error.name === name) return; throw error; }
      throw Error(name);
    };
    expect('DataCloneError',()=>p.mark('unsupported',{detail:new Map()}));
    expect('QuotaExceededError',()=>p.mark('long',{detail:['x'.repeat(4096)]}));
    expect('QuotaExceededError',()=>p.mark('large',{detail:Array(129)}));
    expect('QuotaExceededError',()=>p.mark('fields',{detail:{x:Array(128).fill(1)}}));
    expect('QuotaExceededError',()=>p.mark('deep',{detail:Array(33).fill(0).reduce(o=>({o}),{})}));
    const escaped = p.mark('keys',{detail:JSON.parse('{"__proto__":{"k":42}}')}).detail;
    if (escaped.k !== undefined || escaped.__proto__.k !== 42) throw Error('keys');
    p.clearMarks();
    if (p.getEntries().length) throw Error('partial');
    expect('QuotaExceededError',()=>p.mark('x'.repeat(1025)));
    for (let i=0;i<512;i++) {
      p.mark('a',{startTime:5});
      p.measure('b',{start:2,end:4});
    }
    expect('QuotaExceededError',()=>p.mark('full'));
    expect('QuotaExceededError',()=>p.measure('full'));
    if (p.getEntries().length!==1024) throw Error('size');
    p.clearMarks('a');
    p.mark('released');
    if (p.getEntries().length!==513) throw Error('reuse');
    p.clearMarks();
    p.clearMeasures();
    p.now = () => { throw Error('public'); };
    p.mark('start');
  )") == 0, "구간 용량 경계와 시계 격리");
  Check(spinon_runtime_session_set_timers_paused(session.get(), 1) == 0, "타이머 보류");
  std::this_thread::sleep_for(30ms);
  Check(spinon_runtime_session_set_timers_paused(session.get(), 0) == 0, "타이머 재개");
  Check(Eval(session, "if (p.measure('paused','start').duration < 20) throw Error('clock')") == 0,
        "보류 중 경과 시간");
  session.reset();
  session = Open();
  Check(Eval(session, "if (performance.getEntries().length) throw Error('stale')") == 0,
        "새 세션 기록 격리");
  std::puts("user_timing=pass capacity=1024 reuse=1 paused_clock=1 new_session=1");
  return 0;
}
