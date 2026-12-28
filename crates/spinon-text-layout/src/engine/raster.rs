use swash::{
    FontRef, GlyphId,
    scale::{Render, ScaleContext, Source, StrikeWith},
    zeno::{Angle, Format, Transform, Vector},
};

use crate::{
    GlyphBitmap, GlyphBitmapContent, TextGlyphRaster, TextGlyphRasterSnapshot, TextLayoutError,
    TextLayoutSnapshot, TextRun,
};

use super::TextLayoutEngine;

const MAX_DEVICE_SCALE_FACTOR: f32 = 64.0;
const MAX_GLYPH_SIZE_PX: f32 = 512.0;
const MAX_GLYPH_BITMAP_BYTES: usize = 16 * 1024 * 1024;
const MAX_GLYPH_SNAPSHOT_BYTES: usize = 64 * 1024 * 1024;
const RASTER_SOURCES: &[Source] = &[
    Source::ColorOutline(0),
    Source::ColorBitmap(StrikeWith::BestFit),
    Source::Outline,
];

impl TextLayoutEngine {
    /// 배치 결과가 이 엔진의 글꼴로 만든 것인지, 화면 배율이 올바른지 확인합니다.
    pub(super) fn check_snapshot(
        &self,
        layout: &TextLayoutSnapshot,
        device_scale_factor: f32,
    ) -> Result<(), TextLayoutError> {
        if layout.font_registry_revision != self.font_registry_revision {
            return Err(TextLayoutError::StaleFontRegistryRevision {
                expected: self.font_registry_revision,
                actual: layout.font_registry_revision,
            });
        }
        if !layout
            .font_registry_token
            .matches(&self.font_registry_token)
        {
            return Err(TextLayoutError::ForeignFontRegistrySnapshot);
        }
        check_device_scale_factor(device_scale_factor)
    }

    /// 현재 등록된 고정 글꼴로 shaped glyph를 device-pixel bitmap으로 만듭니다.
    pub fn rasterize_glyphs(
        &self,
        layout: &TextLayoutSnapshot,
        device_scale_factor: f32,
    ) -> Result<TextGlyphRasterSnapshot, TextLayoutError> {
        self.rasterize_some_glyphs(layout, device_scale_factor, None, |_| true)
    }

