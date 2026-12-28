use std::collections::HashMap;

use spinon_render::{RuntimeGlyphBitmap, RuntimeRenderText};

use super::MAX_GLYPH_ATLAS_BYTES;

pub(super) struct GpuGlyphAtlas {
    _texture: wgpu::Texture,
    pub(super) bind_group: wgpu::BindGroup,
    pub(super) byte_len: usize,
}

pub(super) struct MaskAtlasData {
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) placements: Vec<(u32, u32)>,
    /// 배경과 테두리를 칠할 때 읽는, 모두 덮인 픽셀의 자리입니다.
    pub(super) solid: Option<(u32, u32)>,
    pub(super) pixels: Vec<u8>,
    pub(super) rgba: bool,
}

struct Packing {
    width: u32,
    height: u32,
    placements: Vec<(u32, u32)>,
}

impl Packing {
    fn area(&self) -> u64 {
        u64::from(self.width) * u64::from(self.height)
    }
}

// 원점과 기준선은 그리기 명령에 남긴다. 모양, 채널, 실제 픽셀이 모두 같은 경우만 합친다.
fn original_indices(glyphs: &[RuntimeGlyphBitmap]) -> Option<Vec<usize>> {
    if glyphs.len() < 2 {
        return None;
    }
    let mut by_pixels = HashMap::new();
    let mut indices = Vec::new();
    by_pixels.try_reserve(glyphs.len()).ok()?;
    indices.try_reserve_exact(glyphs.len()).ok()?;
    for (i, glyph) in glyphs.iter().enumerate() {
        let key = (
            glyph.width_px(),
            glyph.height_px(),
            glyph.is_rgba(),
            glyph.pixels(),
        );
        indices.push(*by_pixels.entry(key).or_insert(i));
    }
    (by_pixels.len() != glyphs.len()).then_some(indices)
}

fn pack(
    glyphs: &[RuntimeGlyphBitmap],
    max_dimension: u32,
    has_rects: bool,
    originals: &[usize],
) -> Result<Packing, String> {
    let mut total_area = u64::from(has_rects);
    let mut max_width = 1_u32;
    for (i, glyph) in glyphs.iter().enumerate() {
        if originals.get(i).is_some_and(|index| *index != i) {
            continue;
        }
        let pixel_count = u64::from(glyph.width_px())
            .checked_mul(u64::from(glyph.height_px()))
            .ok_or_else(|| "WGPU glyph atlas area 계산이 넘쳤습니다".to_owned())?;
        total_area = total_area
            .checked_add(pixel_count)
            .ok_or_else(|| "WGPU glyph atlas 전체 면적 계산이 넘쳤습니다".to_owned())?;
        max_width = max_width.max(glyph.width_px());
    }
    if max_width > max_dimension {
        return Err(format!(
            "runtime glyph 폭이 device texture 제한을 넘었습니다: {max_width}>{max_dimension}"
        ));
    }
    let desired_width = (total_area as f64).sqrt().ceil() as u64;
    let atlas_width = u64::from(max_width)
        .max(desired_width)
        .min(u64::from(max_dimension)) as u32;
    let mut placements = Vec::new();
    placements
        .try_reserve_exact(glyphs.len())
        .map_err(|_| "WGPU glyph atlas 배치 목록을 할당하지 못했습니다".to_owned())?;
    let mut cursor_x = u32::from(has_rects);
    let mut cursor_y = 0_u32;
    let mut row_height = u32::from(has_rects);
    for (i, glyph) in glyphs.iter().enumerate() {
        if let Some(&index) = originals.get(i)
            && index != i
        {
            placements.push(placements[index]);
            continue;
        }
        if cursor_x
            .checked_add(glyph.width_px())
            .is_none_or(|right| right > atlas_width)
        {
            cursor_y = cursor_y
                .checked_add(row_height)
                .ok_or_else(|| "WGPU glyph atlas 높이 계산이 넘쳤습니다".to_owned())?;
            cursor_x = 0;
            row_height = 0;
        }
        if cursor_y
            .checked_add(glyph.height_px())
            .is_none_or(|bottom| bottom > max_dimension)
        {
            return Err("runtime glyph atlas가 device texture 높이 제한을 넘었습니다".to_owned());
        }
        placements.push((cursor_x, cursor_y));
        cursor_x += glyph.width_px();
        row_height = row_height.max(glyph.height_px());
    }
    let atlas_height = cursor_y
        .checked_add(row_height)
        .filter(|height| *height > 0)
        .ok_or_else(|| "WGPU glyph atlas 높이가 유효하지 않습니다".to_owned())?;
    Ok(Packing {
        width: atlas_width,
        height: atlas_height,
        placements,
    })
}

