// CLI와 렌더러를 링크하지 않고 운영체제 PNG의 색과 본문을 대조한다.
#include <CoreGraphics/CoreGraphics.h>
#include <ImageIO/ImageIO.h>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <string>
#include <vector>

struct Capture {
  std::string name;
  int width, top;
  double scale;
  std::vector<uint32_t> pixels;
  Capture(const std::string &name, int width, int top, double scale)
      : name(name), width(width), top(top), scale(scale) {
    auto url = CFURLCreateFromFileSystemRepresentation(
        nullptr, reinterpret_cast<const UInt8 *>(name.data()), name.size(), false);
    auto source = CGImageSourceCreateWithURL(url, nullptr);
    if (!source) fail();
    auto image = CGImageSourceCreateImageAtIndex(source, 0, nullptr);
    if (!image || CGImageGetWidth(image) != width) fail();
    int height = CGImageGetHeight(image);
    if (height < top + 302 * scale) fail();
    pixels.resize(width * height);
    auto space = CGColorSpaceCreateWithName(kCGColorSpaceSRGB);
    auto ctx = CGBitmapContextCreate(pixels.data(), width, height, 8, width*4, space,
        CGBitmapInfo(kCGImageAlphaPremultipliedFirst) | kCGBitmapByteOrder32Little);
    if (!ctx) fail();
    CGContextDrawImage(ctx, CGRectMake(0, 0, width, height), image);
    CGContextRelease(ctx);
    CGColorSpaceRelease(space);
    CGImageRelease(image);
    CFRelease(source);
    CFRelease(url);
  }

  [[noreturn]] void fail() const {
    std::fprintf(stderr, "검사 실패 %s\n", name.c_str());
    std::exit(1);
  }

  void color(int x, int y, int expected) const {
    const int px = std::lround(x * scale), py = top + std::lround(y * scale);
    const int actual = pixels.at(py * width + px) & 0xffffff;
    std::printf("%s (%d,%d) #%06x\n", name.c_str(), px, py, actual);
    for (int shift : {0, 8, 16})
      if (std::abs(((expected >> shift) & 255) - ((actual >> shift) & 255)) > 3) fail();
  }

  bool matches(const Capture &other, double y1, double y2) const {
    const auto first = (top + std::lround(y1 * scale)) * width;
    const auto last = (top + std::lround(y2 * scale)) * width;
    return std::equal(pixels.begin() + first, pixels.begin() + last, other.pixels.begin() + first);
  }
};

void check(std::string prefix, int width, int top, double scale, bool overlap) {
  auto load = [&](std::string step) {
    return Capture(prefix + "-" + step + ".png", width, top, scale);
  };
  auto ready = load("ready"), active = load("active"), reset = load("reset");
  ready.color(110, 178, 0x254cdc);
  active.color(110, 178, overlap ? 0x12423f : 0x63728c);
  reset.color(110, 178, 0x254cdc);
  if (ready.matches(active, 86, 118) || !ready.matches(reset, 0, 302)) reset.fail();
  if (!overlap && top) {
    for (auto step : {"disabled", "outside"}) {
      auto unchanged = load(step);
      if (!active.matches(unchanged, 0, 302)) unchanged.fail();
    }
  }
}

int main() {
  check("web", 400, 0, 1, false);
  check("web3", 400, 0, 1, true);
  check("android4", 1080, 130, 2.625, false);
  check("android5", 1080, 130, 2.625, true);
  check("ios2", 1206, 186, 3, false);
  check("ios3", 1206, 186, 3, true);
}
