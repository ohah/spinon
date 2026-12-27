#pragma once
#include "spinon_ffi.h"
#include <string>
#include <vector>

struct Box {
  int x, y, w, h, rgb;
};

// 시험 화면의 작은 격자 글꼴이다. 시스템 폰트나 CSS 조판을 사용하지 않는다.
inline std::vector<Box> Scene(SpinonS05Frame f) {
  static constexpr unsigned char digits[][7] = {
    {14,17,17,17,17,17,14}, {4,12,4,4,4,4,14}, {14,17,1,2,4,8,31},
    {30,1,1,14,1,1,30}, {2,6,10,18,31,2,2}, {31,16,16,30,1,1,30},
    {14,16,16,30,17,17,14}, {31,1,2,4,8,8,8}, {14,17,17,14,17,17,14},
    {14,17,17,15,1,1,14}
  };
  static constexpr unsigned char title[][7] = {
    {15,16,16,14,1,1,30}, {30,17,17,30,16,16,16}, {14,4,4,4,4,4,14},
    {17,25,25,21,19,19,17}, {14,17,17,17,17,17,14}, {17,25,25,21,19,19,17}
  };
  const int x = f.x, y = f.y, w = f.w, h = f.h, u = w / 76;
  const int ink = 0x101726, mint = f.rgb;
  std::vector<Box> boxes;
  auto add = [&](int left, int top, int width, int height, int color) {
    boxes.push_back({x + left*u, y + top*u, width*u, height*u, color});
  };
  auto glyph = [&](const unsigned char *rows, int left, int top, int size, int color) {
    for (int row = 0; row < 7; ++row)
      for (int col = 0; col < 5; ++col)
        if (rows[row] & (16 >> col)) add(left + col*size, top + row*size, size, size, color);
  };
  boxes.push_back({0, 0, int(f.width), int(f.height), ink});
  for (int i = 0; i < 6; ++i) glyph(title[i], 18 + i*7, -17, 1, 0xe9ecff);
  boxes.push_back({x, y + 2*u, w, h, 0x23515b});
  boxes.push_back({x, y, w, h, mint});
  std::string text = std::to_string(f.value);
  int count = text.size(), size = count == 1 ? 4 : count == 2 ? 3 : 2;
  for (int i = 0; i < count; ++i) {
    int left = 22 - (6*count - 1)*size/2 + 6*i*size;
    glyph(digits[text[i] - '0'], left, (40 - 7*size)/2, size, ink);
  }
  add(47, 10, 20, 20, ink);
  add(51, 19, 12, 2, mint);
  add(56, 14, 2, 12, mint);
  // 하단의 32칸은 프레임과 표면 세대 각각의 하위 비트부터 표시한다.
  unsigned bits = (f.surface << 16) | f.frame;
  for (int i = 0; i < 32; ++i)
    add(6 + 2*i, 46, 1, 2, (bits >> i) & 1 ? mint : 0x36516b);
  return boxes;
}
