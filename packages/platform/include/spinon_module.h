#pragma once
#include <atomic>
#include <string>
#include <string_view>

namespace spinon_module {
// API 0.1.0. 뷰, JS 값과 포인터를 받지 않는 단일 작업 스레드용 인터페이스다.
struct Result {
  bool ok;
  std::string value;
};

// 구현은 호출이 끝날 때까지 인수만 빌린다. 긴 작업에서는 cancelled를 검사한다.
Result run(std::string_view method, std::string_view input, const std::atomic_bool &cancelled);
}
