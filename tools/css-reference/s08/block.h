#pragma once
#include <cstdio>
#include <string>
#include "spinon_ffi.h"

// 한 앱 실행에 하나의 배율만 사용한다. OS 고유 배율은 표면 크기 계산에 쓰지 않는다.
struct Block {
  char buf[65536]{};
  SpinonRuntimeGpuHost *host = spinon_runtime_gpu_host_s08_new(buf, sizeof(buf));
  std::string trace;
  ~Block() { if (host) spinon_runtime_gpu_host_free(host); }
  bool record(const char *step, int code) {
    trace += std::string(step) + " " + std::to_string(code) + " " + buf + "\n";
    return code == 0;
  }
  bool render(int scale) {
    trace += "scale " + std::to_string(scale) + "\n";
    unsigned long long previous = 0, env = 0;
    if (!record("initial", spinon_runtime_gpu_host_set_environment(
            host, 320, 240, 3 - scale, 0, 15000, buf, sizeof(buf)))) return false;
    if (sscanf(buf, "environment_revision=%llu", &previous) != 1) return false;
    if (!record("eval", spinon_runtime_gpu_host_eval_block_paint_fixture(
            host, 15000, buf, sizeof(buf)))) return false;
    if (!record("environment", spinon_runtime_gpu_host_set_environment(
            host, 320, 240, scale, 0, 15000, buf, sizeof(buf)))) return false;
    if (sscanf(buf, "environment_revision=%llu", &env) != 1 || env != previous + 1) return false;
    auto observe = [&](const char *name, uint64_t expected) {
      int status = spinon_runtime_gpu_host_s08_observe(host, expected, buf, sizeof(buf));
      record(name, status);
      return status;
    };
    if (observe("pending", env) != -12) return false;
#ifdef __APPLE__
    uint32_t points[] = {10,5,10,20,10,40,10,60,150,60,10,75};
    for (auto &v : points) v = v * scale + scale / 2;
    if (!record("request", spinon_runtime_gpu_host_request_c12_4_surface_pixels_for_test(
            host, points, 6, buf, sizeof(buf)))) return false;
#endif
    if (!record("draw", spinon_runtime_gpu_host_draw(host, buf, sizeof(buf)))) return false;
    return observe("stale", previous) == -12 && observe("result", env) == 0;
  }
};
