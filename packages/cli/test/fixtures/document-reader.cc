#include "document_preview.h"

int main(int argc, char **argv) {
  if (argc == 3 && std::string(argv[2]) == "graph") {
    std::string shell, script, target;
    if (!spinon_preview::ReadDocument(argv[1], shell, script, &target)) return 1;
    std::printf("%s\n%s\n%s", shell.c_str(), script.c_str(), target.c_str());
    return 0;
  }
  if (argc == 3) {
    spinon_preview::TracePath(argv[1]);
    std::printf("%d\n", getpid());
    std::fflush(stdout);
    if (std::getchar() != '1') return 2;
    if (std::string(argv[2]) == "issue") {
      std::printf("%s", spinon_preview::ReadIssue().c_str());
      return 0;
    }
    uint32_t ticket = 0;
    std::string css;
    if (!spinon_preview::TakeUpdate(std::string(argv[2]) == "script", ticket, css)) return 1;
    std::printf("%u\n%s", ticket, css.c_str());
    return 0;
  }
  if (argc != 2) return 2;
  std::string shell = "shell", script = "script";
  if (!spinon_preview::ReadDocument(argv[1], shell, script)) return 1;
  std::printf("%s\n%s", shell.c_str(), script.c_str());
  return 0;
}
