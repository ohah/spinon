#include "spinon_module.h"
#include <chrono>
#include <thread>

spinon_module::Result spinon_module::run(std::string_view method, std::string_view input,
                                         const std::atomic_bool &cancelled) {
  if (method == "fail") return {false, "노출하지 않는 내부 오류"};
  if (method == "limit") return {true, std::string(65537, 'x')};
  if (method == "invalid") return {true, std::string(1, static_cast<char>(255))};
  if (method == "wait" || method == "pause") {
    for (unsigned i = 0; i < 400; ++i) {
      if (cancelled.load()) return {false, {}};
      std::this_thread::sleep_for(std::chrono::milliseconds(10));
    }
    return {true, "재개"};
  }
#ifdef __ANDROID__
  const char *prefix = "android ";
#else
  const char *prefix = "ios ";
#endif
  if (method == "format") return {true, prefix + std::string(input)};
  return {false, {}};
}
