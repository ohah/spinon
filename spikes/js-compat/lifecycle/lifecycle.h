#include "spinon_ffi.h"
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
      return "ready";
    }
    if (active == !paused_) return "error-duplicate";
    if (!active) {
      if (spinon_runtime_session_set_timers_paused(session_.get(), 1) != 0 ||
          !Eval("setTimeout(()=>++count,0); globalThis.clearMe=setTimeout(()=>count+=100,0)") ||
          !Eval("if(count!==cycle) throw Error('early')")) return "error-pause";
      paused_ = true;
      return "held";
    }
    if (!Eval("if(count!==cycle) throw Error('background'); clearTimeout(clearMe); ++cycle") ||
        spinon_runtime_session_set_timers_paused(session_.get(), 0) != 0 ||
        !Eval("if(count!==cycle) throw Error('resume')")) return "error-resume";
    paused_ = false;
    std::snprintf(message_, sizeof(message_), "resumed-%u", ++cycles_);
    return message_;
  }

 private:
  bool Eval(const char *source) {
    return spinon_runtime_session_eval_with_priority(session_.get(), source,
        SPINON_TASK_PRIORITY_BACKGROUND, report_, sizeof(report_)) == 0;
  }
  std::unique_ptr<SpinonRuntimeSession, decltype(&spinon_runtime_session_free)> session_{
      nullptr, spinon_runtime_session_free};
  bool paused_ = false;
  unsigned cycles_ = 0;
  char report_[8192]{};
  char message_[48]{};
};
