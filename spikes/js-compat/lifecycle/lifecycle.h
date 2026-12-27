#include "spinon_ffi.h"
#include "scheduler.inc"
#include "frame-source.h"
#include "body-lifecycle.inc"
#include <chrono>
#include <cstring>
#include <thread>
#include <cstdio>
#include <cstdlib>
#include <memory>

// 초기화 이후 세션은 앱 프로세스 동안 유지된다. UI는 신호만 넣고
// 보고서·전환과 결과 검사는 단일 직렬 작업자가 담당한다.
class TimerLifecycle {
 public:
  const char *Step(bool active) {
    if (!session_) {
      if (!active) return "error-initial";
      session_.reset(spinon_runtime_session_new_with_animation_frames(report_, sizeof(report_)));
      if (!session_ || !Eval("globalThis.count=0; globalThis.cycle=0")) return "error-session";
      if (!Eval(kScheduler) || !Eval("if (liveScheduler.movedBack) throw Error('clock')"))
        return "error-clock";
      if (spinon_runtime_session_set_frame_epoch(session_.get(), 1) != 0)
        return "error-epoch";
      return "ready";
    }
    if (active == !paused_) return "error-duplicate";
    if (!active) {
      if (spinon_runtime_session_set_frame_epoch(session_.get(), 0) != 0 ||
          !Eval("globalThis.framesSeen=[];"
                "requestAnimationFrame(t=>{framesSeen.push(t);"
                "requestAnimationFrame(u=>framesSeen.push(u))});"))
        return "error-hold";
      if (spinon_runtime_session_set_timers_paused(session_.get(), 1) != 0 ||
          !Eval("setTimeout(()=>++count,0); globalThis.clearMe=setTimeout(()=>count+=100,0)") ||
          !Eval("globalThis.suspendedAt=performance.now();"
                "liveScheduler.trace.length=0; liveScheduler.start()") ||
          !Eval("if(count!==cycle || liveScheduler.trace.length) throw Error('early')")) return "error-pause";
      if (!Eval(kHoldBody) || !Eval(kBeforeResume)) return "error-hold-body";
      paused_ = true;
      return "held";
    }
    if (!Eval(kBeforeResume)) return "error-early-body";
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
    if (!Eval(kVerifyBody) || !Eval("if(!heldBody.verified) throw Error('body')"))
      return "error-resume-body";
    if (!Eval("if(framesSeen.length) throw Error('early-frame')") ||
        spinon_runtime_session_set_frame_epoch(session_.get(), cycles_ + 2) != 0 ||
        spinon_runtime_session_try_submit_frame(session_.get(), cycles_ + 1, UINT64_MAX, 0) != -1) return "error-generation";
    paused_ = false;
    std::snprintf(message_, sizeof(message_), "resumed-%u scheduler-ok body-ok", ++cycles_);
    return message_;
  }

  int Submit(uint64_t epoch, uint64_t id, uint64_t age_us) {
    return source_.Submit(epoch, id, age_us, [this](uint64_t e, uint64_t time, uint64_t age) {
      return spinon_runtime_session_try_submit_frame(session_.get(), e, time, age);
    });
  }

  bool Verify(int index) {
    const char *check = index == 1 ?
      "if(framesSeen.length!==1 || !(framesSeen[0]>=0 && framesSeen[0]<=performance.now()))"
      " throw Error('first')" :
      "if(framesSeen.length!==2 || !(framesSeen[1]>framesSeen[0] && framesSeen[1]<=performance.now()))"
      " throw Error('next')";
    return Eval(check) && !std::strstr(report_, "frame_failures=");
  }

 private:
  bool Eval(const char *source) {
    return spinon_runtime_session_eval_with_priority(session_.get(), source,
        SPINON_TASK_PRIORITY_BACKGROUND, report_, sizeof(report_)) == 0 &&
        !std::strstr(report_, "timer_failures=");
  }
  std::unique_ptr<SpinonRuntimeSession, decltype(&spinon_runtime_session_free)> session_{
      nullptr, spinon_runtime_session_free};
  DisplayFrameSource source_;
  bool paused_ = false;
  unsigned cycles_ = 0;
  char report_[8192]{};
  char message_[48]{};
};
