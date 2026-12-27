#pragma once
#include "spinon_ffi.h"
#include "renderer.inc"
#include <cstdio>
#include <cstdlib>
#include <memory>
#include <string>
#include <unistd.h>

// 한 직렬 작업자만 접근한다. 앱이 직접 화면을 확인하지 않는다.
// 별도 검사기가 최종 OS 화면을 읽은 뒤 원자적으로 교체한 파일만 소비한다.
#ifdef SPINON_CLI_PREVIEW
#include "preview_trace.h"
static SpinonS05Counter *StartDev(const std::string& dir, const char *source) {
  spinon_preview::TracePath(dir);
  const std::string marked = std::string(spinon_preview::kStart) + source;
  return spinon_s05_counter_new(marked.c_str());
}

// 개발 모드에서만 앱 전용 디렉터리에 CLI가 원자적으로 놓은 JS를 읽는다.
static SpinonS05Counter *OpenPreview(const std::string& dir) {
  auto path = dir + "/preview.js";
  FILE *stream = std::fopen(path.c_str(), "rb");
  if (!stream) return StartDev(dir, kRenderer);
  std::string source;
  char block[16384];
  while (size_t count = std::fread(block, 1, sizeof(block), stream)) {
    source.append(block, count);
    if (source.size() > 8 * 1024 * 1024) break;
  }
  bool valid = std::feof(stream) && !std::ferror(stream) && !source.empty() &&
               source.size() <= 8 * 1024 * 1024 && source.find('\0') == std::string::npos;
  std::fclose(stream);
  return valid ? StartDev(dir, source.c_str()) : nullptr;
}
#endif

class CounterHost {
 public:
  explicit CounterHost(const std::string& dir)
      : trace_(dir + "/trace.txt"), proof_(dir + "/proof"),
#ifdef SPINON_CLI_PREVIEW
        state_(OpenPreview(dir), spinon_s05_counter_free) {}
#else
        state_(spinon_s05_counter_new(kRenderer), spinon_s05_counter_free) {}
#endif

  bool Surface(int width, int height) {
    int rc = spinon_s05_counter_surface(state_.get(), width, height, &frame_);
    Log("surface %d", rc);
    return Submitted(rc);
  }

  bool CheckProof() {
    FILE *file = std::fopen(proof_.c_str(), "r");
    if (!file) return false;
    unsigned long long surface = 0, id = 0;
    char extra;
    int fields = std::fscanf(file, "%llu %llu %c", &surface, &id, &extra);
    std::fclose(file);
    if (std::remove(proof_.c_str()) != 0) std::abort();
    int rc = fields == 2 ? spinon_s05_counter_confirm(state_.get(), surface, id) : -1;
    Log("confirm %d %llu %llu", rc, surface, id);
    return rc == 0;
  }

  bool Activate(uint64_t id) {
    Log("activate %llu", static_cast<unsigned long long>(id));
    if (frame_.frame != id) return false;
    Press(id);
    return Tap(id, frame_.x + frame_.w / 2.f, frame_.y + frame_.h / 2.f);
  }

  void Press(uint64_t frame) {
    int rc = spinon_s05_counter_press(state_.get(), frame);
    Log("press %d %llu", rc, static_cast<unsigned long long>(frame));
  }

  bool Tap(uint64_t frame, float x, float y) {
    int rc = spinon_s05_counter_tap(state_.get(), frame, x, y, &frame_);
    Log("tap %d %llu %.2f %.2f", rc, static_cast<unsigned long long>(frame), x, y);
    return Submitted(rc);
  }

  void Pause() { Log("%s", "pause"); }
  SpinonS05Frame frame() const { return frame_; }

 private:
  template<typename... T>
  void Log(const char *format, T... args) {
    FILE *stream = std::fopen(trace_.c_str(), "a");
    if (!stream) std::abort();
    std::fprintf(stream, "%d ", getpid());
    std::fprintf(stream, format, args...);
    std::fputc('\n', stream);
    if (std::fclose(stream)) std::abort();
  }

  bool Submitted(int rc) {
    if (rc != 0) return false;
    const auto& f = frame_;
    Log("frame %llu %llu %llu %llu %llu %llu %u %u %u",
        static_cast<unsigned long long>(f.surface), static_cast<unsigned long long>(f.frame),
        static_cast<unsigned long long>(f.document), static_cast<unsigned long long>(f.render),
        static_cast<unsigned long long>(f.node), static_cast<unsigned long long>(f.sequence),
        f.value, f.width, f.height);
    return true;
  }

  std::string trace_, proof_;
  std::unique_ptr<SpinonS05Counter, decltype(&spinon_s05_counter_free)> state_;
  SpinonS05Frame frame_{};
};
