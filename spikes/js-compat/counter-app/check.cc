// 앱 헤더를 공유하지 않는다. OS 캡처의 물리 픽셀을 sRGB에서 검사한다.
#include <CoreGraphics/CoreGraphics.h>
#include <ImageIO/ImageIO.h>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <vector>

int main(int argc, char **argv) {
  if (argc != 7) return 2;
  auto url = CFURLCreateFromFileSystemRepresentation(nullptr, (const UInt8 *)argv[1],
                                                     std::strlen(argv[1]), false);
  auto source = CGImageSourceCreateWithURL(url, nullptr);
  if (!source) return 2;
  auto image = CGImageSourceCreateImageAtIndex(source, 0, nullptr);
  int width = std::atoi(argv[2]), height = std::atoi(argv[3]), value = std::atoi(argv[4]);
  int surface = std::atoi(argv[5]), frame = std::atoi(argv[6]);
  if (!image || width < 200 || height < 200 || width > 16384 || height > 16384 ||
      CGImageGetWidth(image) != width || CGImageGetHeight(image) != height ||
      surface < 1 || surface > 65535 || frame < 1 || frame > 65535 || value < 0 || value > 999)
    return 2;
  std::vector<unsigned char> rgba(width*height*4);
  auto space = CGColorSpaceCreateWithName(kCGColorSpaceSRGB);
  auto ctx = CGBitmapContextCreate(rgba.data(), width, height, 8, width*4, space,
                                  CGBitmapInfo(kCGImageAlphaPremultipliedLast) | kCGBitmapByteOrder32Big);
  if (!ctx) return 2;
  CGContextDrawImage(ctx, CGRectMake(0, 0, width, height), image);
  CGContextRelease(ctx);
  CGColorSpaceRelease(space);
  CGImageRelease(image);
  CFRelease(source);
  CFRelease(url);
  auto check = [&](int x, int y, int color) {
    auto p = &rgba[(y*width+x)*4];
    for (int i = 0; i < 3; ++i) {
      if (std::abs(p[i] - ((color >> (16-i*8)) & 255)) > 3 || p[3] != 255) {
        std::fprintf(stderr, "(%d,%d) %02x%02x%02x != %06x\n", x, y, p[0], p[1], p[2], color);
        std::exit(1);
      }
    }
  };
  const char *shapes[][7] = {
      {".###.", "#...#", "#...#", "#...#", "#...#", "#...#", ".###."},
      {"..#..", ".##..", "..#..", "..#..", "..#..", "..#..", ".###."},
      {".###.", "#...#", "....#", "...#.", "..#..", ".#...", "#####"},
      {"####.", "....#", "....#", ".###.", "....#", "....#", "####."},
      {"...#.", "..##.", ".#.#.", "#..#.", "#####", "...#.", "...#."},
      {"#####", "#....", "#....", "####.", "....#", "....#", "####."},
      {".###.", "#....", "#....", "####.", "#...#", "#...#", ".###."},
      {"#####", "....#", "...#.", "..#..", ".#...", ".#...", ".#..."},
      {".###.", "#...#", "#...#", ".###.", "#...#", "#...#", ".###."},
      {".###.", "#...#", "#...#", ".####", "....#", "....#", ".###."}
  };
  int count = value < 10 ? 1 : value < 100 ? 2 : 3;
  int size = 5 - count;
  int digits[] = {value / 100, value / 10 % 10, value % 10};
  const int u = (width < height ? width : height) / 100;
  const int left = width/2 - 38*u, top = height/2 - 20*u;
  const int navy = 0x101726, mint = 0x84f4c2;
  // 버튼 전체와 테두리 바깥 한 줄을 검사해 도형 가림과 한 픽셀 밀림을 잡는다.
  for (int y = -1; y <= 40*u; ++y) {
    for (int x = -1; x <= 76*u; ++x) {
      int color = navy;
      if (x >= 0 && x < 76*u && y >= 0) {
        int a = x/u, b = y/u;
        int dx = a - (22 - ((6*count-1)*size)/2), dy = b - (40 - size*7)/2;
        int digit = dx / (6*size), col = (dx / size) % 6;
        bool dark = dx >= 0 && digit < count && col < 5 && dy >= 0 && dy < 7*size &&
                    shapes[digits[3-count+digit]][dy/size][col] == '#';
        if (a >= 47 && a < 67 && b >= 10 && b < 30)
          dark = !((a >= 51 && a < 63 && b >= 19 && b < 21) ||
                   (a >= 56 && a < 58 && b >= 14 && b < 26));
        color = y == 40*u ? 0x23515b : dark ? navy : mint;
      }
      check(left+x, top+y, color);
    }
  }
  for (int i = 0; i < 32; ++i) {
    bool on = ((i < 16 ? frame : surface) >> (i%16)) & 1;
    check(left+(6+2*i)*u+u/2, top+47*u, on ? mint : 0x36516b);
  }
  return 0;
}
