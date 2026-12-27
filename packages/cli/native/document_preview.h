#pragma once
#ifndef SPINON_CLI_PREVIEW
#error "문서 앱 개발 빌드에서만 사용합니다"
#endif
#include "preview_trace.h"
#include <cerrno>
#include <cstdint>
#include <memory>

namespace spinon_preview {
// 하나의 파일을 열어 셸과 JS가 항상 같은 세대에서 오도록 한다.
inline bool ReadDocument(const std::string &dir, std::string &shell, std::string &script) {
  TracePath(dir);
  std::unique_ptr<FILE, decltype(&std::fclose)> file(
      std::fopen((dir + "/document.bin").c_str(), "rb"), &std::fclose);
  if (!file) return errno == ENOENT;
  uint8_t header[12];
  if (std::fread(header, 1, sizeof(header), file.get()) != sizeof(header) ||
      std::string(reinterpret_cast<char *>(header), 4) != "SPN1") return false;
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
         std::fgetc(file.get()) == EOF && !std::ferror(file.get());
}

inline void DocumentStatus(bool ok) {
  if (FILE *file = std::fopen(TracePath().c_str(), "a")) {
    std::fprintf(file, "%d document %s\n", getpid(), ok ? "submitted" : "failed");
    std::fclose(file);
  }
}
}  // namespace spinon_preview
