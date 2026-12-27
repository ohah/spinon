#include "spinon_v8.h"
#include <v8.h>
#include <cstdio>
#include <fstream>
#include <iterator>
#include <memory>
#include <string>

namespace {
void Receive(void *, const char *line) {
  std::puts(line);
}
}  // namespace

// 파일 경계마다 같은 Isolate로 다시 진입해 직전 평가의 반응을 관찰한다.
int main(int argc, char **argv) {
  if (argc < 2) return 2;
  std::unique_ptr<SpinonV8Runtime, decltype(&spinon_v8_runtime_free)> runtime(
      spinon_v8_runtime_new(nullptr, Receive, nullptr, nullptr, nullptr, nullptr,
                            nullptr),
      spinon_v8_runtime_free);
  if (!runtime) return 3;
  std::printf("{\"v8\":\"%s\"}\n", v8::V8::GetVersion());
  for (int i = 1; i < argc; i++) {
    std::ifstream file(argv[i], std::ios::binary);
    if (!file) return 4;
    std::string code((std::istreambuf_iterator<char>(file)), {});
    if (file.bad() || code.empty() || code.find('\0') != std::string::npos)
      return 5;
    if (spinon_v8_runtime_eval(runtime.get(), code.c_str()) != 0) {
      std::fprintf(stderr, "%s\n", spinon_v8_runtime_last_error(runtime.get()));
      return 6;
    }
  }
}
