void CheckDiagnostics(const std::string &input) {
  auto session = Open();
  auto expect = [](const std::string &expected) {
    const std::string text(report);
    const auto offset = text.find(" task_console=");
    Check(offset != std::string::npos &&
              text.compare(offset, expected.size(), expected) == 0 &&
              (offset + expected.size() == text.size() || text[offset + expected.size()] == ' '),
          "작업 진단");
    Check(text.find("console-payload") == std::string::npos &&
              text.find("unhandled-") == std::string::npos, "앱 데이터 노출");
    std::puts(text.substr(offset + 1, expected.size() - 1).c_str());
  };
  auto empty = [&]() {
    Check(Eval(session, "1") == 0 && std::string(report).find(" task_console=") == std::string::npos,
          "진단 재전송");
  };
  Check(Eval(session, input) == 0, "콘솔과 거절");
  expect(" task_console=debug:2,log:2,info:2,warn:2,error:2 rejected=2 untracked=0 console_dropped=0");
  Check(Eval(session, "if (diagnostics.converted) throw Error('converted')") == 0 &&
            std::string(report).find(" task_console=") == std::string::npos,
        "인수 변환 또는 중복 전달");
  empty();
  Check(Eval(session, R"(
    globalThis.accesses = 0;
    const opaque = new Proxy({}, {get(){ ++accesses; throw Error('read'); }});
    const log = console.log;
    log(opaque, Symbol(), 1n);
    Promise.reject(opaque);
    if (accesses) throw Error('getter');
  )") == 0, "객체의 getter 실행");
  expect(" task_console=log:3 rejected=1 untracked=0 console_dropped=0");
  Check(Eval(session, "if (accesses) throw Error('inspect')") == 0, "거절 사유 검사");
  Check(Eval(session, "for(let i=0;i<65;++i) Promise.reject(i).catch(()=>{})") == 0,
        "한도 초과 후 처리기");
  expect(" task_console=none rejected=0 untracked=1 console_dropped=0");
  Check(Eval(session, "globalThis.late=Promise.reject(42)") == 0, "처리기 지연");
  expect(" task_console=none rejected=1 untracked=0 console_dropped=0");
  Check(Eval(session, "late.catch(() => {})") == 0 &&
        std::string(report).find(" task_console=") == std::string::npos, "다음 작업의 처리기");
  Check(Eval(session, "console.log('console-payload'); throw Error('original-failure')") == -4 &&
        std::string(report).find("original-failure") != std::string::npos, "예외 보존");
  expect(" task_console=log:1 rejected=0 untracked=0 console_dropped=0");
  Check(Eval(session, "setTimeout(()=>{ console.info(1); Promise.reject(0); },0)") == 0, "타이머");
  Check(Eval(session, "1") == 0, "타이머 다음 명령");
  expect(" task_console=info:1 rejected=1 untracked=0 console_dropped=0");
  empty();
  Check(Eval(session, "spinon.onEvent(()=>{console.warn(1); Promise.reject(0);})") == 0, "이벤트");
  Check(spinon_runtime_session_dispatch(session.get(), 1, report, sizeof(report)) == 0, "전달");
  expect(" task_console=warn:1 rejected=1 untracked=0 console_dropped=0");
  Check(Eval(session, "for(let i=0;i<67;++i) Promise.reject(i);"
                      "for(let i=0;i<18;++i) console.log(1)") == 0, "한도");
  std::string line = " task_console=log:1";
  for (int i = 1; i < 16; ++i) line += ",log:1";
  expect(line + " rejected=64 untracked=3 console_dropped=2");
  empty();
  Check(Eval(session, "setTimeout(()=>console.warn(1),0)") == 0, "세션 종료 직전");
  session.reset();
  session = Open();
  empty();
  Check(Eval(session, R"(
    const waiting = Array.from({length:1024},()=>setTimeout(()=>{},60000));
    let notified = 0, handled = 0;
    onrejectionhandled = () => ++handled;
    onunhandledrejection = e => {
      ++notified;
      e.preventDefault();
      e.promise.catch(()=>{});
    };
    const first = Promise.reject(1);
    Object.setPrototypeOf(first, null);
    Object.defineProperty(first, 'catch', {value: f => Promise.prototype.then.call(first,null,f)});
  )") == 0, "타이머 포화와 거절");
  Wait(session, "notified === 1");
  Check(Eval(session, R"(
    waiting.forEach(clearTimeout);
    if (handled !== 0) throw Error("통지 중 처리");
    function burst() { for (let i=0;i<64;i++) Promise.reject(i); }
    for (let i=0;i<3;i++) setTimeout(burst,0);
  )") == 0, "거절 통지 한도 입력");
  Check(Eval(session, "if(notified!==129 || handled!==0) throw Error(notified)") == 0,
        "거절 통지 한도");
  expect(" task_console=none rejected=192 untracked=0 console_dropped=0 event_dropped=64");
  Check(Eval(session, R"(
    onerror = (text,file,line,column,error) => error === 'handled';
    queueMicrotask(()=>{ throw 'handled'; });
    setTimeout(()=>{ throw 'handled'; },0);
  )") == 0, "취소한 마이크로태스크");
  Wait(session,"true");
  Check(Eval(session, "throw 'handled'") == -4, "동기 평가 오류 보존");
  std::puts("rejection_queue=128 dropped=64 full_timers=1024 canceled=2");
  std::puts("diagnostics=ok");
}
