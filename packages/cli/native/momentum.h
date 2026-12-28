#pragma once
#include <cmath>

namespace spinon_scroll {
// iOS는 시작 신호에 이동량을 담지 않을 수 있다. 첫 좌표를 보관하고 방향이 생기면 한 번만 고른다.
class Gesture {
 public:
  enum class Step { Ignore, Pick, Move };
  Step advance(bool start, float x, float y, int dx, int dy) {
    if (start) {
      originX = x;
      originY = y;
      phase = Phase::Waiting;
    }
    if (phase == Phase::Stopped || (!dx && !dy)) return Step::Ignore;
    if (active()) return Step::Move;
    phase = Phase::Moving;
    return Step::Pick;
  }

  bool active() const { return phase == Phase::Moving; }
  void stop() { phase = Phase::Stopped; }
  float x() const { return originX; }
  float y() const { return originY; }

 private:
  enum class Phase { Stopped, Waiting, Moving };
  Phase phase = Phase::Stopped;
  float originX = 0, originY = 0;
};

// 프레임별 반올림 오차가 쌓이지 않도록 손을 뗀 시각부터의 거리를 계산한다.
// 속도는 물리 픽셀/초다. 긴 일시 정지 뒤 남은 거리를 한꺼번에 적용하지 않는다.
struct Step {
  int dy;
  bool more;
};

inline Step momentum(double velocity, double from, double to) {
  if (!std::isfinite(velocity) || std::abs(velocity) > 100000 ||
      !std::isfinite(from) || !std::isfinite(to) || from < 0 || to < from || to - from > .25)
    return {0, false};
  constexpr double decay = 5.;
  auto position = [velocity](double t) {
    return static_cast<int>(std::lround(velocity * -std::expm1(-decay * t) / decay));
  };
  return {position(to) - position(from), std::abs(velocity) * std::exp(-decay * to) > 6.};
}
}
