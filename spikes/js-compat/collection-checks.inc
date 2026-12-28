// 테스트 입력은 강제 수집과 같은 명시적 빌드에서만 컴파일한다.
int CheckCollectionAllocation() {
  auto session = Open();
  auto step = [&](const char *stage, int count, const std::string &code) {
    Check(Eval(session, code) == 0, stage);
    std::printf("%s %d %s\n", stage, count, report);
  };
  step("invalid", 0, R"(
    const reject = spinon.__internal.rejectCollectionAllocationForTesting;
    const collectNow = spinon.__internal.requestLifecycleCollectionForTesting;
    const mustReject = (...args) => {
      try { reject(...args); } catch(e) { if(e instanceof TypeError) return; throw e; }
      throw Error('S03 collection allocation target was accepted');
    };
    mustReject(); mustReject(0); mustReject('1'); mustReject(3); mustReject(1,2);
    let keep, weak, items = [];
    const check = () => {
      if(keep.deref() !== items[0] || items.some(t => t.data !== 'abc')) throw Error('lost wrapper');
    };
  )");
  for (int count : {1, 17, 65}) {
    step("root", count, "while(items.length < " + std::to_string(count+1) + R"() {
      items.push(document.createTextNode('abc'));
    }
    if(!keep) keep = new WeakRef(items[0]);
    weak = new WeakRef(items[items.length - 1]);
    check();
    reject(1); mustReject(2);
    )");
    step("retryRoot", count, "check(); reject(2); collectNow()");
    step("drop", count, "check(); items.length = 1; reject(2); collectNow()");
    step("retryDrop", count, "check(); if(weak.deref())throw Error('pending'); collectNow()");
    step("retained", count, "check()");
  }
  step("release", 0, "items.length = 0; collectNow()");
  step("empty", 0, "if(keep.deref())throw Error('retained'); collectNow()");
  // 빈 벡터에서 할당 요청이 없으면 시험 신호도 그 검사까지만 유효하다.
  session = Open();
  step("unused", 0, "spinon.__internal.rejectCollectionAllocationForTesting(1)");
  step("fresh", 1, "let node = document.createTextNode('new')");
  step("end", 0, "node = null; spinon.__internal.requestLifecycleCollectionForTesting()");
  step("closed", 0, "void 0");
  return 0;
}
