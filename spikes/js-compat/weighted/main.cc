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

static int run(bool weighted) {
  char startup[4096] = {};
  auto create = weighted ? spinon_runtime_session_new_with_weighted_animation_frames
                         : spinon_runtime_session_new_with_animation_frames;
  auto session = create(startup, sizeof(startup));
  if (!session) return 2;
  std::printf("start %s\n", startup);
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
  spinon_runtime_session_free(session);
  return (early!=1 || ended || cancel!=0 || blocker.status!=-8 || after.status!=0) ? 3 : 0;
}

int main(int argc, char **argv) {
  if (argc != 2 || (std::strcmp(argv[1],"strict") && std::strcmp(argv[1],"weighted"))) return 1;
  return run(!std::strcmp(argv[1],"weighted"));
}