    /// `rasterize_glyphs`와 같지만 `is_drawn`이 고른 글자의 그림만 만듭니다. `is_drawn`은 `runs`의 번호와 그 안의
    /// 번호를 받습니다. 나머지 글자에는 그림이 없습니다. `turn`은 크기를 정한 윤곽선에 곱할 `[a, b, c, d]`이고, 자리
    /// `[x, y]`를 `[a * x + c * y, b * x + d * y]`로 옮깁니다. 글자의 자리는 이미 옮긴 것입니다.
    pub fn rasterize_some_glyphs(
        &self,
        layout: &TextLayoutSnapshot,
        device_scale_factor: f32,
        turn: Option<[f32; 4]>,
        is_drawn: impl Fn((usize, usize)) -> bool,
    ) -> Result<TextGlyphRasterSnapshot, TextLayoutError> {
        self.check_snapshot(layout, device_scale_factor)?;

        let glyph_count = layout
            .runs
            .iter()
            .try_fold(0_usize, |count, run| count.checked_add(run.glyphs.len()));
        let Some(glyph_count) = glyph_count else {
            return Err(TextLayoutError::InvalidGlyphLayout(layout.paragraph));
        };
        let mut glyphs = Vec::new();
        glyphs
            .try_reserve(glyph_count)
            .map_err(|_| TextLayoutError::RasterAllocationFailed(layout.paragraph))?;

        let mut scale_context = ScaleContext::new();
        let mut raster_bytes = 0;
        for (run_index, run) in layout.runs.iter().enumerate() {
            let pixel_size = run.font_size * device_scale_factor;
            if !pixel_size.is_finite() || pixel_size <= 0.0 || pixel_size > MAX_GLYPH_SIZE_PX {
                return Err(TextLayoutError::RasterFontSizeOutOfRange {
                    paragraph: layout.paragraph,
                    font_family: run.font_family.clone(),
                });
            }
            let font_index = usize::try_from(run.font_data.index)
                .map_err(|_| TextLayoutError::InvalidRasterFont(run.font_family.clone()))?;
            let font = FontRef::from_index(run.font_data.data.as_ref(), font_index)
                .ok_or_else(|| TextLayoutError::InvalidRasterFont(run.font_family.clone()))?;
            let font_glyph_count = font.glyph_metrics(&[]).glyph_count();
            let color_font =
                self.system_fonts && turn.is_none() && super::emoji::is_color_font(font);
            let mut scaler = scale_context
                .builder(font)
                .size(pixel_size)
                .normalized_coords(run.normalized_coords.iter())
                .build();
            for (glyph_index, glyph) in run.glyphs.iter().enumerate() {
                if ![glyph.x, glyph.y, glyph.advance]
                    .iter()
                    .all(|value| value.is_finite())
                    || !super::valid_text_range(&glyph.cluster_text_range, &layout.text)
                    || glyph.sources.is_empty()
                    || glyph.sources.iter().any(|source| {
                        source.source_utf16.start >= source.source_utf16.end
                            || !super::valid_text_range(&source.paragraph_utf8, &layout.text)
                            || source.paragraph_utf8.start >= glyph.cluster_text_range.end
                            || glyph.cluster_text_range.start >= source.paragraph_utf8.end
                            || !source_is_from_layout(source, &layout.sources)
                    })
                {
                    return Err(TextLayoutError::InvalidGlyphLayout(layout.paragraph));
                }
                let glyph_id = GlyphId::try_from(glyph.id).map_err(|_| {
                    TextLayoutError::GlyphRasterizationFailed {
                        paragraph: layout.paragraph,
                        glyph_id: glyph.id,
                    }
                })?;
                if glyph_id == 0 || glyph_id >= font_glyph_count {
                    return Err(TextLayoutError::GlyphRasterizationFailed {
                        paragraph: layout.paragraph,
                        glyph_id: glyph.id,
                    });
                }
                let physical_x = glyph.x * device_scale_factor;
                let physical_baseline_y = glyph.y * device_scale_factor;
                // 가로는 픽셀 사이의 자리까지 살려 그리고, 기준선은 가장 가까운 픽셀에 맞춘다. 글줄이
                // 비스듬하면 두 축을 모두 살린다.
                let place = |px: f32, is_baseline: bool| match is_baseline {
                    true => snap_to_pixel(f64::from(px)) as f32,
                    // Chrome은 돌린 글자를 1/4픽셀마다 한 번씩만 그린다.
                    false if turn.is_some() => (px * 4.0 + 0.5).floor() / 4.0,
                    false => px,
                };
                let [is_lying, is_standing] = match turn {
                    Some([a, b, ..]) => [b == 0.0, a == 0.0],
                    None => [true, false],
                };
                let at = [
                    place(physical_x, is_standing),
                    place(physical_baseline_y, is_lying),
                ];
                let origin_x_px = pixel_anchor(at[0], layout.paragraph)?;
                let baseline_y_px = pixel_anchor(at[1], layout.paragraph)?;
                // 글꼴의 세로축은 위로 갈수록 커진다.
                let offset = Vector::new(at[0] - at[0].floor(), at[1].floor() - at[1]);
                let mut renderer = Render::new(RASTER_SOURCES);
                renderer.format(Format::Alpha).offset(offset);
                renderer.embolden(synthetic_bold_px(run, pixel_size));
                let skew = run
                    .synthesis_skew_degrees
                    .map(|angle| Transform::skew(Angle::from_degrees(angle), Angle::ZERO));
                let turn = turn.map(|[a, b, c, d]| Transform::new(a, -b, -c, d, 0.0, 0.0));
                renderer.transform(match (skew, turn) {
                    (Some(skew), Some(turn)) => Some(skew.then(&turn)),
                    (skew, turn) => skew.or(turn),
                });
                let is_drawn = is_drawn((run_index, glyph_index));
                // 단일 글리프로 조판된 묶음만 시스템에 보낸다. 한 묶음의 중복 출력을 피한다.
                let single = |next: Option<&crate::TextGlyph>| {
                    next.is_none_or(|other| other.cluster_text_range != glyph.cluster_text_range)
                };
                let bitmap = if is_drawn
                    && color_font
                    && single(glyph_index.checked_sub(1).and_then(|i| run.glyphs.get(i)))
                    && single(run.glyphs.get(glyph_index + 1))
                {
                    super::emoji::paint(&layout.text[glyph.cluster_text_range.clone()], pixel_size)
                } else {
                    None
                };
                let bitmap = match bitmap {
                    Some(image) => Some(image),
                    None if is_drawn => match renderer.render(&mut scaler, glyph_id) {
                        Some(image) => checked_bitmap(image, layout.paragraph, glyph.id)?,
                        None => None,
                    },
                    None => None,
                };
                if let Some(bitmap) = &bitmap {
                    raster_bytes = accumulated_raster_bytes(
                        raster_bytes,
                        bitmap.pixels.len(),
                        layout.paragraph,
                    )?;
                }
                glyphs.push(TextGlyphRaster {
                    run_index,
                    glyph_index,
                    glyph_id: glyph.id,
                    x_css_px: glyph.x,
                    baseline_y_css_px: glyph.y,
                    origin_x_px,
                    baseline_y_px,
                    cluster_text_range: glyph.cluster_text_range.clone(),
                    sources: glyph.sources.clone(),
                    bitmap,
                });
            }
        }

        Ok(TextGlyphRasterSnapshot {
            paragraph: layout.paragraph,
            font_registry_revision: layout.font_registry_revision,
            device_scale_factor,
            glyphs,
        })
    }
}

