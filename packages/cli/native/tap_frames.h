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

  // 재검사를 통과하지 못하면 새 제출이 없다. 그때까지 제출한 수를 함께 남긴다.
  void rejected(uint64_t from, uint64_t to, int reason) {
    if (closed_) return;
    if (rejections_ == 8) {
      closed_ = true;
    } else {
      if (rejections_++) rejected_ += ',';
      rejected_ += '[' + std::to_string(count_) + ',' + std::to_string(from) + ',' +
                   std::to_string(to) + ',' + std::to_string(reason) + ']';
    }
    save();
  }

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
    save();
  }

 private:
  void save() {
    const auto path = TracePath() + ".frames";
    const auto tmp = path + ".tmp";
    if (FILE *file = std::fopen(tmp.c_str(), "w")) {
      const std::string extra = rejected_.empty() ? "" : ",[" + rejected_ + "]";
      const int n = std::fprintf(file, "[%d,%s,[%s]%s]", getpid(), closed_ ? "true" : "false",
                                 rows_.c_str(), extra.c_str());
      const int error = std::fclose(file);
      if (n > 0 && n <= 4096 && !error && std::rename(tmp.c_str(), path.c_str()) == 0) return;
      std::remove(tmp.c_str());
    }
    closed_ = true;
    std::remove(path.c_str());
  }

  std::string rows_, rejected_;
  unsigned rejections_ = 0;
  unsigned count_ = 0;
  bool closed_ = false;
};
}  // namespace spinon_preview
