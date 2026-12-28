#pragma once
#include "../block.h"

struct Life : Block {
  SpinonSurfaceFrame previous{};
  int scale = 0;
  bool begin(int value) {
    scale = value;
    trace += "scale " + std::to_string(value) + "\n";
    return record("host", host ? 0 : -1);
  }

  bool reserve(const char *name, SpinonSurfaceFrame &frame, int expected = 0) {
    int result = spinon_runtime_gpu_host_reserve_surface_frame(host, &frame);
    trace += std::string(name) + " " + std::to_string(result) + " "
          + std::to_string(frame.surface_generation) + " " + std::to_string(frame.frame_id) + "\n";
    return result == expected;
  }

  bool submit(const char *name, SpinonSurfaceFrame frame, int expected) {
    int result = spinon_runtime_gpu_host_draw_reserved(host, frame, buf, sizeof(buf));
    record(name, result);
    return result == expected;
  }

  // iOS는 메인 스레드, Android는 렌더 작업자에서 표면 크기를 검사한다.
  bool invalidSize() {
    const int result = spinon_runtime_gpu_host_resize(host, 0, 240 * scale, buf, sizeof(buf));
    record("invalidSize", result);
    return result == -1;
  }

  // 복귀 시 세대 2에 남긴 예약을 같은 크기의 표면 재구성으로도 무효화한다.
  bool reconfigure() {
    SpinonSurfaceFrame resized{},none{};
    if (!reserve("beforeResize",resized) || !submit("previous",previous,-12)) return false;
#ifdef __APPLE__
    __block int code = -1;
    dispatch_sync(dispatch_get_main_queue(), ^{
      code = spinon_runtime_gpu_host_resize(host,320*scale,240*scale,buf,sizeof(buf));
    });
#else
    const int code = spinon_runtime_gpu_host_resize(host,320*scale,240*scale,buf,sizeof(buf));
#endif
    if (!record("resize",code) || !submit("resized",resized,-12) || !reserve("invalidated",none,-12)) return false;
    return record("republish",spinon_runtime_gpu_host_set_environment(
            host,320,240,scale,0,15000,buf,sizeof(buf)));
  }

  bool present() {
    const bool resumed = previous.frame_id != 0;
    SpinonSurfaceFrame prior{1,1};
    if (resumed && (!reserve("unpublished",prior,-12) || prior.frame_id || prior.surface_generation)) return false;
    if (!record("environment",spinon_runtime_gpu_host_set_environment(
            host,320,240,scale,0,15000,buf,sizeof(buf)))) return false;
    if (!resumed && !record("eval",spinon_runtime_gpu_host_eval_block_paint_fixture(
            host,15000,buf,sizeof(buf)))) return false;
    if (resumed && !reconfigure()) return false;
    SpinonSurfaceFrame replaced{},current{};
    if (!reserve("replaced",replaced) || !reserve("current",current)) return false;
    if (resumed && !submit("delayed",previous,-12)) return false;
    if (!submit("superseded",replaced,-12)) return false;
#ifdef __APPLE__
    uint32_t points[] = {10,5,10,20,10,40,10,60,150,60,10,75};
    for (auto &v : points) v = v * scale + scale / 2;
    if (!record("request",spinon_runtime_gpu_host_request_c12_4_surface_pixels_for_test(
            host,points,6,buf,sizeof(buf)))) return false;
#endif
    if (!submit("draw",current,0) || !submit("duplicate",current,-12)) return false;
    if (!record("result",spinon_runtime_gpu_host_s08_observe(host,0,buf,sizeof(buf)))) return false;
    if (!resumed && !reserve("held",previous)) return false;
    trace += "ok\n";
    return true;
  }

  bool detach() {
    SpinonSurfaceFrame none{1,1};
    return record("detach",spinon_runtime_gpu_host_destroy_renderer(host,buf,sizeof(buf))) &&
      reserve("detached",none,-11) && !none.frame_id && !none.surface_generation;
  }
};
