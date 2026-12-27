#include <initializer_list>
#include "momentum.h"
#include <cassert>
#include <limits>

using spinon_scroll::momentum;

int main() {
  for (const double velocity : {4500., -4500., 120., -120.}) {
    for (const int hz : {30, 60, 90, 120}) {
      int total = 0;
      bool stopped = false;
      for (int frame = 0; frame < hz * 4; ++frame) {
        auto step = momentum(velocity, frame / double(hz), (frame + 1) / double(hz));
        assert(step.dy * velocity >= 0);
        total += step.dy;
        if (!step.more) {
          stopped = true;
          break;
        }
      }
      assert(stopped);
      assert(std::abs(total - std::round(velocity / 5.)) <= 1);
    }
  }
  for (auto bad : {momentum(5000., 0., .251), momentum(5000., .02, .01),
                   momentum(std::numeric_limits<double>::infinity(), 0., .016),
                   momentum(0., 0., .016)}) {
    assert(!bad.more && bad.dy == 0);
  }
}
