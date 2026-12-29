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
  // 교체로 거절하면 같은 제출 결과에 기각 사실만 추가한다.
  spinon_preview::TapFrames replaced;
  replaced.submitted({4, 1}, nullptr);
  for (unsigned i = 1; i <= 10; ++i) {
    replaced.rejected(i, i + 1, -static_cast<int>(i));
    std::ifstream file(path);
    std::string line;
    assert(std::getline(file, line));
    std::cout << line << '\n';
  }
  spinon_preview::TapFrames next;
  next.submitted({5, 1}, nullptr);
  next.rejected(1, 2, -11);
  next.submitted({5, 2}, &input);
  std::ifstream after(path);
  std::string last;
  assert(std::getline(after, last));
  std::cout << last << '\n';
  // 기록을 열지 못하면 이전 파일을 현재 성공으로 남기지 않는다.
  spinon_preview::TapFrames broken;
  assert(std::filesystem::create_directory(path + ".tmp"));
  broken.submitted({3, 19}, &input);
  assert(!std::filesystem::exists(path));
  assert(std::filesystem::remove(path + ".tmp"));
  broken.submitted({3, 20}, nullptr);
  assert(!std::filesystem::exists(path));
}
