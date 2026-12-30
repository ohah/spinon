// 제품과 같은 문서 세션에서 연결·분리와 규칙 조회를 두 번 확인한다.
#include "spinon_ffi.h"
#include "input.inc"
#include <cstdio>
#include <cstring>

int main() {
  char report[16384] = {};
  auto *session = spinon_runtime_session_new_with_root_html(
      kHtml, std::strlen(kHtml), report, sizeof(report));
  if (!session) {
    std::fprintf(stderr, "문서를 만들 수 없습니다 %s\n", report);
    return 2;
  }
  int result = 0;
  for (int i = 1; i <= 2; ++i) {
    const auto status = spinon_runtime_session_eval(session, kRun, report, sizeof(report));
    if (status != 0) {
      std::fprintf(stderr, "검사 실패 %d %d %s\n", i, status, report);
      result = 3;
      break;
    }
    std::printf("검사 통과 %d\n", i);
  }
  spinon_runtime_session_free(session);
  return result;
}
