// 전용 시험 서버가 수신을 확인할 때까지 이 실행의 실패 기록을 보존한다.
int32_t DeliverReport(void *user, const uint8_t *data, size_t size) {
  if (!user) return 0;
  const int fd = socket(AF_INET, SOCK_STREAM, 0);
  if (fd < 0) return 0;
  struct sockaddr_in addr{};
  addr.sin_family = AF_INET;
  addr.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
  addr.sin_port = htons(*static_cast<int *>(user));
  bool ok = false;
  if (connect(fd, reinterpret_cast<sockaddr *>(&addr), sizeof(addr)) == 0) {
    std::string request = "POST /failures HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\n"
                          "Connection: close\r\nContent-Length: " + std::to_string(size) + "\r\n\r\n";
    request.append(reinterpret_cast<const char *>(data), size);
    timeval deadline{3, 0};
    setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &deadline, sizeof(deadline));
    char status[12] = {};
    ok = send(fd, request.data(), request.size(), 0) == static_cast<ssize_t>(request.size()) &&
         recv(fd, status, sizeof(status), MSG_WAITALL) == sizeof(status) &&
         std::memcmp(status, "HTTP/1.1 204", sizeof(status)) == 0;
  }
  close(fd);
  return ok;
}

int CheckOta(const std::string &dir, const std::string &stage, int port, bool stream = false) {
#if defined(__ANDROID__)
  const char *platform = "android", *arch = "arm64-v8a";
#else
  const char *platform = "ios", *arch = "arm64";
#endif
  const auto builtin = dir + "/A", root = dir + "/persist";
  SpinonOtaConfig config{{builtin.c_str(), "net.example.app", platform, arch, "runtime:test", "main"},
                         root.c_str(), "stable", "db-1", "dev", {}, 1500};
  const auto key = Read((dir+"/key.hex").c_str());
  Check(key.size()==64, "공개 키 길이");
  for (int i=0;i<32;++i) config.public_key[i] = std::stoi(key.substr(i*2,2),nullptr,16);
  std::unique_ptr<SpinonOta,decltype(&spinon_ota_close)> handle(spinon_ota_open(&config),spinon_ota_close);
  auto *ota=handle.get();
  Check(ota != nullptr, "복구 저장소 열기");
  auto install = [&](std::string name,int expected) {
    const int value=stream ? DownloadOta(ota,name,port) : spinon_ota_install(ota,(dir+"/"+name).c_str());
    if (value!=expected) std::fprintf(stderr,"install=%s status=%d\n",name.c_str(),value);
    Check(value==expected,"업데이트 설치");
  };
  auto verify = [&](std::string id) {
    uint64_t attempt=0;
    auto *session=spinon_ota_session(ota,&attempt);
    Check(session && attempt,"실행 세션 확인");
    auto expect = [&](const std::string &text) {
      std::string check="if (document.documentElement?.firstChild?.nodeValue !== '"+text+
                        "' || globalThis.bootCount !== 1) throw Error('잘못된 버전')";
      const auto deadline=Clock::now()+1s;
      while (spinon_runtime_session_eval(session,check.c_str(),report,sizeof(report))!=0) {
        Check(Clock::now()<deadline,"실제 문서");
        std::this_thread::sleep_for(2ms);
      }
    };
    expect(id);
    if (id=="F") {
      auto evaluate = [&](const std::string &script) {
        return spinon_runtime_session_eval(session,script.c_str(),report,sizeof(report));
      };
      Check(evaluate("if (order.join() !== 'shared,main' || globalThis.done) throw Error('초기 순서')")==0,
            "서명 그래프에서 동적 모듈 평가 보류");
      Check(evaluate(Read((dir+"/verify.js").c_str()))==0,"서명 그래프 동적 모듈 요청");
      Check(evaluate("if (!globalThis.done) throw Error(globalThis.problem || 'pending')")==0,
            "서명 그래프의 순환, 지연 평가와 출처 검사");
      std::puts("signed-cycle=ok meta=ok cache=ok errors=ok origin=ok");
    }
    if (id=="B") {
      Check(spinon_runtime_session_dispatch(session,1,report,sizeof(report))==0,"복구된 React 입력");
      expect("B+");
      std::puts("react=B->B+ lazy=ok");
    }
    std::printf("platform=%s attempt=%llu document=%s\n",platform,
                static_cast<unsigned long long>(attempt),id.c_str());
    return attempt;
  };
  auto start = [&](std::string id) {
    const int code=spinon_ota_start(ota);
    if (code) std::fprintf(stderr,"start=%s status=%d\n",id.c_str(),code);
    Check(code==0,"첫 실행");
    return verify(id);
  };
  auto ready = [&](uint64_t attempt){
    Check(spinon_ota_observe(ota,attempt,SPINON_OTA_RENDERED)==0,"첫 프레임 신호만 도착");
    Check(spinon_ota_observe(ota,attempt,SPINON_OTA_CORE_READY)==1,"핵심 기능 준비");
    Check(spinon_ota_observe(ota,attempt,SPINON_OTA_FAILED)==-3,"지난 시도 거부");
  };
  SpinonOtaReclaimStats stats{};
  auto reclaim = [&](uint64_t graphs) {
    SpinonOtaReclaimStats preview{};
    Check(spinon_ota_reclaim(ota,0,&preview)==0 && preview.graphs==graphs,"삭제 전 참조 점검");
    Check(spinon_ota_reclaim(ota,1,&stats)==0 && stats.graphs==graphs &&
          stats.objects==preview.objects && stats.logical_bytes==preview.logical_bytes,"정리 결과");
    std::printf("reclaimed graphs=%llu objects=%llu logical=%llu\n",
        static_cast<unsigned long long>(graphs),static_cast<unsigned long long>(stats.objects),
        static_cast<unsigned long long>(stats.logical_bytes));
    Check(spinon_ota_reclaim(ota,0,&preview)==0 && preview.graphs==0 && preview.objects==0,
          "정리 반복");
  };
  if (stage=="damaged") {
    Check(spinon_ota_reclaim(ota,1,&stats)==-5,"손상 시 정리 금지");
    Check(spinon_ota_builtin_only(ota)==1,"내장 버전만 허용");
    install("F",-5);
    ready(start("A"));
    std::puts("damaged=protected builtin-only=ok");
    return 0;
  }
  Check(spinon_ota_builtin_only(ota)==0,"복구 기록 검증");
  if (stage=="prepare") {
    ready(start("A"));
    if (stream) {
      auto invalid = [](void *, uint8_t *, size_t n) -> int32_t { return static_cast<int32_t>(n)+1; };
      Check(spinon_ota_install_stream(ota, nullptr, nullptr, 10000)==-1, "읽기 함수 필요");
      Check(spinon_ota_install_stream(ota, invalid, nullptr, 10000)==-5, "잘못된 읽기 길이");
      install("cut",-5);
    }
    install("forged",-8);
    Check(spinon_ota_set_staging_limit(ota,0)==0,"설치 공간 제한");
    install("B",-9);
    Check(spinon_ota_set_staging_limit(ota,UINT64_MAX)==0,"설치 공간 제한 해제");
    Check(spinon_ota_reclaim(ota,2,&stats)==-1 && spinon_ota_reclaim(ota,1,nullptr)==-1,"정리 입력");
    reclaim(0);
    install("B",0);
    std::puts("quota=refused retry=ok");
    ready(start("B"));
    install("C",0);
    reclaim(0);
    ready(start("B"));
    reclaim(1);
    install("C",-6);
    install("D",0);
    ready(start("B"));
    install("E",0);
    reclaim(1);
    auto pending=start("E");
    Check(spinon_ota_reclaim(ota,1,&stats)==-2,"시작 중 정리 금지");
    Check(spinon_ota_observe(ota,pending,SPINON_OTA_RENDERED)==0,"미확정");
    Check(spinon_ota_flush(ota,DeliverReport,nullptr)==0,"오프라인");
    std::puts("signature=ok exception=ok timeout=ok replay=ok exit=unconfirmed");
    std::fflush(stdout);
    // 소멸자와 정상 종료 처리를 생략하고 다음 프로세스에서 복원한다.
    std::_Exit(0);
  }
  if (stage=="restart") {
    Check(spinon_ota_reclaim(ota,1,&stats)==-2,"중단된 시작 보호");
    auto previous=start("B");
    Check(spinon_ota_observe(ota,previous,SPINON_OTA_FAILED)==2,"이전 버전 실패");
    Check(spinon_ota_observe(ota,previous,SPINON_OTA_RENDERED)==-3,"폐기한 세션 신호");
    ready(verify("A"));
    Check(spinon_ota_flush(ota,DeliverReport,nullptr)==0,"연결 전 보존");
    reclaim(2);
    install("F",0);
    ready(start("F"));
    std::puts("restart=restored second-failure=builtin newer=ready");
    return 0;
  }
  if (stage=="report-state") {
    // 서명 앱이 실제로 만든 두 상태를 사용한다. 순번과 보고는 같고 실행 번호만 다르다.
    const auto path=root+"/state.json";
    const auto original=Read(path.c_str());
    ready(start("F"));
    const auto advanced=Read(path.c_str());
    Check(original!=advanced,"다른 정상 시작 기록");
    handle.reset();
    auto save=[](const std::string &name,const std::string &bytes) {
      std::ofstream out(name,std::ios::binary|std::ios::trunc);
      out.write(bytes.data(),bytes.size());
      out.close();
      Check(out.good(),"상태 주입");
    };
    save(path,original);
    handle.reset(spinon_ota_open(&config));
    ota=handle.get();
    Check(ota && spinon_ota_builtin_only(ota)==0,"이전 상태 열기");
    struct Change {
      const std::string &path;
      const std::string &advanced;
      decltype(+save) write;
      int calls;
    } change{path,advanced,+save,0};
    auto deliver=[](void *ctx,const uint8_t *,size_t size)->int32_t {
      auto &event=*static_cast<Change *>(ctx);
      Check(size>0,"보고 원문");
      if (++event.calls!=1) return 0;
      event.write(event.path,event.advanced);
      return 1;
    };
    const auto result=spinon_ota_flush(ota,deliver,&change);
    handle.reset();
    const bool kept=Read(path.c_str())==advanced;
    std::printf("report-state platform=%s flush=%d calls=%d preserved=%d\n",
        platform,result,change.calls,static_cast<int>(kept));
    std::fflush(stdout);
    Check(result==-5 && change.calls==1 && kept,"보고 확인 전의 외부 상태 보존");
    return 0;
  }
  Check(stage=="online" && port>0,"전송 조건");
  ready(start("F"));
  Check(spinon_ota_flush(ota,DeliverReport,&port)==0,"서버 거절 시 보존");
  Check(spinon_ota_flush(ota,DeliverReport,&port)==4,"네 건 수신 확인");
  Check(spinon_ota_flush(ota,DeliverReport,&port)==0,"수신 확인 뒤 대기열 비움");
  std::puts("online=ok reports=4 retried=1 remaining=0");
  return 0;
}
