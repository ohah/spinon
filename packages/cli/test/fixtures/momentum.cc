#include <initializer_list>
#include "momentum.h"
#include <cassert>
#include <limits>

using spinon_scroll::momentum;

int main() {
  using Gesture = spinon_scroll::Gesture;
  using Step = Gesture::Step;
  Gesture gesture;
  assert(gesture.advance(false, 1, 2, 0, 9) == Step::Ignore);
  for (int zeros : {0, 1, 10}) {
    for (int i = 0; i < zeros; ++i) {
      assert(gesture.advance(i == 0, 555 + i, 1157 + i, 0, 0) == Step::Ignore);
      assert(!gesture.active());
    }
    assert(gesture.advance(zeros == 0, zeros ? 1 : 555, zeros ? 2 : 1157, 0, 24) == Step::Pick);
    assert(gesture.active() && gesture.x() == 555 && gesture.y() == 1157);
    assert(gesture.advance(false, 0, 0, 0, 0) == Step::Ignore);
    assert(gesture.advance(false, 0, 0, -1, -20) == Step::Move);
    gesture.stop();
    assert(!gesture.active() && gesture.advance(false, 0, 0, 0, -1) == Step::Ignore);
  }
  assert(gesture.advance(true, 7, 8, 0, 0) == Step::Ignore);
  gesture.stop();
  assert(gesture.advance(false, 7, 8, 1, 0) == Step::Ignore);
  assert(gesture.advance(true, 30, 40, -1, 0) == Step::Pick);
  assert(gesture.advance(true, 0, 0, 0, -1) == Step::Pick);
  assert(gesture.x() == 0 && gesture.y() == 0);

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
