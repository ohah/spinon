#include "spinon_ffi.h"
#include "lifecycle/frame-source.h"
#if defined(SPINON_ENABLE_S03_DOM_GC_FIXTURE) && SPINON_ENABLE_S03_DOM_GC_FIXTURE
#include "../../native/v8/src/fixtures/collection_timing.h"
#endif

#include <arpa/inet.h>
#include <sys/socket.h>
#include <unistd.h>
#include <chrono>
#include <cstdio>
#include <cstring>
#include <cstdlib>
#include <fstream>
#include <iterator>
#include <memory>
#include <string>
#include <thread>

namespace {
using Clock = std::chrono::steady_clock;
using namespace std::chrono_literals;
using Session = std::unique_ptr<SpinonRuntimeSession, decltype(&spinon_runtime_session_free)>;

char report[16384] = {};

void Check(bool ok, const char *label) {
  if (!ok) {
    std::fprintf(stderr, "%s\n%s\n", label, report);
    std::exit(1);
  }
}

std::string Read(const char *path) {
  std::ifstream file(path, std::ios::binary);
  std::string source((std::istreambuf_iterator<char>(file)), {});
  Check(!file.bad() && !source.empty() && source.find('\0') == std::string::npos, path);
  return source;
}

Session Open() {
  Session session(spinon_runtime_session_new(report, sizeof(report)), spinon_runtime_session_free);
  Check(session != nullptr, "세션 생성");
  return session;
}

int Eval(const Session &session, const std::string &source) {
  return spinon_runtime_session_eval_with_priority(session.get(), source.c_str(),
      SPINON_TASK_PRIORITY_BACKGROUND, report, sizeof(report));
}

void Wait(const Session &session, const std::string &condition) {
  const auto end = Clock::now() + 5s;
  for (;;) {
    const auto status = Eval(session, "if (!(" + condition + ")) throw Error('wait-j02')");
    Check(std::string(report).find("timer_failures=") == std::string::npos, "타이머 예외");
    if (status == 0) return;
    Check(status == -4 && std::string(report).find("wait-j02") != std::string::npos &&
              Clock::now() < end, condition.c_str());
    std::this_thread::sleep_for(2ms);
  }
}
#include "module-checks.inc"
#include "ota-stream.inc"
#include "ota-checks.inc"
#include "renderer-checks.inc"
#if defined(SPINON_ENABLE_S03_DOM_GC_FIXTURE) && SPINON_ENABLE_S03_DOM_GC_FIXTURE
#include "listener-checks.inc"
#include "collection-checks.inc"
#include "scan-checks.inc"
#endif
#include "diagnostics-checks.inc"
#include "timer-lifecycle-checks.inc"
#include "scheduler-checks.inc"
#include "frame-checks.inc"
#include "abort-checks.inc"
#include "user-timing-checks.inc"
}  // namespace

