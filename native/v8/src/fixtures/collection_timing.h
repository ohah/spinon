#pragma once
#if !defined(SPINON_ENABLE_S03_DOM_GC_FIXTURE) || !SPINON_ENABLE_S03_DOM_GC_FIXTURE
#error "검사 비용 측정은 S03 전용 빌드에서만 사용할 수 있습니다"
#endif

#include <atomic>
#include <cstdio>
#include <time.h>

namespace spinon_fixture {
inline std::atomic<bool> measure_scans{false};

// 기기의 메인 스레드가 아닌 현재 JS 소유 스레드의 카운터를 읽는다.
struct CollectionClock {
  static long long read(clockid_t id) {
    timespec t{};
    if (clock_gettime(id, &t) != 0) return -1;
    return t.tv_sec * 1000000000LL + t.tv_nsec;
  }
  static long long queued() {
#if defined(__ANDROID__)
    if (auto *file = std::fopen("/proc/thread-self/schedstat", "r")) {
      long long cpu = 0, wait = 0;
      const bool ok = std::fscanf(file, "%lld %lld", &cpu, &wait) == 2;
      std::fclose(file);
      if (ok) return wait;
    }
#endif
    return -1;
  }
  static long long delta(long long before, long long after) {
    return before < 0 || after < before ? -1 : after - before;
  }

  bool enabled = measure_scans.load();
  long long wait = 0, wall = 0, cpu = 0;
  CollectionClock() {
    if (!enabled) return;
    wait = queued();
    wall = read(CLOCK_MONOTONIC);
    cpu = read(CLOCK_THREAD_CPUTIME_ID);
  }
  ~CollectionClock() {
    if (!enabled) return;
    const auto used = delta(cpu, read(CLOCK_THREAD_CPUTIME_ID));
    const auto elapsed = delta(wall, read(CLOCK_MONOTONIC));
    const auto delay = delta(wait, queued());
    std::printf("scan_ns %lld %lld %lld\n", elapsed, used, delay);
  }
};
}  // namespace spinon_fixture
