#pragma once
#include <cstdint>

// UI 스레드 전용이다. 같은 세대에 이미 전달한 화면 시각은 다시 제출하지 않는다.
// 반환값 1은 OS의 다음 신호를 기다리라는 호스트 내부 결과다.
class DisplayFrameSource {
 public:
  template <typename Send>
  int Submit(uint64_t epoch, uint64_t time, uint64_t age, Send send) {
    if (epoch != 0 && epoch == epoch_ && time != 0 && time <= time_) return 1;
    const int status = send(epoch,time,age);
    if (status == 0) {
      epoch_ = epoch;
      time_ = time;
    }
    return status;
  }

 private:
  uint64_t epoch_ = 0;
  uint64_t time_ = 0;
};
