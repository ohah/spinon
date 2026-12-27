#pragma once

#include "spinon_ffi.h"
#include "renderer.inc"
#include <string>

// render 큐에서만 접근한다. 표면이 바뀌어도 같은 세션을 유지한다.
struct AppHost {
  static constexpr uint64_t timeout = 5000;
  char report[16384] = {};
  SpinonRuntimeGpuHost *host = spinon_runtime_gpu_host_new_app(
      reinterpret_cast<const uint8_t *>(kShell), sizeof(kShell) - 1, report, sizeof(report));
  bool mounted = false;

  AppHost() = default;
  AppHost(const AppHost &) = delete;
  AppHost &operator=(const AppHost &) = delete;
  ~AppHost() {
    if (host) spinon_runtime_gpu_host_free(host);
  }

  bool layout(int width, int height, float scale, bool dark) {
    // 루트 HTML 경로가 기기 배율과 viewport 메타를 적용하므로 입력은 물리 픽셀이다.
    if (!host || spinon_runtime_gpu_host_set_environment(host, width, height,
                                                         scale, dark, timeout, report, sizeof(report))) return false;
    if (!mounted) {
      if (spinon_runtime_gpu_host_eval(host, kRenderer, timeout, report, sizeof(report))) return false;
      mounted = true;
    }
    return draw();
  }

  bool tap(float x, float y) {
    return mounted && !spinon_runtime_gpu_host_tap(host, x, y, timeout, report, sizeof(report)) && draw();
  }

  std::string controls() {
    char *json = spinon_runtime_gpu_host_controls(host);
    if (!json) return {};
    std::string result(json);
    spinon_runtime_gpu_controls_free(json);
    return result;
  }

  bool edit(uint64_t node, const uint16_t *value, size_t length) {
    static constexpr uint16_t empty = 0;
    return mounted && !spinon_runtime_gpu_host_edit_text(host, node, length ? value : &empty, length,
                                                         timeout, report, sizeof(report)) && draw();
  }

  SpinonScroll scroll{};
  bool drag(float x, float y, int dx, int dy, bool start) {
    if (!mounted) return false;
    if (start && spinon_runtime_gpu_host_scroll_target_at(host, x, y, dx, dy, &scroll)) return false;
    return !spinon_runtime_gpu_host_scroll_by(host, scroll.target, dx, dy, &scroll) && draw();
  }

  bool draw() {
    return spinon_runtime_gpu_host_draw(host, report, sizeof(report)) == 0;
  }
};