pub(super) fn build_mask_atlas(
    text: &RuntimeRenderText,
    max_dimension: u32,
) -> Result<Option<MaskAtlasData>, String> {
    let glyphs = text.glyphs();
    // 그러데이션만 있는 문단도 그릴 차례를 정할 자리가 필요하다.
    let has_rects = !text.rects().is_empty() || !text.backgrounds().is_empty();
    if glyphs.is_empty() && !has_rects {
        return Ok(None);
    }
    // 중복을 빼서 폭을 줄이면 오히려 행의 높이가 커질 수 있다. 실제 픽셀은 더 작은 쪽만 만든다.
    let full = pack(glyphs, max_dimension, has_rects, &[]);
    let mut originals = original_indices(glyphs).unwrap_or_default();
    let compact = (!originals.is_empty())
        .then(|| pack(glyphs, max_dimension, has_rects, &originals).ok())
        .flatten();
    let packed = match compact {
        Some(candidate) if candidate.area() <= full.as_ref().map_or(u64::MAX, Packing::area) => {
            candidate
        }
        _ => {
            originals.clear();
            full?
        }
    };
    let Packing {
        width: atlas_width,
        height: atlas_height,
        placements,
    } = packed;
    let solid = has_rects.then_some((0, 0));
    let rgba = glyphs.iter().any(|glyph| glyph.is_rgba());
    let channels = if rgba { 4 } else { 1 };
    let byte_len = u64::from(atlas_width)
        .checked_mul(u64::from(atlas_height))
        .and_then(|count| count.checked_mul(channels as u64))
        .and_then(|bytes| usize::try_from(bytes).ok())
        .filter(|bytes| *bytes <= MAX_GLYPH_ATLAS_BYTES)
        .ok_or_else(|| "runtime glyph atlas가 64 MiB 한도를 넘었습니다".to_owned())?;
    let mut pixels = Vec::new();
    pixels
        .try_reserve_exact(byte_len)
        .map_err(|_| "WGPU glyph atlas pixel buffer를 할당하지 못했습니다".to_owned())?;
    pixels.resize(byte_len, 0);
    if has_rects {
        pixels[..channels].fill(u8::MAX);
    }
    for (i, (glyph, (x, y))) in glyphs.iter().zip(&placements).enumerate() {
        if originals.get(i).is_some_and(|index| *index != i) {
            continue;
        }
        let glyph_width = usize::try_from(glyph.width_px())
            .map_err(|_| "runtime glyph 폭이 host 크기로 변환되지 않습니다".to_owned())?;
        let atlas_width = usize::try_from(atlas_width)
            .map_err(|_| "runtime glyph atlas 폭이 host 크기로 변환되지 않습니다".to_owned())?;
        let y = usize::try_from(*y)
            .map_err(|_| "runtime glyph atlas y 좌표가 host 크기로 변환되지 않습니다".to_owned())?;
        let x = usize::try_from(*x)
            .map_err(|_| "runtime glyph atlas x 좌표가 host 크기로 변환되지 않습니다".to_owned())?;
        let stride = if glyph.is_rgba() { 4 } else { 1 };
        let rows = glyph.pixels().chunks_exact(stride * glyph_width);
        for (row, source) in rows.enumerate() {
            let start = ((y + row) * atlas_width + x) * channels;
            let dst = &mut pixels[start..start + glyph_width * channels];
            if channels == stride {
                dst.copy_from_slice(source);
            } else {
                // 색 글자와 섞이면 흰색 픽셀의 알파에 마스크를 보존한다.
                for (pixel, alpha) in dst.as_chunks_mut::<4>().0.iter_mut().zip(source) {
                    pixel.copy_from_slice(&[255, 255, 255, *alpha]);
                }
            }
        }
    }
    Ok(Some(MaskAtlasData {
        width: atlas_width,
        height: atlas_height,
        placements,
        solid,
        pixels,
        rgba,
    }))
}

pub(super) fn create_gpu_atlas(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    layout: &wgpu::BindGroupLayout,
    sampler: &wgpu::Sampler,
    atlas: &MaskAtlasData,
    srgb: bool,
) -> Result<GpuGlyphAtlas, String> {
    let out_of_memory_scope = device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
    let validation_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("spinon-runtime-glyph-mask-atlas"),
        size: wgpu::Extent3d {
            width: atlas.width,
            height: atlas.height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: match (atlas.rgba, srgb) {
            (false, _) => wgpu::TextureFormat::R8Unorm,
            (true, true) => wgpu::TextureFormat::Rgba8UnormSrgb,
            (true, false) => wgpu::TextureFormat::Rgba8Unorm,
        },
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("spinon-runtime-glyph-atlas-bind-group"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
        ],
    });
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &atlas.pixels,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(atlas.width * if atlas.rgba { 4 } else { 1 }),
            rows_per_image: Some(atlas.height),
        },
        wgpu::Extent3d {
            width: atlas.width,
            height: atlas.height,
            depth_or_array_layers: 1,
        },
    );
    if let Some(error) = pollster::block_on(validation_scope.pop()) {
        let _ = pollster::block_on(out_of_memory_scope.pop());
        return Err(format!("WGPU glyph atlas 검증 실패: {error}"));
    }
    if let Some(error) = pollster::block_on(out_of_memory_scope.pop()) {
        return Err(format!("WGPU glyph atlas 할당 실패: {error}"));
    }
    Ok(GpuGlyphAtlas {
        _texture: texture,
        bind_group,
        byte_len: atlas.pixels.len(),
    })
}
