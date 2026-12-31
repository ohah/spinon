#include "spinon_ffi.h"
#include <array>
#include <atomic>
#include <chrono>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <string>
#include <thread>
#include <vector>

using namespace std::chrono_literals;
using Clock = std::chrono::steady_clock;

struct Result {
  int status = 1;
  char report[4096] = {};
};

// 포화 관측은 JS 명령을 추가하지 않는다. 잠금 경합만 별도 시도한다.
static int inspect(SpinonRuntimeSession *session, char *output, size_t capacity) {
  auto until = Clock::now()+1s;
  for (;;) {
    int result = spinon_runtime_session_try_scheduler_report(session, output, capacity);
    if (result != -5 || Clock::now()>=until) return result;
    if (!output || !capacity || output[0] != 0) return -9;
    std::this_thread::yield();
  }
}

static bool sample(SpinonRuntimeSession *session, const char *phase, bool checkBuffer=false) {
  char buffer[4096] = {};
  if (inspect(session,buffer,sizeof(buffer)) != 0 || !std::memchr(buffer,0,sizeof(buffer))) return false;
  if (checkBuffer) {
    size_t length = std::strlen(buffer);
    if (!length || length+2 > sizeof(buffer)) return false;
    char probe[4096] = {'x'};
    if (inspect(nullptr,probe,1) != -1 || probe[0] != 0) return false;
    if (inspect(session,nullptr,1) != -1 || inspect(session,probe,0) != -1) return false;
    std::memset(probe,'x',sizeof(probe));
    if (inspect(session,probe,length) != -3 || probe[0]!=0 || probe[length]!='x') return false;
    if (inspect(session,probe,length+1)!=0 || probe[length]!=0 ||
        probe[length+1]!='x' || std::memcmp(buffer,probe,length)!=0) return false;
  }
  std::printf("stats %s %s\n",phase,buffer);
  return true;
}

#include "frame-order.inc"
#include "frame-pressure.inc"

static int run(bool weighted, bool measure, bool frames, bool pressure) {
  char startup[4096] = {};
  auto create = weighted ? spinon_runtime_session_new_with_weighted_animation_frames
                         : spinon_runtime_session_new_with_animation_frames;
  auto session = create(startup, sizeof(startup));
  if (!session) return 2;
  if (frames || pressure) {
    const char *expected = weighted ? "queue_policy=weighted-8-4-1-fifo" : "queue_policy=strict-priority-fifo";
    auto probe = pressure ? frame_pressure : frame_order;
    int result = std::strstr(startup, expected) ? probe(session, weighted ? "weighted" : "strict") : 3;
    spinon_runtime_session_free(session);
    return result;
  }
  std::printf("start %s\n", startup);
  bool valid = !measure || sample(session,"start",true);
  Result blocker;
  std::atomic<bool> completed = false;
  // 요청을 채우는 동안 소유 스레드를 잡아 둔다. 실패 시에도 영구 대기를 피한다.
  std::thread worker([&] {
    blocker.status = spinon_runtime_session_eval_with_priority(session,
      "for(let until=Date.now()+10000;Date.now()<until;){}",
      SPINON_TASK_PRIORITY_BACKGROUND, blocker.report, sizeof(blocker.report));
    completed = true;
  });
  std::this_thread::sleep_for(100ms);
  std::array<Result,65> requests{};
  std::atomic<int> finished = 0;
  std::vector<std::thread> callers;
  for (int i=0; i<65; i++) {
    callers.emplace_back([&,i] {
      auto &r = requests[i];
      const char *js = "globalThis.n=(globalThis.n||0)+1;spinon.createNode(n,'row')";
      auto rank = i < 42 ? SPINON_TASK_PRIORITY_USER_BLOCKING :
                  i < 58 ? SPINON_TASK_PRIORITY_USER_VISIBLE : SPINON_TASK_PRIORITY_BACKGROUND;
      r.status = spinon_runtime_session_eval_with_priority(session,js,rank,r.report,sizeof(r.report));
      ++finished;
    });
  }
  auto limit = Clock::now()+5s;
  while (!finished && !completed && Clock::now()<limit) std::this_thread::sleep_for(1ms);
  int early = finished;
  bool ended = completed;
  if (measure && !sample(session,"full")) valid=false;
  int cancel = spinon_runtime_session_cancel(session);
  worker.join();
  for (auto &caller : callers) caller.join();
  std::printf("blocker early=%d ended=%d cancel=%d result=%d %s\n",
              early, int(ended), cancel, blocker.status, blocker.report);
  for (int i=0; i<65; i++) {
    const auto &r = requests[i];
    std::printf("request id=%d result=%d %s\n",i,r.status,r.report);
  }
  Result after;
  after.status = spinon_runtime_session_eval(session,
    "if(n!==64)throw Error('count');spinon.createNode(++n,'after')",
    after.report,sizeof(after.report));
  std::printf("after result=%d %s\n",after.status,after.report);
  if (measure && !sample(session,"after")) valid=false;
  spinon_runtime_session_free(session);
  if (!valid) return 4;
  return (early!=1 || ended || cancel!=0 || blocker.status!=-8 || after.status!=0) ? 3 : 0;
}

int main(int argc, char **argv) {
  if (argc < 2 || argc > 3) return 1;
  bool sources = argc == 3 && !std::strcmp(argv[2], "--sources");
  bool frames = argc == 3 && !std::strcmp(argv[2], "--frame-order");
  bool pressure = argc == 3 && !std::strcmp(argv[2], "--frame-pressure");
  if (argc == 3 && !sources && !frames && !pressure) return 1;
  if (std::strcmp(argv[1],"strict") && std::strcmp(argv[1],"weighted")) return 1;
  return run(!std::strcmp(argv[1],"weighted"), sources, frames, pressure);
}
