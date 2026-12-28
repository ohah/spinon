#include <cassert>
#include <cstring>
#include <cstdlib>
#include <iostream>
#include "app.h"

static const char *first, *next;
static int refreshed, rendered, reads, releases, refreshes, submissions, calls;
static std::string code;
static int attempts, initialStatus, finalStatus, comparisons;
static bool same;
extern "C" {
SpinonRuntimeGpuHost *spinon_runtime_gpu_host_new_app(const uint8_t *, size_t, char *, size_t) {
  return reinterpret_cast<SpinonRuntimeGpuHost *>(&reads);
}
void spinon_runtime_gpu_host_free(SpinonRuntimeGpuHost *) {}
int32_t spinon_runtime_gpu_host_eval(SpinonRuntimeGpuHost *, const char *source, uint64_t, char *, size_t) {
  calls++;
  code = source;
  return 0;
}
char *spinon_runtime_gpu_host_touch_controls(SpinonRuntimeGpuHost *, uint64_t revision) {
  assert(revision == 17);
  assert(reads < 2);
  const char *value = reads++ == 0 ? first : next;
  return value ? strdup(value) : nullptr;
}
void spinon_runtime_gpu_controls_free(char *controls) {
  releases++;
  free(controls);
}
int32_t spinon_runtime_gpu_host_refresh_document(SpinonRuntimeGpuHost *, uint64_t, char *, size_t) {
  refreshes++;
  return refreshed;
}
int32_t spinon_runtime_gpu_host_sync_viewport(SpinonRuntimeGpuHost *, uint64_t, char *, size_t) {
  return 0;
}
int32_t spinon_runtime_gpu_host_reserve_surface_frame(SpinonRuntimeGpuHost *, SpinonSurfaceFrame *f) {
  *f = {3, 17};
  return 0;
}
int32_t spinon_runtime_gpu_host_reserve_scroll_frame(SpinonRuntimeGpuHost *, SpinonSurfaceFrame *) {
  std::abort();
}
int32_t spinon_runtime_gpu_host_draw_reserved(SpinonRuntimeGpuHost *, SpinonSurfaceFrame f, char *, size_t) {
  assert(f.surface_generation == 3 && f.frame_id == 17);
  submissions++;
  return rendered;
}
int32_t spinon_runtime_gpu_host_tap(SpinonRuntimeGpuHost *, float x, float y, uint64_t, char *, size_t) {
  assert(x == 12 && y == 45 && attempts < 2);
  return attempts++ == 0 ? initialStatus : finalStatus;
}
int32_t spinon_runtime_gpu_host_same_button(SpinonRuntimeGpuHost *, uint64_t from, uint64_t to, float x, float y) {
  assert(from == 5 && to == 6 && x == 12 && y == 45);
  assert(submissions == 1 && attempts == 1);
  comparisons++;
  return same;
}
}

static void check(const char *old, int refresh, int draw, const char *current, const char *expected) {
  AppHost host(nullptr);
  host.mounted = true;
  first = old;
  refreshed = refresh;
  rendered = draw;
  next = current;
  reads = releases = refreshes = submissions = 0;
  assert(host.controls(17) == expected);
  assert(reads == (!old && refresh == 1 && !draw ? 2 : 1));
  assert(refreshes == (old ? 0 : 1));
  assert(submissions == (!old && refresh == 1 ? 1 : 0));
  assert(releases == (strlen(expected) ? 1 : 0));
}

static void tapCases() {
  AppHost host(nullptr);
  host.mounted = true;
  const auto tap = [&](int firstStatus, int secondStatus, bool touch, bool continuous) {
    attempts = comparisons = refreshes = submissions = 0;
    same = continuous;
    initialStatus = firstStatus;
    finalStatus = secondStatus;
    return host.tap(12, 45, 5, 6, touch);
  };
  refreshed = 1;
  rendered = 0;
  assert(tap(0, 0, true, true));
  assert(attempts == 1 && comparisons == 0 && refreshes == 0 && submissions == 1);
  for (int error : {-1, -4, -5, -8, -10, -11, -12}) {
    assert(!tap(error, 0, true, true));
    assert(attempts == 1 && comparisons == 0 && refreshes == 0 && submissions == 0);
  }
  assert(tap(-13, 0, true, true));
  assert(attempts == 2 && comparisons == 1 && refreshes == 1 && submissions == 2);
  assert(tap(-13, 0, true, false));
  assert(attempts == 1 && comparisons == 1 && submissions == 1);
  assert(tap(-13, 0, false, true));
  assert(attempts == 1 && comparisons == 0 && submissions == 1);
  assert(!tap(-13, -4, true, true));
  assert(attempts == 2 && refreshes == 1 && submissions == 1);
  assert(tap(-13, -13, true, true));
  assert(attempts == 2 && refreshes == 2 && submissions == 2);
  rendered = -11;
  assert(!tap(-13, 0, true, true));
  assert(attempts == 1 && comparisons == 0 && submissions == 1);
}

int main() {
  tapCases();
  check("[]", 1, 0, "[22]", "[]");
  check(nullptr, 1, 0, "[22]", "[22]");
  check(nullptr, 1, 0, "[]", "[]");
  check(nullptr, 1, 0, nullptr, "");
  check(nullptr, 0, 0, "[22]", "");
  check(nullptr, -1, 0, "[22]", "");
  check(nullptr, 1, -1, "[22]", "");

  AppHost host(nullptr);
  assert(host.sendPlatform() == 0);
  host.setPlatform(true, 62, 0, 34, 0, 0);
  assert(host.sendPlatform() == 1);
  host.setPlatform(true, 62, 0, 34, 0, 0);
  assert(host.sendPlatform() == 0);
  host.setPlatform(true, 62, 0, 34, 0, 335.125);
  assert(host.sendPlatform() == 1);
  host.setPlatform(true, 62, 0, -1, 0, 0);
  assert(host.sendPlatform() == 0);
  host.setPlatform(false, 0, 0, NAN, 0, 0);
  assert(host.sendPlatform() == 0);
  assert(calls == 2 && code.find("[1,'ios',true,62000,0,34000,0,335125]") != std::string::npos);
  std::cout << "탭 전달 경계 14건, 컨트롤 조회 7건과 화면 상태 보존 확인\n";
}
