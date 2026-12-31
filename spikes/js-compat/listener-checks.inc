// 각 평가 구간을 끝내고 V8 핸들과 WeakRef의 작업 중 보관을 풀어 준 다음 압력을 전달한다.
int CheckListeners() {
  auto session = Open();
  auto run = [&](const char *code) {
    Check(Eval(session, code) == 0, "리스너 참조 검사");
  };
  // 압력 신호만으로는 GC 시점을 보장할 수 없다. 독립된 약한 참조와 강제 수집을 분리한다.
  run("const control = new WeakRef({});");
  auto pressure = [&]() {
    for (int i = 0; i < 3; i++) {
      Check(spinon_runtime_session_notify_memory_pressure(
                session.get(), SPINON_MEMORY_PRESSURE_CRITICAL) == 0, "압력 전달");
      Check(spinon_runtime_session_notify_memory_pressure(
                session.get(), SPINON_MEMORY_PRESSURE_NONE) == 0, "압력 해제");
      run("void 0");
    }
  };
  pressure();
  run("const signalOnly = control.deref() === undefined;");
  std::printf("control_after_pressure=%s\n",
              Eval(session, "if (!signalOnly) throw Error('pending')") == 0 ? "gone" : "present");
  auto collect = [&]() {
    pressure();
    for (int i = 0; i < 2; ++i) run("spinon.__internal.requestLifecycleCollectionForTesting()");
  };
  collect();
  run("if (control.deref()) throw Error('control')");
  auto empty = [&]() {
    collect();
    run("if (weak.deref()) throw Error('listener cycle')");
    for (const char *key : {" document_nodes=0 ", " document_string_units=0 ",
                            " document_collection_live_handles=0 ",
                            " document_collection_deferred=0 ", " document_collection_poisoned=0 "}) {
      Check(std::strstr(report, key) != nullptr, key);
    }
  };
  run(R"(
    let weak, peer, hits = 0;
    const attach = node => {
      weak = new WeakRef(node);
      node.addEventListener('check', e => {
        if (node === e.target) hits++;
      });
    };
    const verify = node => {
      const before = hits;
      if (node !== weak.deref()) throw Error('listener identity');
      node.dispatchEvent(new Event('check'));
      if (hits !== before + 1) throw Error('listener missing');
    };
    const create = () => {
      const root = document.createElement('div');
      const child = document.createElement('button');
      const sibling = document.createTextNode('test');
      root.appendChild(child);
      root.appendChild(sibling);
      attach(child);
      document.appendChild(root);
    };
    const detach = () => {
      const root = document.documentElement;
      verify(root.firstChild);
      peer = root.lastChild;
      document.removeChild(root);
    };
  )");
  for (int i = 0; i < 24; ++i) {
    run("create()");
    collect();
    run("detach()");
    collect();
    run("verify(peer.parentNode.firstChild); peer = null");
    empty();
  }
  run(R"(
    let replaced, cleared, clicks = 0;
    const mount = () => {
      const root = document.createElement('div');
      const button = document.createElement('button');
      weak = new WeakRef(button);
      root.appendChild(button);
      root.appendChild(document.createTextNode('peer'));
      document.appendChild(root);
      button.onclick = () => { throw Error('old'); };
      replaced = new WeakRef(button.onclick);
      button.onclick = e => { if (button === e.target) clicks++; };
    };
    const verifyHandler = button => {
      if (button !== weak.deref() || replaced.deref()) throw Error('handler identity');
      const before = clicks;
      button.click();
      if (clicks !== before + 1) throw Error('missing handler');
    };
    const dropHandler = button => {
      cleared = new WeakRef(button.onclick);
      button.onclick = null;
    };
  )");
  for (int i = 0; i < 24; ++i) {
    run("mount()");
    collect();
    run("verifyHandler(document.documentElement.firstChild)");
    run("peer = document.documentElement.lastChild; document.removeChild(document.documentElement)");
    collect();
    run("verifyHandler(peer.parentNode.firstChild); peer = null");
    empty();
  }
  run("mount(); dropHandler(document.documentElement.firstChild)");
  collect();
  run("if (cleared.deref() || replaced.deref() || clicks !== 48) throw Error('clear')");
  run("document.removeChild(document.documentElement)");
  empty();
  std::puts("handler_cycles=24 connected=24 peer=24 replaced=25 cleared=1 nodes=0 units=0 live=0 deferred=0 poisoned=0");
  run(R"(
    const publish = spinon.__internal.claimRenderer();
    const id = spinon.__internal.readDocument(8,0).value;
    publish([{type:'createElement', id, namespace:'http://www.w3.org/1999/xhtml', name:'div'},
             {type:'append', parent:0, node:id}]);
    attach(document.documentElement);
    let rejected = false;
    try { document.removeChild(document.documentElement); } catch { rejected = true; }
    if (!rejected) throw Error('writer');
  )");
  collect();
  run("verify(document.documentElement); publish([{type:'remove', parent:0, node:id}])");
  empty();
  run("if (hits !== 49) throw Error('count')");
  std::puts("cycles=24 connected=24 peer=24 renderer=1 rejected=1 nodes=0 units=0 live=0 deferred=0 poisoned=0");
  return 0;
}