int main(int argc, char **argv) {
#if defined(SPINON_ENABLE_S03_DOM_GC_FIXTURE) && SPINON_ENABLE_S03_DOM_GC_FIXTURE
  if (argc == 2 && std::strcmp(argv[1], "--scan-cost") == 0) return CheckScanCosts();
  if (argc == 2 && std::strcmp(argv[1], "--scan-repeat") == 0) return CheckScanRepeat();
  if (argc == 2 && std::strcmp(argv[1], "--listeners") == 0) return CheckListeners();
  if (argc == 2 && std::strcmp(argv[1], "--collection-allocation") == 0) return CheckCollectionAllocation();
#endif
  if (argc == 3 && std::strcmp(argv[1], "--browser-apis") == 0) {
    auto session = Open();
    Check(Eval(session, Read(argv[2])) == 0, "추가 브라우저 API 노출 비교");
    std::puts("browser_apis=matched");
    return 0;
  }
  if (argc == 3 && std::strcmp(argv[1], "--user-timing") == 0) return CheckUserTiming(Read(argv[2]));
  if (argc == 5 && std::strcmp(argv[1], "--ota-stream") == 0) return CheckOta(argv[2], argv[3], std::atoi(argv[4]), true);
  if (argc == 5 && std::strcmp(argv[1], "--ota") == 0) return CheckOta(argv[2], argv[3], std::atoi(argv[4]));
  if (argc == 3 && std::strcmp(argv[1], "--modules") == 0) return CheckModules(argv[2]);
  if (argc == 3 && std::strcmp(argv[1], "--react-graph") == 0) return CheckReactGraph(argv[2]);
  const bool adapter_document = argc == 3 && (std::strcmp(argv[1], "--vue-document") == 0 ||
      std::strcmp(argv[1], "--svelte-document") == 0);
  if (adapter_document || (argc == 3 && std::strcmp(argv[1], "--document") == 0)) {
    auto session = Open();
    Check(Eval(session, Read(argv[2])) == 0, "문서 어댑터 초기화");
    Wait(session, "globalThis.documentCaseReady === true || !!globalThis.adapterError");
    if (adapter_document) Check(Eval(session, "if (globalThis.adapterError) throw Error(adapterError)") == 0, "문서 초기화");
    Check(Eval(session, "documentCaseCheck()") == 0, "문서 구조와 속성");
    Check(Eval(session, "if (!(globalThis.clickId === 2)) throw Error('target')") == 0,
          "입력 대상 확인");
    // 검사 코드가 지정한 버튼의 ID 외에는 입력을 받지 않는다.
    Check(spinon_runtime_session_dispatch(session.get(), 2, report, sizeof(report)) == 0,
          "교체한 처리기");
    Check(Eval(session, "documentCaseRemove()") == 0, "마운트 해제");
    if (adapter_document) Wait(session, "globalThis.adapterRemoved === true");
    Check(spinon_runtime_session_dispatch(session.get(), 2, report, sizeof(report)) == 0,
          "분리한 대상");
    Check(Eval(session, "documentCaseFinish()") == 0, "해제 후 상태");
    Check(Eval(session, "documentCaseReject()") == 0, "오류 후 이전 문서 보존");
    if (adapter_document) Wait(session, "globalThis.adapterRejectionConfirmed === true");
    std::puts("document=ok rollback=ok tags=9 mixed-text=ok ordering=ok update=ok retained=ok dispatch=ok removed=ok");
    return 0;
  }
  if (argc != 14) return 2;
  {
    auto streams = Open();
    Check(Eval(streams, Read(argv[13])) == 0, "읽기 스트림 입력");
    Wait(streams, "typeof streamsCheck === 'string'");
    Check(Eval(streams, "compareResult()") == 0, "읽기 스트림 비교");
    std::puts("streams=match");
  }
  {
    auto binary = Open();
    Check(Eval(binary, Read(argv[12])) == 0, "바이너리와 폼 입력");
    Wait(binary, "typeof binaryCheck === 'string'");
    Check(Eval(binary, "compareResult()") == 0, "바이너리와 폼 비교");
    std::puts("binary=match");
  }
  Check(Eval(Open(), Read(argv[11])) == 0, "플랫폼 난수와 UUID");
  std::puts("crypto=match uuid=256");
  {
    auto objects = Open();
    Check(Eval(objects, Read(argv[10])) == 0, "요청과 응답 입력");
    Wait(objects, "typeof fetchCheck === 'string'");
    Check(Eval(objects, "compareResult(); if (typeof fetch !== 'undefined') throw Error('transport')") == 0,
          "헤더와 본문 비교");
    std::puts("fetch_objects=match transport=absent");
  }
  CheckAbort(Read(argv[9]));
  Check(Eval(Open(), Read(argv[7])) == 0, "주소와 쿼리");
  std::puts("url=match chrome=53 standard_node=5");
  Check(Eval(Open(), Read(argv[8])) == 0, "문자 변환");
  std::puts("codec=match");
  CheckFrames(Read(argv[6]));
  CheckScheduler(Read(argv[5]));
  CheckTimerLifecycle();
  CheckDiagnostics(Read(argv[4]));
  auto session = Open();
  Check(Eval(session, Read(argv[1])) == 0, "동기 구간");
  Wait(session, "events.includes('end')");
  Check(Eval(session, R"(if (JSON.stringify(events) !==
    '["sync","after","promise","microtask","chained",[true,"arg",7],"nested","next",1,2,"end"]')
    throw Error(JSON.stringify(events)))") == 0, "실행 순서");
  std::puts("timers=sync,after,promise,microtask,chained,[true,arg,7],nested,next,1,2,end");
  Check(Eval(session, R"(
    const invalid = [() => setTimeout("code"), () => setInterval(null),
      () => queueMicrotask(5), () => setTimeout(() => {}, Symbol())];
    for (const run of invalid) {
      try { run(); throw Error("accepted"); }
      catch (error) { if (!(error instanceof TypeError)) throw error; }
    }
    const ids = Array.from({ length: 1024 }, () => setTimeout(() => {}, 60000));
    try { setTimeout(() => {}); throw Error("accepted"); }
    catch (error) { if (!(error instanceof RangeError)) throw error; }
    if (new Set(ids).size !== ids.length) throw Error("duplicate");
    ids.forEach(clearInterval);
  )") == 0, "등록 제한");
  std::puts("invalid=4 quota=1024 unique=1024");
  Check(Eval(session, "queueMicrotask(() => {throw Error('micro-fault')});"
                      "queueMicrotask(() => events.push('after-error'))") == -4 &&
        std::string(report).find("micro-fault") != std::string::npos, "마이크로태스크 오류");
  Check(Eval(session, "if (events.at(-1) !== 'after-error') throw Error('queue');"
                      "setTimeout(() => {throw Error('timer-fault')}, 0);"
                      "setTimeout(() => events.push('recovered'), 0)") == 0, "예외 뒤 예약");
  Check(Eval(session, "if (events.at(-1) !== 'recovered') throw Error('timer')") == 0 &&
        std::string(report).find("timer_failures=1 timer_status=-4") != std::string::npos &&
        std::string(report).find("timer-fault") != std::string::npos, "비동기 오류 보고");
  Check(Eval(session, "0") == 0 && std::string(report).find("timer_failures=") == std::string::npos,
        "오류 중복 없음");
  Check(Eval(session, "setTimeout(() => {throw ''}, 0)") == 0, "빈 예외 예약");
  Check(Eval(session, "0") == 0 &&
        std::string(report).find("timer_failures=1 timer_status=-4") != std::string::npos,
        "빈 예외 보고");
  Check(Eval(session, R"(
    const ordered = [];
    const delayed = setTimeout(() => ordered.push(99), 5000);
    const first = setTimeout(() => {
      ordered.push(1);
      setTimeout(() => ordered.push(3), 0);
      clearTimeout(delayed);
    }, 0);
    setTimeout(() => ordered.push(2), 0);
  )") == 0, "재진입과 대기 순서");
  Wait(session, "JSON.stringify(ordered) === '[1,2,3]'");
  std::puts("empty_throw=-4 nested_timer=1,2,3");
  std::puts("microtask_error=-4 timer_error=-4 resumed=1 duplicate=0");
  Check(Eval(session, R"(
    spinon.onEvent(id => {
      Promise.resolve().then(() => events.push(id));
      setTimeout(() => {
        const element = document.createElement('div');
        element.setAttribute('id', 'from-timer');
        events.push(element.getAttribute('id'));
      }, 0);
    });
  )") == 0, "입력 처리기");
  Check(spinon_runtime_session_dispatch(session.get(), 17, report, sizeof(report)) == 0, "입력");
  Wait(session, "events.at(-2) === 17 && events.at(-1) === 'from-timer'");
  std::puts("dispatch=17 host_document=from-timer");
  Check(Eval(session, Read(argv[2])) == 0, "React 번들");
  Check(Eval(session, "counter.mount()") == 0, "React 시작");
  Wait(session, "JSON.stringify(counter.read()) === '[\"button\",0]'");
  Check(Eval(session, "counter.click()") == 0, "React 상태 갱신");
  Wait(session, "JSON.stringify(counter.read()) === '[\"button\",1]'");
  Check(Eval(session, "counter.unmount()") == 0, "React 제거");
  Wait(session, "counter.read() === null");
  std::puts("react=button.0,button.1,null");
  Check(Eval(session, "setInterval(() => {while (true) {}}, 1)") == 0, "취소 준비");
  auto end = Clock::now() + 5s;
  int status;
  do {
    std::this_thread::sleep_for(5ms);
    status = spinon_runtime_session_cancel(session.get());
  } while (status == 1 && Clock::now() < end);
  Check(status == 0, "무한 반복 취소");
  Check(Eval(session, "1") == 0 && std::string(report).find("timer_status=-8") != std::string::npos,
        "중단 뒤 복구");
  Check(Eval(session, "setTimeout(() => {throw Error('stale')}, 60000)") == 0, "종료 준비");
  const auto start = Clock::now();
  session.reset();
  Check(Clock::now() - start < 5s, "종료 중 예약 폐기");
  session = Open();
  Check(Eval(session, "if (typeof events !== 'undefined') throw Error('stale')") == 0, "격리");
  std::puts("cancel=-8 pending_disposed=1 reopened=1");
  session.reset();
  CheckRenderer(Read(argv[3]));
}
