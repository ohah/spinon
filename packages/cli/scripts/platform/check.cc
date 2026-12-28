#include <cassert>
#include <cstring>
#include <cstdlib>
#include <iostream>
#include "app.h"

static const char *first, *next;
static int refreshed, rendered, reads, releases, refreshes, submissions, calls;
static std::string code;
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
char *spinon_runtime_gpu_host_controls(SpinonRuntimeGpuHost *) {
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
int32_t spinon_runtime_gpu_host_draw(SpinonRuntimeGpuHost *, char *, size_t) {
  submissions++;
  return rendered;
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
  assert(host.controls() == expected);
  assert(reads == (!old && refresh == 1 && !draw ? 2 : 1));
  assert(refreshes == (old ? 0 : 1));
  assert(submissions == (!old && refresh == 1 ? 1 : 0));
  assert(releases == (strlen(expected) ? 1 : 0));
}

int main() {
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
  std::cout << "컨트롤 조회 7건과 화면 상태 보존 확인\n";
}
