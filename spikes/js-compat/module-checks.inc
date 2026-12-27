// 전용 실행 파일의 임시 입력으로 검증한다. 앱 런타임에는 이 검사 코드를 넣지 않는다.
int CheckModules(const std::string &root) {
#if defined(__ANDROID__)
  const char *platform = "android", *arch = "arm64-v8a";
#else
  const char *platform = "ios", *arch = "arm64";
#endif
  auto load = [&](const Session &session, const std::string &name, int expected,
                  const char *feature = "main", const char *host = "runtime:test") {
    std::string directory = root + "/" + name;
    SpinonLocalGraph input{directory.c_str(), "net.example.app", platform, arch, host, feature};
    int result = spinon_runtime_session_eval_local_graph(session.get(), &input, report, sizeof(report));
    Check(result == expected, name.c_str());
  };
  for (const char *tool : {"vite", "rspack"}) {
    auto session = Open();
    load(session, tool, 0);
    Check(Eval(session, R"(
      globalThis.initial = document.documentElement.firstChild;
      if (order.join() !== 'main' || initial.nodeValue !== '대기') throw Error('조기 평가');
    )") == 0, tool);
    for (int i : {1, 2}) {
      Check(spinon_runtime_session_dispatch(session.get(), 1, report, sizeof(report)) == 0, tool);
      Check(Eval(session,
        "if (order.join() !== 'main,lazy' || initial !== document.documentElement.firstChild || "
        "initial.nodeValue !== '열기" + std::to_string(i) + "') throw Error('입력 후 문서 불일치')"
      ) == 0, tool);
    }
    std::printf("bundle=%s lazy=once namespace=same document=대기,열기1,열기2\n", tool);
  }
  for (const char *name : {"static", "extra", "link", "syntax", "attributes", "async", "reexport"}) {
    auto session = Open();
    load(session, name, -4);
    Check(Eval(session, "if (globalThis.ran || globalThis.order) throw Error('부분 실행')") == 0, name);
    // 준비 중 거부된 후보는 세션에 게시되지 않는다.
    load(session, "raw", 0);
  }
  {
    auto session = Open();
    load(session, "throws", -4);
    Check(std::string(report).find("entry-failed") != std::string::npos, "진입점 오류 보고");
    load(session, "raw", -4);
  }
  auto session = Open();
  load(session, "raw", -1, "absent");
  load(session, "raw", -1, "main", "runtime:other");
  for (const char *name : {"wrong-app", "wrong-abi", "wrong-platform", "wrong-version", "tampered", "utf8", "envelope"}) {
    load(session, name, -1);
  }
  std::puts("preflight=ok graph=ok retry=ok entry-error=ok");
  load(session, "raw", 0);
  load(session, "vite", -4);
  Check(Eval(session, "if (order.join() !== 'shared,main') throw Error(order.join())") == 0,
        "순환 의존과 초기 평가 순서");
  // 호스트가 이 작업만을 위해 생성한 파일을 치운 뒤에 import를 호출한다.
  std::puts("ready=remove-source");
  std::fflush(stdout);
  const auto end = Clock::now() + 15s;
  while (std::ifstream(root + "/raw/manifest.json").good()) {
    Check(Clock::now() < end, "임시 그래프 제거 대기");
    std::this_thread::sleep_for(5ms);
  }
  Check(Eval(session, Read((root + "/verify.js").c_str())) == 0, "동적 요청 제출");
  Check(Eval(session, "if (!globalThis.done) throw Error(globalThis.problem || 'pending')") == 0,
        "동적 요청 결과");
  std::puts("cycle=ok meta=ok cache=ok errors=ok origin=ok immutable=ok");
  return 0;
}

// CLI에서 만든 React 프로젝트를 세션의 문서와 이벤트 경로로 확인한다.
int CheckReactGraph(const std::string &directory) {
#if defined(__ANDROID__)
  const char *platform = "android", *arch = "arm64-v8a";
#else
  const char *platform = "ios", *arch = "arm64";
#endif
  auto session = Open();
  SpinonLocalGraph input{directory.c_str(), "net.example.app", platform, arch, "runtime:test", "main"};
  Check(spinon_runtime_session_eval_local_graph(session.get(), &input, report, sizeof(report)) == 0,
        "CLI 그래프 실행");
  Wait(session, "document.documentElement?.firstChild?.nodeValue === '0'");
  Check(Eval(session, R"(
    if (globalThis.calls !== undefined) throw Error('모듈 조기 실행');
    globalThis.initial = document.documentElement.firstChild;
  )") == 0, "지연 모듈 실행 전");
  for (int i : {1, 2}) {
    Check(spinon_runtime_session_dispatch(session.get(), 1, report, sizeof(report)) == 0, "React 버튼");
    Wait(session, "initial === document.documentElement.firstChild && globalThis.calls === 1 && "
                  "initial.nodeValue === '" + std::to_string(i) + "'");
  }
  std::printf("platform=%s values=0,1,2 lazy=once retained=ok\n", platform);
  return 0;
}
