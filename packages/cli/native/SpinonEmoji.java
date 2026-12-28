package dev.spinon.counter;

import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Paint;

final class SpinonEmoji {
    private SpinonEmoji() {}

    // 시스템의 색 글꼴을 쓰되 위치와 줄바꿈은 Rust가 맡는다.
    private static int[] paintEmoji(String value, float size, int side, int x, int baseline) {
        Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG | Paint.SUBPIXEL_TEXT_FLAG);
        paint.setTextSize(size);
        if (!paint.hasGlyph(value)) return null;
        Bitmap bitmap = Bitmap.createBitmap(side, side, Bitmap.Config.ARGB_8888);
        try {
            new Canvas(bitmap).drawText(value, x, baseline, paint);
            int[] pixels = new int[side * side];
            bitmap.getPixels(pixels, 0, side, 0, 0, side, side);
            return pixels;
        } finally {
            bitmap.recycle();
        }
    }
}
