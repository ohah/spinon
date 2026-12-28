#pragma once
#ifndef SPINON_CLI_PREVIEW
#error "문서 앱 개발 빌드에서만 사용합니다"
#endif
#include "preview_trace.h"
#include <atomic>
#include <cerrno>
#include <cstdint>
#include <memory>

namespace spinon_preview {
// 하나의 파일을 열어 셸과 JS가 항상 같은 세대에서 오도록 한다.
inline bool ReadDocument(const std::string &dir, std::string &shell, std::string &script,
                         std::string *target = nullptr) {
  TracePath(dir);
  std::unique_ptr<FILE, decltype(&std::fclose)> file(
      std::fopen((dir + "/document.bin").c_str(), "rb"), &std::fclose);
  if (!file) return errno == ENOENT;
  uint8_t header[16];
  const size_t size = target ? 16 : 12;
  if (std::fread(header, 1, size, file.get()) != size ||
      std::string(reinterpret_cast<char *>(header), 4) != (target ? "SPG1" : "SPN1")) return false;
  auto length = [&](int i) {
    return (uint32_t(header[i]) << 24) | (uint32_t(header[i+1]) << 16) |
           (uint32_t(header[i+2]) << 8) | header[i+3];
  };
  auto read = [&](std::string &out, size_t count, size_t limit) {
    if (count == 0 || count > limit) return false;
    out.resize(count);
    return std::fread(out.data(), 1, count, file.get()) == count &&
           out.find('\0') == std::string::npos;
  };
  return read(shell, length(4), 1048576) && read(script, length(8), 8388608) &&
         (!target || read(*target, length(12), 32768)) &&
         std::fgetc(file.get()) == EOF && !std::ferror(file.get());
}

// 앱 프로세스 안에서 화면을 다시 만들어도 제출 번호를 다시 쓰지 않는다.
inline void DocumentTree(const char *tree, long long micros) {
  static std::atomic<unsigned long long> serial{0};
  const auto path = TracePath() + ".tree";
  const auto tmp = path + ".tmp";
  if (tree) {
    if (FILE *file = std::fopen(tmp.c_str(), "w")) {
      const int n = std::fprintf(file, "[%d,%llu,%lld,%s]", getpid(), ++serial, micros, tree);
      const int closed = std::fclose(file);
      if (n > 0 && n <= 65536 && closed == 0 && std::rename(tmp.c_str(), path.c_str()) == 0) return;
      std::remove(tmp.c_str());
    }
  }
  std::remove(path.c_str());
}

// 같은 앱 프로세스의 단일 대기 요청만 읽는다. 빈 CSS도 유효한 교체다.
inline bool TakeUpdate(bool script, uint32_t &ticket, std::string &body) {
  const auto path = TracePath() + (script ? ".js" : ".css");
  std::unique_ptr<FILE, decltype(&std::fclose)> file(std::fopen(path.c_str(), "rb"), &std::fclose);
  if (!file || std::remove(path.c_str()) != 0) return false;
  uint8_t header[16];
  if (std::fread(header, 1, sizeof(header), file.get()) != sizeof(header) ||
      std::string(reinterpret_cast<char *>(header), 4) != (script ? "SPJ1" : "SPC1")) return false;
  auto read = [&](int i) {
    return (uint32_t(header[i]) << 24) | (uint32_t(header[i+1]) << 16) |
           (uint32_t(header[i+2]) << 8) | header[i+3];
  };
  static uint32_t last = 0;
  if (read(4) != static_cast<uint32_t>(getpid()) || read(8) <= last ||
      (script && !read(12)) || read(12) > (script ? 8388608u : 1048576u)) return false;
  body.resize(read(12));
  if (std::fread(body.data(), 1, body.size(), file.get()) != body.size() ||
      std::fgetc(file.get()) != EOF || std::ferror(file.get()) ||
      body.find('\0') != std::string::npos) return false;
  last = ticket = read(8);
  return true;
}

inline void UpdateResult(bool script, uint32_t ticket, bool ok) {
  if (FILE *file = std::fopen(TracePath().c_str(), "a")) {
    std::fprintf(file, "%d %s %u %s\n", getpid(), script ? "refresh" : "style", ticket, ok ? "submitted" : "failed");
    std::fclose(file);
  }
}

inline std::string ReadIssue() {
  std::unique_ptr<FILE, decltype(&std::fclose)> file(
      std::fopen((TracePath() + ".issue").c_str(), "rb"), &std::fclose);
  if (!file) return {};
  char bytes[513];
  const auto n = std::fread(bytes, 1, sizeof(bytes), file.get());
  if (!n || n >= sizeof(bytes) || std::ferror(file.get())) return {};
  const std::string data(bytes, n);
  const auto prefix = std::to_string(getpid()) + "\n";
  if (data.compare(0, prefix.size(), prefix) != 0 || data.find('\0') != std::string::npos) return {};
  return data.substr(prefix.size());
}

inline void DocumentStatus(bool ok) {
  if (!ok) DocumentTree(nullptr, 0);
  if (FILE *file = std::fopen(TracePath().c_str(), "a")) {
    std::fprintf(file, "%d document %s\n", getpid(), ok ? "submitted" : "failed");
    std::fclose(file);
  }
}
}  // namespace spinon_preview
