#pragma once
#include <array>
#include <cstdint>
#include <optional>

// UIKit 메인 스레드에서만 쓴다. 화면을 처음 누른 시점의 좌표와 순번을 보존한다.
class SpinonPendingTaps {
 public:
  struct Tap {
    double x, y;
    uint64_t revision;
    double until;
  };

  void clear() { count_ = 0; }
  bool empty() const { return count_ == 0; }

  bool push(double x, double y, uint64_t revision, double now) {
    expire(now);
    if (!revision || count_ == taps_.size()) return false;
    taps_[count_++] = {x, y, revision, now + 0.5};
    return true;
  }

  // 뒤의 접촉이 탭인지 드래그인지 결정될 때까지 앞서 끝난 입력을 유지한다.
  std::optional<Tap> take(uint64_t shown, double now, bool touching) {
    if (touching || !shown) return std::nullopt;
    expire(now);
    while (!empty()) {
      Tap tap = pop();
      if (tap.revision < shown) return tap;
    }
    return std::nullopt;
  }

 private:
  std::array<Tap, 3> taps_{};
  unsigned count_ = 0;

  Tap pop() {
    Tap tap = taps_[0];
    --count_;
    for (unsigned i = 0; i < count_; ++i) taps_[i] = taps_[i + 1];
    return tap;
  }

  void expire(double now) {
    while (!empty() && taps_[0].until < now) pop();
  }
};
