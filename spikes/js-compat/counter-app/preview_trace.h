#pragma once
#include <cstdio>
#include <string>
#include <unistd.h>

#if !defined(SPINON_CLI_PREVIEW) || (!defined(SPINON_ENABLE_S05_COUNTER_APP_FIXTURE_TEST) && !defined(SPINON_ENABLE_C04_RUNTIME_GPU))
#error "CLI 개발 앱 전용입니다"
#endif

namespace spinon_preview {
// 한 프로세스는 앱 전용 디렉터리 하나만 사용한다. JS 작업자 생성 전에 경로를 고정한다.
inline const std::string& TracePath(const std::string& dir = {}) {
  static const std::string path = dir + "/trace.txt";
  return path;
}

constexpr char kStart[] = "/* spinon-cli-preview */\n";

inline void Write(const char *level, int count, int line, int column, int module = -1) {
  FILE *file = std::fopen(TracePath().c_str(), "a");
  if (!file) return;
  // 첫 줄의 개발용 표식은 소스맵에 없다. 번들의 행과 열은 1부터 센다.
  if (module >= 0) {
    std::fprintf(file, "%d diagnostic %s %d %d %d %d\n", getpid(), level, count,
                 line > 0 ? line : 0, column > 0 ? column : 0, module);
  } else {
    std::fprintf(file, "%d diagnostic %s %d %d %d\n", getpid(), level, count,
                 line > 1 ? line - 1 : 0, column > 0 ? column : 0);
  }
  std::fclose(file);
}
}  // spinon_preview
