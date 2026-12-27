#include "spinon_ffi.h"
#include "scheduler.inc"
#include <chrono>
#include <cstring>
#include <thread>
#include <cstdio>
#include <cstdlib>
#include <memory>

// 시험 앱의 단일 직렬 작업자에서만 호출한다. 다른 스레드가 포인터를 보유하지 않는다.
class TimerLifecycle {
 public:
  const char *Step(bool active) {
    if (!session_) {
      if (!active) return "error-initial";
      session_.reset(spinon_runtime_session_new(report_, sizeof(report_)));
      if (!session_ || !Eval("globalThis.count=0; globalThis.cycle=0")) return "error-session";
      if (!Eval(kScheduler) || !Eval("if (liveScheduler.movedBack) throw Error('clock')"))
        return "error-clock";
      return "ready";
    }
    if (active == !paused_) return "error-duplicate";
    if (!active) {
      if (spinon_runtime_session_set_timers_paused(session_.get(), 1) != 0 ||
          !Eval("setTimeout(()=>++count,0); globalThis.clearMe=setTimeout(()=>count+=100,0)") ||
          !Eval("globalThis.suspendedAt=performance.now();"
                "liveScheduler.trace.length=0; liveScheduler.start()") ||
          !Eval("if(count!==cycle || liveScheduler.trace.length) throw Error('early')")) return "error-pause";
      paused_ = true;
      return "held";
    }
    if (!Eval("if(count!==cycle || liveScheduler.trace.length || performance.now()<=suspendedAt)"
              " throw Error('background'); clearTimeout(clearMe); ++cycle") ||
        spinon_runtime_session_set_timers_paused(session_.get(), 0) != 0 ||
        !Eval("if(count!==cycle) throw Error('resume')")) return "error-resume";
    const auto deadline = std::chrono::steady_clock::now() + std::chrono::seconds(5);
    while (!Eval("if(!liveScheduler.trace.includes('delayed')) throw Error('pending-clock')")) {
      if (!std::strstr(report_, "pending-clock") || std::chrono::steady_clock::now() >= deadline)
        return "error-deadline";
      std::this_thread::sleep_for(std::chrono::milliseconds(2));
    }
    if (!Eval("if(liveScheduler.trace.join()!=='input,normal,yield,micro,continued,delayed')"
              " throw Error('order')")) return "error-order";
    paused_ = false;
    std::snprintf(message_, sizeof(message_), "resumed-%u scheduler-ok", ++cycles_);
    return message_;
  }

 private:
  bool Eval(const char *source) {
    return spinon_runtime_session_eval_with_priority(session_.get(), source,
        SPINON_TASK_PRIORITY_BACKGROUND, report_, sizeof(report_)) == 0 &&
        !std::strstr(report_, "timer_failures=");
  }
  std::unique_ptr<SpinonRuntimeSession, decltype(&spinon_runtime_session_free)> session_{
      nullptr, spinon_runtime_session_free};
  bool paused_ = false;
  unsigned cycles_ = 0;
  char report_[8192]{};
  char message_[48]{};
};
