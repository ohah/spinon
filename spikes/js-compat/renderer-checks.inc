// 표면 입력 연결 전, 세션의 노드 dispatch부터 실제 V8·Rust 경계를 검사한다.
void CheckRenderer(const std::string &code) {
  auto session = Open();
  Check(Eval(session, code) == 0, "렌더러 초기화");
  auto run = [&](const std::string &source) {
    Check(Eval(session, source) == 0 &&
          std::string(report).find("timer_failures=") == std::string::npos, source.c_str());
  };
  auto dispatch = [&](int id, int status = 0) {
    Check(spinon_runtime_session_dispatch(session.get(), id, report, sizeof(report)) == status,
          "노드 입력 결과");
  };
  run(R"(
    const state = () => example.inspect();
    const check = (value, hint) => { if (!value) throw Error(hint); };
    const rejected = fn => {
      try { fn(); } catch { return; }
      throw Error("unexpected success");
    };
    const revision = value => {
      const result = spinon.__internal.commitDocumentBatch([]);
      check(result.documentRevision === BigInt(value), "document revision");
      check(result.renderTreeRevision === BigInt(value), "render revision");
      check(state().revision.join() === [value, value].join(), "receipt");
    };
    rejected(() => spinon.__internal.claimRenderer());
    example.counter();
  )");
  Wait(session, "state().target === 1");
  run(R"(
    const original = document.documentElement;
    const text = original.firstChild;
    check(original.localName === 'button' && original.textContent === '0', 'button 0');
    revision(1);
    rejected(() => original.setAttribute('id', 'other'));
    rejected(() => { text.nodeValue = 'other'; });
    rejected(() => document.removeChild(original));
    rejected(() => spinon.__internal.commitDocumentBatch.call(null,
      [{type:'setText', node:2, data:'other'}]));
    check(original.textContent === '0' && original.parentNode === document, 'protected');
    revision(1);
  )");
  dispatch(1);
  Wait(session, "original.textContent === '1'");
  run(R"(
    check(document.documentElement === original && original.firstChild === text, 'identity');
    check(state().lastDelivery === 'called', 'dispatch');
    revision(2);
    example.show('old');
  )");
  Wait(session, "state().target === 3");
  run("revision(3); check(original.parentNode === null, 'detached')");
  dispatch(1);
  run("check(state().lastDelivery === 'target_detached', 'stale'); example.show('current')");
  Wait(session, "state().commits === 4");
  dispatch(3);
  run("check(example.callbacks.join() === 'current', 'replace'); revision(3); example.show(null)");
  Wait(session, "state().commits === 5");
  dispatch(3);
  run(R"(
    check(state().lastDelivery === 'handler_missing' && example.callbacks.length === 1, 'removed');
    revision(3);
    example.show('throw');
  )");
  Wait(session, "state().commits === 6");
  dispatch(3, -4);
  Check(std::string(report).find("example-callback") != std::string::npos, "예외 전달");
  run("check(state().lastDelivery === 'callback_exception', 'throw'); example.show('again')");
  Wait(session, "state().commits === 7");
  dispatch(3);
  dispatch(3);
  run(R"(
    check(example.callbacks.join() === 'current,throw,again,again', 'order');
    revision(3);
    example.unmount();
  )");
  Wait(session, "document.documentElement === null");
  Wait(session, "state().commits === 8");
  dispatch(3);
  run(R"(
    check(state().lastDelivery === 'target_detached' && example.callbacks.length === 4, 'removed');
    revision(4);
    check(state().commits === 8, "commits");
  )");
  std::puts("renderer=button.0,button.1,same,null revisions=1,2,3,4 stable_wrappers=2 commits=8");
  std::puts("writer_rejections=4 duplicate_claim=rejected stale=2 missing=1");
  std::puts("callbacks=current,throw,again,again callback_exception=-4 recovered=1");
  session = Open();
  run(code);
  run("example.show('before', 'stable')");
  Wait(session, "example.inspect().target === 1");
  run("example.show('after', 'x'.repeat(1048577))");
  Check(Eval(session, "if (!example.inspect().failed) throw Error('not closed')") == 0 &&
        std::string(report).find("timer_status=-4") != std::string::npos, "커밋 실패 보고");
  dispatch(1);
  run(R"(
    if (example.callbacks.length || document.documentElement.textContent !== 'stable' ||
        example.inspect().lastDelivery !== 'commit_failed') throw Error('partial commit');
  )");
  std::puts("commit_failure=-4 previous_text=stable callbacks_after_failure=0");
}
