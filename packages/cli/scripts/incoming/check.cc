#include <cassert>
#include <iostream>
#include "app.h"

// 평가 직전의 정확한 인수를 가져온다. 실제 앱 실행은 check-incoming.mjs에서 검증한다.
static std::string last;
extern "C" SpinonRuntimeGpuHost *spinon_runtime_gpu_host_new_app(
    const uint8_t *, size_t, char *, size_t) { return nullptr; }
extern "C" void spinon_runtime_gpu_host_free(SpinonRuntimeGpuHost *) {}
extern "C" int32_t spinon_runtime_gpu_host_eval(SpinonRuntimeGpuHost *, const char *code,
                                                uint64_t, char *, size_t) {
  assert(last.empty());
  last = code;
  return 0;
}
int main() {
  for (const char *invalid : {"https://app/feed", "spinon-feed://app.evil/feed",
        "spinon-feed://app@evil/feed", "spinon-feed://app:12/feed", "spinon-feed://app",
        "spinon-feed://app?x=/feed", "spinon-feed://app/\n", "spinon-feed://app/가",
        "spinon-feed://app/a b", "spinon-feed://other/feed"}) {
    assert(AppHost::internalPath(invalid).empty());
  }
  std::string url = "spinon-feed://app/";
  url.resize(2048, 'x');
  assert(!AppHost::internalPath(url).empty());
  assert(AppHost::internalPath(url+"x").empty());
  AppHost host(nullptr);
  host.pendingRoute = AppHost::internalPath("spinon-feed://app/feed?q=');throw('data");
  host.initialRoute = true;
  assert(host.applyRoute() && host.applyRoute());
  assert(last.find("throw")==std::string::npos);
  std::cout << last;
}