pub(super) fn accumulated_raster_bytes(
    current: usize,
    additional: usize,
    paragraph: spinon_core::NodeId,
) -> Result<usize, TextLayoutError> {
    current
        .checked_add(additional)
        .filter(|total| *total <= MAX_GLYPH_SNAPSHOT_BYTES)
        .ok_or(TextLayoutError::RasterSnapshotTooLarge {
            paragraph,
            max_bytes: MAX_GLYPH_SNAPSHOT_BYTES,
        })
}

fn source_is_from_layout(
    source: &crate::TextSourceRange,
    layout_sources: &[crate::TextSourceRange],
) -> bool {
    let mut source_utf16 = source.source_utf16.start;
    let mut paragraph_utf8 = source.paragraph_utf8.start;
    for candidate in layout_sources.iter().filter(|candidate| {
        candidate.node == source.node && candidate.inline_ancestors == source.inline_ancestors
    }) {
        if candidate.source_utf16.start < source_utf16
            || candidate.paragraph_utf8.start < paragraph_utf8
        {
            continue;
        }
        if candidate.source_utf16.start != source_utf16
            || candidate.paragraph_utf8.start != paragraph_utf8
        {
            return false;
        }
        source_utf16 = candidate.source_utf16.end;
        paragraph_utf8 = candidate.paragraph_utf8.end;
        if source_utf16 == source.source_utf16.end && paragraph_utf8 == source.paragraph_utf8.end {
            return true;
        }
        if source_utf16 > source.source_utf16.end || paragraph_utf8 > source.paragraph_utf8.end {
            return false;
        }
    }
    false
}

pub(super) fn check_device_scale_factor(scale: f32) -> Result<(), TextLayoutError> {
    if scale.is_finite() && scale > 0.0 && scale <= MAX_DEVICE_SCALE_FACTOR {
        Ok(())
    } else {
        Err(TextLayoutError::InvalidRasterScale)
    }
}

/// 가장 가까운 픽셀에 맞춥니다. 반 픽셀은 아래나 오른쪽으로 갑니다.
pub(super) fn snap_to_pixel(value: f64) -> f64 {
    // f32로 더한 좌표의 오차가 반 픽셀을 반대쪽으로 넘기지 않게 한다.
    const SLACK: f64 = 1.0 / 256.0;
    (value + 0.5 + SLACK).floor()
}

/// 굵은 글꼴이 없을 때 획을 넓히는 너비입니다.
pub(super) fn synthetic_bold_px(run: &TextRun, pixel_size: f32) -> f32 {
    if run.synthesis_embolden {
        (0.013_612_5 * pixel_size).min(0.3)
    } else {
        0.0
    }
}

fn pixel_anchor(value: f32, paragraph: spinon_core::NodeId) -> Result<i32, TextLayoutError> {
    let value = f64::from(value).floor();
    if !value.is_finite() || value < f64::from(i32::MIN) || value > f64::from(i32::MAX) {
        return Err(TextLayoutError::InvalidGlyphLayout(paragraph));
    }
    Ok(value as i32)
}

pub(super) fn checked_bitmap(
    image: swash::scale::image::Image,
    paragraph: spinon_core::NodeId,
    glyph_id: u32,
) -> Result<Option<GlyphBitmap>, TextLayoutError> {
    let content = match image.content {
        swash::scale::image::Content::Mask => (GlyphBitmapContent::AlphaMask, 1_usize),
        swash::scale::image::Content::SubpixelMask => {
            (GlyphBitmapContent::SubpixelMaskRgba8, 4_usize)
        }
        swash::scale::image::Content::Color => (GlyphBitmapContent::ColorRgba8, 4_usize),
    };
    let expected_bytes = usize::try_from(image.placement.width)
        .ok()
        .and_then(|width| {
            usize::try_from(image.placement.height)
                .ok()
                .and_then(|height| width.checked_mul(height))
        })
        .and_then(|pixels| pixels.checked_mul(content.1))
        .filter(|bytes| *bytes <= MAX_GLYPH_BITMAP_BYTES)
        .ok_or(TextLayoutError::InvalidGlyphBitmap {
            paragraph,
            glyph_id,
        })?;
    if expected_bytes != image.data.len() {
        return Err(TextLayoutError::InvalidGlyphBitmap {
            paragraph,
            glyph_id,
        });
    }
    if image.placement.width == 0 || image.placement.height == 0 {
        if image.data.is_empty() {
            return Ok(None);
        }
        return Err(TextLayoutError::InvalidGlyphBitmap {
            paragraph,
            glyph_id,
        });
    }
    let top_px = image
        .placement
        .top
        .checked_neg()
        .ok_or(TextLayoutError::InvalidGlyphBitmap {
            paragraph,
            glyph_id,
        })?;
    Ok(Some(GlyphBitmap {
        width_px: image.placement.width,
        height_px: image.placement.height,
        left_px: image.placement.left,
        top_px,
        content: content.0,
        pixels: image.data.into(),
    }))
}
