#pragma once
#import <CoreGraphics/CoreGraphics.h>
#import <CoreText/CoreText.h>
#import <Foundation/Foundation.h>

namespace spinon_emoji {
// 그리기는 렌더 큐에서 끝낸다. Core Graphics가 만든 픽셀을 두 OS에서 쓰는 ARGB로 바꾼다.
static int32_t draw(const uint16_t *text, size_t units, float size, uint32_t side,
                    uint32_t x, uint32_t baseline, uint32_t *argb) {
  if (!text || !argb || !units || units > 128 || !side || side > 1024) return 0;
  @autoreleasepool {
    CGColorSpaceRef space = CGColorSpaceCreateWithName(kCGColorSpaceSRGB);
    if (!space) return 0;
    CGContextRef ctx = CGBitmapContextCreate(argb, side, side, 8, side * 4, space,
        uint32_t(kCGBitmapByteOrder32Little) | uint32_t(kCGImageAlphaPremultipliedFirst));
    CGColorSpaceRelease(space);
    if (!ctx) return 0;
    CTFontRef font = CTFontCreateWithName(CFSTR("AppleColorEmoji"), size, nullptr);
    if (!font) {
      CGContextRelease(ctx);
      return 0;
    }
    NSString *value = [[NSString alloc] initWithCharacters:text length:units];
    NSAttributedString *attributed = [[NSAttributedString alloc] initWithString:value
        attributes:@{(__bridge NSString *)kCTFontAttributeName:(__bridge id)font}];
    CFRelease(font);
    CTLineRef line = CTLineCreateWithAttributedString((__bridge CFAttributedStringRef)attributed);
    const bool valid = line && CTLineGetGlyphCount(line) == 1;
    if (valid) {
      CGContextSetTextPosition(ctx, x, side - baseline);
      CTLineDraw(line, ctx);
    }
    if (line) CFRelease(line);
    CGContextRelease(ctx);
    if (!valid) return 0;
    for (size_t i = 0; i < side * side; ++i) {
      const uint32_t src = argb[i], a = src >> 24;
      if (a == 0 || a == 255) continue;
      auto channel = [=](unsigned shift) {
        uint32_t c = (((src >> shift) & 255) * 255 + a / 2) / a;
        return (c < 255 ? c : 255) << shift;
      };
      argb[i] = (a << 24) | channel(16) | channel(8) | channel(0);
    }
    return 1;
  }
}
}  // namespace spinon_emoji
