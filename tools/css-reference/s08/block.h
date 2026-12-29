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
  bool setFont(std::string name) {
    auto *input = name.empty() ? nullptr : reinterpret_cast<const uint8_t *>(name.data());
    int code = spinon_runtime_gpu_host_set_standard_font(host, input, name.size());
    trace += "font " + std::to_string(code) + " " + (input ? name : "reset") + "\n";
    // 호출한 뒤 원본을 바꿔도 호스트가 복사한 이름은 보존돼야 한다.
    for (auto &c : name) c = 'X';
    return code == 0;
  }

  bool invalidFonts() {
    uint8_t data[65]{'A', 0, 0xff};
    const auto set = spinon_runtime_gpu_host_set_standard_font;
    if (set(nullptr, data, 1) != -1 || set(host, nullptr, 1) != -1 ||
        set(host, data, 0) != -1 || set(host, data, 2) != -1 ||
        set(host, data + 2, 1) != -1) return false;
    for (auto &v : data) v = 'B';
    if (set(host, data, sizeof(data)) != -1) return false;
    trace += "invalid 0 6\n";
    return true;
  }

  bool render(int scale, int fontCase) {
    if (fontCase < 0 || fontCase > 3) return false;
    if (fontCase == 3 && !setFont("Helvetica")) return false;
    trace += "scale " + std::to_string(scale) + "\n";
    unsigned long long previous = 0, env = 0;
    if (!record("initial", spinon_runtime_gpu_host_set_environment(
            host, 320, 240, fontCase ? scale : 3 - scale, 0, 15000, buf, sizeof(buf)))) return false;
    if (sscanf(buf, "environment_revision=%llu", &previous) != 1) return false;
    if (!record("eval", spinon_runtime_gpu_host_eval_block_paint_fixture(
            host, 15000, buf, sizeof(buf)))) return false;
    if (fontCase) {
      std::string name = fontCase == 1 ? "Apple SD Gothic Neo" : fontCase == 2 ? "Georgia" : "";
      if (!setFont(name) || !invalidFonts()) return false;
    }
    if (!record("environment", spinon_runtime_gpu_host_set_environment(
            host, 320, 240, scale, 0, 15000, buf, sizeof(buf)))) return false;
    if (sscanf(buf, "environment_revision=%llu", &env) != 1 || env != previous + 1) return false;
    if (fontCase) {
      unsigned long long repeated = 0;
      if (!record("repeat", spinon_runtime_gpu_host_set_environment(
              host, 320, 240, scale, 0, 15000, buf, sizeof(buf))) ||
          sscanf(buf, "environment_revision=%llu", &repeated) != 1 || repeated != env) return false;
    }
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
