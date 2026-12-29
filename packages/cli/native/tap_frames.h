#pragma once
#if !defined(SPINON_CLI_PREVIEW) || !defined(SPINON_CLI_FRAME_PROBE)
#error "개발용 단일 문서의 제출 대조에서만 사용합니다"
#endif
#include "preview_trace.h"
#include <cstdio>
#include <string>

namespace spinon_preview {
// 앱의 렌더 큐에서만 사용한다. 첫 16회와 초과 표지만 보관하고 앱 문자열은 기록하지 않는다.
class TapFrames {
 public:
  struct Input {
    SpinonTapSelection choice{};
    uint64_t from = 0;
    uint64_t to = 0;
  };

  void submitted(SpinonSurfaceFrame frame, const Input *tap) {
    if (closed_) return;
    if (count_ == 16) {
      closed_ = true;
    } else {
      if (count_++) rows_ += ',';
      rows_ += '[' + std::to_string(frame.surface_generation) + ',' + std::to_string(frame.frame_id);
      if (tap) {
        const auto &s = tap->choice;
        for (uint64_t value : {tap->from, tap->to, s.sequence, s.generation, s.document, s.render, s.node}) {
          rows_ += ',' + std::to_string(value);
        }
      }
      rows_ += ']';
    }
    const auto path = TracePath() + ".frames";
    const auto tmp = path + ".tmp";
    if (FILE *file = std::fopen(tmp.c_str(), "w")) {
      const int n = std::fprintf(file, "[%d,%s,[%s]]", getpid(), closed_ ? "true" : "false", rows_.c_str());
      const int error = std::fclose(file);
      if (n > 0 && n <= 4096 && !error && std::rename(tmp.c_str(), path.c_str()) == 0) return;
      std::remove(tmp.c_str());
    }
    closed_ = true;
    std::remove(path.c_str());
  }

 private:
  std::string rows_;
  unsigned count_ = 0;
  bool closed_ = false;
};
}  // namespace spinon_preview
