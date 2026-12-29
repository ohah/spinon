#include "../../native/ios_taps.h"
#include <cassert>

int main() {
  SpinonPendingTaps q;
  assert(q.empty());
  assert(!q.push(1, 2, 0, 1));
  // 한 탭의 완료 처리 중 세 건이 끝나고 네 번째 접촉이 진행 중이다.
  for (unsigned i = 1; i <= 3; ++i)
    assert(q.push(10 * i, 20 * i, 7, 1 + i * 0.0625));
  assert(!q.push(40, 80, 7, 1.25));
  assert(!q.take(8, 1.25, true));
  for (unsigned i = 1; i <= 3; ++i) {
    auto p = q.take(7 + i, 1.5, false);
    assert(p && p->x == 10 * i && p->y == 20 * i && p->revision == 7);
  }
  assert(!q.take(11, 1.5, false));

  // 각각 끝난 시각으로부터 500ms까지 유효하다.
  assert(q.push(1, 2, 8, 2));
  assert(q.push(3, 4, 9, 2.25));
  auto p = q.take(10, 2.75, false);
  assert(p && p->x == 3 && p->revision == 9 && q.empty());
  assert(q.push(0, 0, 9, 3));
  assert(!q.take(9, 3.1, false));
  assert(q.push(0, 0, 10, 4));
  assert(!q.take(9, 4.1, false));
  for (int i = 0; i < 3; ++i) assert(q.push(i, 2, 9, 5));
  assert(q.push(12, 34, 10, 5.51));
  assert(!q.take(0, 5.52, false));
  auto fresh = q.take(11, 5.52, false);
  assert(fresh && fresh->x == 12);
  assert(q.empty());
  assert(q.push(1, 2, 9, 7));
  q.clear();
  assert(!q.take(10, 7.01, false) && q.empty());
  const auto done = q.counters();
  assert(done.depth == 0 && done.peak == 3);
  assert(done.queued == 12 && done.full == 1 && done.unavailable == 1);
  assert(done.expired == 4 && done.taken == 5 && done.stale == 2 && done.cleared == 1);
  assert(done.queued == done.expired + done.stale + done.taken + done.cleared + done.depth);

  SpinonPendingTaps current;
  current.recordAttempt();
  current.recordDirect();
  current.recordAttempt();
  assert(current.push(1, 2, 1, 0));
  current.recordAttempt();
  current.recordUnavailable();
  const auto waiting = current.counters();
  assert(waiting.depth == 1 && waiting.peak == 1 && waiting.attempts == 3);
  assert(waiting.attempts == waiting.direct + waiting.unavailable + waiting.full + waiting.queued);
  assert(!current.take(2, .6, true));
  assert(current.counters().depth == 1);
  assert(!current.take(2, .6, false));
  assert(current.counters().depth == 0 && current.counters().expired == 1);
  assert(waiting.depth == 1 && waiting.expired == 0);
}
