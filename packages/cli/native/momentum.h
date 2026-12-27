#pragma once
#include <cmath>

namespace spinon_scroll {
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
