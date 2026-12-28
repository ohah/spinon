//! 시스템 글꼴의 색 이모지를 그린다. 조판에서 정한 글자의 위치와 전진 폭을 유지한다.
use std::sync::OnceLock;

use icu_properties::{
    CodePointSetData,
    props::{Emoji, EmojiPresentation},
};

use super::TextLayoutEngine;
use crate::{GlyphBitmap, GlyphBitmapContent};

type Painter = dyn Fn(&[u16], f32, u32, u32, u32, &mut [u32]) -> bool + Send + Sync;

static PAINTER: OnceLock<Box<Painter>> = OnceLock::new();

impl TextLayoutEngine {
    /// 처음 등록한 함수만 쓴다. 렌더 스레드에서 UTF-16 한 묶음과 크기, 정사각형의 한 변,
    /// 원점의 x, 기준선의 y를 받고 알파를 곱하지 않은 0xAARRGGBB를 채운다.
    pub fn install_emoji_painter(
        painter: impl Fn(&[u16], f32, u32, u32, u32, &mut [u32]) -> bool + Send + Sync + 'static,
    ) -> bool {
        PAINTER.set(Box::new(painter)).is_ok()
    }
}

pub(super) fn is_color_font(font: swash::FontRef<'_>) -> bool {
    [b"COLR", b"sbix", b"CBDT"]
        .into_iter()
        .any(|tag| font.table(swash::tag_from_bytes(tag)).is_some())
}

fn is_emoji(text: &str) -> bool {
    if text.is_empty() || text.len() > 128 || text.contains('\u{fe0e}') {
        return false;
    }
    let first = text.chars().next().unwrap_or_default();
    CodePointSetData::new::<EmojiPresentation>().contains(first)
        || (CodePointSetData::new::<Emoji>().contains(first)
            && (text.contains('\u{fe0f}') || text.contains('\u{20e3}')))
}

pub(super) fn paint(text: &str, size: f32) -> Option<GlyphBitmap> {
    render(PAINTER.get()?.as_ref(), text, size)
}

fn render(paint: &Painter, text: &str, size: f32) -> Option<GlyphBitmap> {
    if !is_emoji(text) || !(0.0..=512.0).contains(&size) || size == 0.0 {
        return None;
    }
    let units: Vec<u16> = text.encode_utf16().collect();
    let side = (size * 2.0).ceil() as u32;
    let x = side / 8;
    let y = side * 2 / 3;
    let mut pixels = vec![0; (side * side) as usize];
    if !paint(&units, size, side, x, y, &mut pixels) {
        return None;
    }
    // 투명한 가장자리는 버리고 왼쪽과 위쪽 여백만 원점에 반영한다.
    let mut left = side;
    let mut top = side;
    let mut right = 0;
    let mut bottom = 0;
    for (index, argb) in pixels.iter().enumerate() {
        if argb >> 24 == 0 {
            continue;
        }
        let col = index as u32 % side;
        let row = index as u32 / side;
        left = left.min(col);
        right = right.max(col + 1);
        top = top.min(row);
        bottom = bottom.max(row + 1);
    }
    if left >= right || top >= bottom {
        return None;
    }
    let mut rgba = Vec::with_capacity(((right - left) * (bottom - top) * 4) as usize);
    for row in top..bottom {
        let start = row * side;
        for pixel in &pixels[(start + left) as usize..(start + right) as usize] {
            let [a, r, g, b] = pixel.to_be_bytes();
            rgba.extend_from_slice(&[r, g, b, a]);
        }
    }
    Some(GlyphBitmap {
        width_px: right - left,
        height_px: bottom - top,
        left_px: left as i32 - x as i32,
        top_px: top as i32 - y as i32,
        content: GlyphBitmapContent::ColorRgba8,
        pixels: rgba.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_uses_the_cluster_and_preserves_its_baseline() {
        let bitmap = render(
            &|units, size, side, x, y, pixels| {
                assert_eq!(String::from_utf16(units).unwrap(), "👩‍💻");
                assert_eq!((size, side, x, y), (12.0, 24, 3, 16));
                assert!(pixels.iter().all(|p| *p == 0));
                pixels[6 * 24 + 2] = 0x80fe0088;
                pixels[7 * 24 + 3] = 0xff123456;
                true
            },
            "👩‍💻",
            12.0,
        )
        .unwrap();
        assert_eq!(
            (
                bitmap.width_px,
                bitmap.height_px,
                bitmap.left_px,
                bitmap.top_px
            ),
            (2, 2, -1, -10)
        );
        assert_eq!(
            bitmap.pixels.as_ref(),
            &[254, 0, 136, 128, 0, 0, 0, 0, 0, 0, 0, 0, 18, 52, 86, 255]
        );
    }

    #[test]
    fn skips_non_emoji_and_ignores_empty_or_failed_paint() {
        for (text, size) in [
            ("", 16.0),
            ("0", 12.0),
            ("😀︎", 24.0),
            ("😀", f32::NAN),
            ("😀", 512.1),
            ("😀", 0.0),
        ] {
            assert!(render(&|_, _, _, _, _, _| panic!(), text, size).is_none());
        }
        assert!(render(&|_, _, _, _, _, _| true, "❤️", 12.0).is_none());
        assert!(
            render(
                &|_, _, _, _, _, pixels| {
                    pixels[0] = u32::MAX;
                    false
                },
                "😀",
                12.0
            )
            .is_none()
        );
    }
}
