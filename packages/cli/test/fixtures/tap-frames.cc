#include "spinon_ffi.h"
#include "tap_frames.h"

#include <cassert>
#include <filesystem>
#include <fstream>
#include <iostream>

int main(int argc, char **argv) {
  assert(argc == 2);
  const auto path = spinon_preview::TracePath(argv[1]) + ".frames";
  spinon_preview::TapFrames frames;
  const spinon_preview::TapFrames::Input input{{0, 9, 1, 3, 4, 12}, 7, 8};
  for (unsigned i = 1; i <= 18; ++i) {
    frames.submitted({3, i}, i == 1 ? nullptr : &input);
    std::ifstream file(path);
    std::string line;
    assert(std::getline(file, line));
    std::cout << line << '\n';
  }
  // 기록을 열지 못하면 이전 파일을 현재 성공으로 남기지 않는다.
  spinon_preview::TapFrames broken;
  assert(std::filesystem::create_directory(path + ".tmp"));
  broken.submitted({3, 19}, &input);
  assert(!std::filesystem::exists(path));
  assert(std::filesystem::remove(path + ".tmp"));
  broken.submitted({3, 20}, nullptr);
  assert(!std::filesystem::exists(path));
}
