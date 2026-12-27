#include "document_preview.h"

int main(int argc, char **argv) {
  if (argc != 2) return 2;
  std::string shell = "shell", script = "script";
  if (!spinon_preview::ReadDocument(argv[1], shell, script)) return 1;
  std::printf("%s\n%s", shell.c_str(), script.c_str());
  return 0;
}
