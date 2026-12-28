use std::{collections::HashMap, ops::Range, sync::Arc};

use bytemuck::{Pod, Zeroable};
use sha2::{Digest, Sha256};
use spinon_render::{
    CssClip, RuntimeRenderSnapshot, RuntimeRenderText, RuntimeRoundedMask, RuntimeSrgbColor,
    RuntimeTextStep, snap_text_origin, snap_to_pixel,
};

use super::backgrounds::PreparedBackgrounds;
use crate::geometry::CssToSurfaceMapping;

mod atlas;
use atlas::{GpuGlyphAtlas, MaskAtlasData, build_mask_atlas, create_gpu_atlas};

const GLYPH_SHADER: &str = include_str!("glyphs.wgsl");
pub(super) const MAX_GLYPH_ATLAS_BYTES: usize = 64 * 1024 * 1024;

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
struct GlyphVertex {
    position: [f32; 2],
    uv: [f32; 2],
    color: [f32; 4],
    rgba: u32,
}

#[derive(Default)]
struct GlyphGeometry {
    vertices: Vec<GlyphVertex>,
    ranges: Vec<Range<u32>>,
    cuts: Vec<Vec<u32>>,
    atlases: Vec<Option<Arc<GpuGlyphAtlas>>>,
}

pub(crate) struct PreparedGlyphs {
    ranges: Vec<Range<u32>>,
    /// 문단마다, 그러데이션을 그리기 전에 그릴 정점의 끝
    cuts: Vec<Vec<u32>>,
    atlases: Vec<Option<Arc<GpuGlyphAtlas>>>,
    batch_draw_count: usize,
}

impl PreparedGlyphs {
    pub(crate) fn batch_draw_count(&self) -> usize {
        self.batch_draw_count
    }
}

pub(crate) struct RuntimeGlyphRenderer {
    pipeline: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    vertex_buffer: wgpu::Buffer,
    vertex_capacity: u64,
    vertex_count: u32,
    encode_srgb_color: bool,
    cache: HashMap<[u8; 32], Arc<GpuGlyphAtlas>>,
    cache_bytes: usize,
}

impl RuntimeGlyphRenderer {
    pub(crate) fn new(
        device: &wgpu::Device,
        surface_format: wgpu::TextureFormat,
    ) -> Result<Self, String> {
        let out_of_memory_scope = device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
        let validation_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("spinon-runtime-glyph-bind-group-layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("spinon-runtime-glyph-pipeline-layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("spinon-runtime-glyph-shader"),
            source: wgpu::ShaderSource::Wgsl(GLYPH_SHADER.into()),
        });
        const ATTRIBUTES: [wgpu::VertexAttribute; 4] =
            wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4,3=>Uint32];
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("spinon-runtime-glyph-pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_glyph"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<GlyphVertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &ATTRIBUTES,
                })],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_glyph"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: surface_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("spinon-runtime-glyph-nearest-clamp-sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            lod_min_clamp: 0.0,
            lod_max_clamp: 0.0,
            compare: None,
            anisotropy_clamp: 1,
            border_color: None,
        });
        let vertex_capacity = std::mem::size_of::<GlyphVertex>() as u64;
        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("spinon-runtime-glyph-vertices"),
            size: vertex_capacity,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        if let Some(error) = pollster::block_on(validation_scope.pop()) {
            let _ = pollster::block_on(out_of_memory_scope.pop());
            return Err(format!("WGPU glyph pipeline 검증 실패: {error:?}"));
        }
        if let Some(error) = pollster::block_on(out_of_memory_scope.pop()) {
            return Err(format!("WGPU glyph pipeline 할당 실패: {error:?}"));
        }
        Ok(Self {
            pipeline,
            bind_group_layout,
            sampler,
            vertex_buffer,
            vertex_capacity,
            vertex_count: 0,
            encode_srgb_color: surface_format.is_srgb(),
            cache: HashMap::new(),
            cache_bytes: 0,
        })
    }

    pub(crate) fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        scene: Option<&RuntimeRenderSnapshot>,
        surface_width: u32,
        surface_height: u32,
    ) -> Result<PreparedGlyphs, String> {
        if surface_width == 0 || surface_height == 0 {
            return Err("WGPU glyph 표면 크기는 0보다 커야 합니다".to_owned());
        }
        let Some(scene) = scene else {
            self.vertex_count = 0;
            return Ok(PreparedGlyphs {
                ranges: Vec::new(),
                cuts: Vec::new(),
                atlases: Vec::new(),
                batch_draw_count: 0,
            });
        };
        let mapping = CssToSurfaceMapping::new(scene, surface_width, surface_height);
        let mut geometry = GlyphGeometry::default();
        geometry
            .vertices
            .try_reserve(scene.texts().len().saturating_mul(6))
            .map_err(|_| "WGPU glyph 정점 목록을 할당하지 못했습니다".to_owned())?;
        geometry
            .ranges
            .try_reserve_exact(scene.texts().len())
            .map_err(|_| "WGPU glyph draw 범위를 할당하지 못했습니다".to_owned())?;
        geometry
            .atlases
            .try_reserve_exact(scene.texts().len())
            .map_err(|_| "WGPU glyph atlas 목록을 할당하지 못했습니다".to_owned())?;

        let max_dimension = device.limits().max_texture_dimension_2d;
        for text in scene.texts() {
            let first_vertex = u32::try_from(geometry.vertices.len())
                .map_err(|_| "WGPU glyph vertex index가 범위를 넘었습니다".to_owned())?;
            let atlas_data = build_mask_atlas(text, max_dimension)?;
            let Some(atlas_data) = atlas_data else {
                geometry.atlases.push(None);
                geometry.cuts.push(Vec::new());
                geometry.ranges.push(first_vertex..first_vertex);
                continue;
            };
            let mut hasher = Sha256::new();
            hasher.update(atlas_data.width.to_le_bytes());
            hasher.update(atlas_data.height.to_le_bytes());
            hasher.update(&atlas_data.pixels);
            let atlas_key: [u8; 32] = hasher.finalize().into();
            let atlas = if let Some(atlas) = self.cache.get(&atlas_key) {
                Arc::clone(atlas)
            } else {
                let atlas = Arc::new(create_gpu_atlas(
                    device,
                    queue,
                    &self.bind_group_layout,
                    &self.sampler,
                    &atlas_data,
                    self.encode_srgb_color,
                )?);
                if self
                    .cache_bytes
                    .checked_add(atlas.byte_len)
                    .is_none_or(|bytes| bytes > MAX_GLYPH_ATLAS_BYTES)
                {
                    self.cache.clear();
                    self.cache_bytes = 0;
                }
                self.cache_bytes = self
                    .cache_bytes
                    .checked_add(atlas.byte_len)
                    .ok_or_else(|| "WGPU glyph atlas cache 크기가 넘쳤습니다".to_owned())?;
                self.cache.insert(atlas_key, Arc::clone(&atlas));
                atlas
            };
            let place = scene.text_place(text.node_id());
            let shown = place.shown_text(text);
            let cuts = append_text_vertices(
                &mut geometry.vertices,
                &shown,
                place.text_clip(&shown, mapping.surface_px_per_css().into()),
                &atlas_data,
                mapping.placed_text(place),
                self.encode_srgb_color,
            )?;
            let last_vertex = u32::try_from(geometry.vertices.len())
                .map_err(|_| "WGPU glyph vertex index가 범위를 넘었습니다".to_owned())?;
            geometry.ranges.push(first_vertex..last_vertex);
            geometry.cuts.push(cuts);
            geometry.atlases.push(Some(atlas));
        }
        self.upload_vertices(device, queue, &geometry.vertices)?;
        let batch_draw_count = geometry
            .ranges
            .iter()
            .filter(|range| !range.is_empty())
            .count();
        Ok(PreparedGlyphs {
            ranges: geometry.ranges,
            cuts: geometry.cuts,
            atlases: geometry.atlases,
            batch_draw_count,
        })
    }

    fn upload_vertices(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        vertices: &[GlyphVertex],
    ) -> Result<(), String> {
        self.vertex_count = u32::try_from(vertices.len())
            .map_err(|_| "WGPU glyph 정점 수가 범위를 넘었습니다".to_owned())?;
        if vertices.is_empty() {
            return Ok(());
        }
        let bytes = bytemuck::cast_slice(vertices);
        let required = u64::try_from(bytes.len())
            .map_err(|_| "WGPU glyph 정점 byte 수가 범위를 넘었습니다".to_owned())?;
        if required > self.vertex_capacity {
            let capacity = required
                .checked_next_power_of_two()
                .ok_or_else(|| "WGPU glyph 정점 buffer 용량이 넘쳤습니다".to_owned())?;
            let out_of_memory_scope = device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
            let validation_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
            let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("spinon-runtime-glyph-vertices"),
                size: capacity,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            if let Some(error) = pollster::block_on(validation_scope.pop()) {
                let _ = pollster::block_on(out_of_memory_scope.pop());
                return Err(format!("WGPU glyph vertex buffer 검증 실패: {error}"));
            }
            if let Some(error) = pollster::block_on(out_of_memory_scope.pop()) {
                return Err(format!("WGPU glyph vertex buffer 할당 실패: {error}"));
            }
            self.vertex_buffer = vertex_buffer;
            self.vertex_capacity = capacity;
        }
        queue.write_buffer(&self.vertex_buffer, 0, bytes);
        Ok(())
    }

    pub(crate) fn draw_text<'pass>(
        &'pass self,
        pass: &mut wgpu::RenderPass<'pass>,
        prepared: &'pass PreparedGlyphs,
        backgrounds: Option<&'pass PreparedBackgrounds>,
        index: usize,
    ) {
        let Some(range) = prepared.ranges.get(index) else {
            return;
        };
        let Some(Some(atlas)) = prepared.atlases.get(index) else {
            return;
        };
        let draw = |pass: &mut wgpu::RenderPass<'pass>, range: Range<u32>| {
            if range.is_empty() {
                return;
            }
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &atlas.bind_group, &[]);
            pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            pass.draw(range, 0..1);
        };
        let mut start = range.start;
        for (number, cut) in prepared.cuts[index].iter().enumerate() {
            draw(pass, start..*cut);
            if let Some(backgrounds) = backgrounds {
                backgrounds.draw_in_text(pass, index, number);
            }
            start = *cut;
        }
        draw(pass, start..range.end);
    }
}

/// 문단의 글자와 그 사이에 그리는 사각형을 그리는 순서대로 정점 목록에 넣고, 그러데이션을 그릴 자리를 정점의
/// 번호로 반환합니다.
fn append_text_vertices(
    vertices: &mut Vec<GlyphVertex>,
    text: &RuntimeRenderText,
    (clip, mask): (CssClip, RuntimeRoundedMask),
    atlas: &MaskAtlasData,
    mapping: CssToSurfaceMapping,
    encode_srgb_color: bool,
) -> Result<Vec<u32>, String> {
    let scale = f64::from(text.device_scale_factor());
    let (scale_x, scale_y) = mapping.surface_px_per_css();
    let (base_x, base_y) = (
        f64::from(text.origin_x_css_px()),
        f64::from(text.origin_y_css_px()),
    );
    let origin_x = snap_origin(base_x, scale, scale_x);
    let origin_y = snap_origin(base_y, scale, scale_y);
    let clip = QuadClip::new(clip, mask, mapping, atlas.rgba);
    let encode = |channel| {
        if encode_srgb_color {
            srgb_to_linear(channel)
        } else {
            channel
        }
    };
    let encode = |color: RuntimeSrgbColor| {
        [
            encode(color.red()),
            encode(color.green()),
            encode(color.blue()),
            color.alpha(),
        ]
    };
    let quads = text.glyphs().len().saturating_add(text.rects().len());
    vertices
        .try_reserve(quads.saturating_mul(6))
        .map_err(|_| "WGPU glyph 정점 목록을 늘리지 못했습니다".to_owned())?;
    let size = [f64::from(atlas.width), f64::from(atlas.height)];
    let mut cuts = Vec::with_capacity(text.backgrounds().len());
    for step in text.steps() {
        let glyph_index = match step {
            RuntimeTextStep::Background(_) => {
                let cut = u32::try_from(vertices.len());
                cuts.push(cut.map_err(|_| "WGPU glyph 정점 번호가 범위를 넘었습니다".to_owned())?);
                continue;
            }
            RuntimeTextStep::Rect(index) => {
                let rect = text.rects()[index];
                let (x, y) = atlas.solid.unwrap_or_default();
                // 사각형의 어디에서나 모두 덮인 픽셀 하나의 가운데를 읽는다.
                let uv = [
                    (f64::from(x) + 0.5) / size[0],
                    (f64::from(y) + 0.5) / size[1],
                ];
                let css = rect.rect_css_px();
                let (left, top) = (base_x + f64::from(css.x()), base_y + f64::from(css.y()));
                let quad = Quad {
                    left,
                    top,
                    right: left + f64::from(css.width()),
                    bottom: top + f64::from(css.height()),
                };
                if !quad.is_empty() {
                    clip.push(vertices, quad, encode(rect.color()), |_, _| uv)?;
                }
                continue;
            }
            RuntimeTextStep::Glyph(index) => index,
        };
        let glyph = &text.glyphs()[glyph_index];
        let (atlas_x, atlas_y) = atlas.placements[glyph_index];
        let left_px = i64::from(glyph.origin_x_px()) + i64::from(glyph.left_px());
        let top_px = i64::from(glyph.baseline_y_px()) + i64::from(glyph.top_px());
        let left = origin_x + left_px as f64 / scale;
        let top = origin_y + top_px as f64 / scale;
        let quad = Quad {
            left,
            top,
            right: left + f64::from(glyph.width_px()) / scale,
            bottom: top + f64::from(glyph.height_px()) / scale,
        };
        if !quad.is_finite() || quad.is_empty() {
            return Err(format!(
                "runtime glyph {}의 CSS 좌표가 유효하지 않습니다",
                text.node_id()
            ));
        }
        let glyph_color = text
            .glyph_colors()
            .and_then(|colors| colors.get(glyph_index).copied())
            .unwrap_or_else(|| text.color());
        let tint = if glyph.is_rgba() {
            [1.0, 1.0, 1.0, glyph_color.alpha()]
        } else {
            encode(glyph_color)
        };
        clip.push(vertices, quad, tint, |x, y| {
            [
                (f64::from(atlas_x) + (x - left) * scale) / size[0],
                (f64::from(atlas_y) + (y - top) * scale) / size[1],
            ]
        })?;
    }
    Ok(cuts)
}

/// CSS px로 나타낸 사각형입니다.
#[derive(Clone, Copy)]
struct Quad {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

impl Quad {
    fn is_finite(self) -> bool {
        [self.left, self.top, self.right, self.bottom]
            .into_iter()
            .all(f64::is_finite)
    }

    fn is_empty(self) -> bool {
        self.right <= self.left || self.bottom <= self.top
    }
}

/// 문단의 clip과 화면 안에 보이는 부분만 정점으로 만듭니다.
struct QuadClip {
    visible: Quad,
    rgba: bool,
    mask: RuntimeRoundedMask,
    mapping: CssToSurfaceMapping,
}

impl QuadClip {
    fn new(
        clip: CssClip,
        mask: RuntimeRoundedMask,
        mapping: CssToSurfaceMapping,
        rgba: bool,
    ) -> Self {
        let [left, top, right, bottom] = mapping.snapped_clip_css(clip);
        let screen = mapping.visible_css();
        let visible = Quad {
            left: left.max(screen[0]),
            top: top.max(screen[1]),
            right: right.min(screen[2]),
            bottom: bottom.min(screen[3]),
        };
        Self {
            visible,
            rgba,
            mask,
            mapping,
        }
    }

    /// `uv`는 CSS px 좌표에 해당하는 atlas 좌표를 반환합니다.
    fn push(
        &self,
        vertices: &mut Vec<GlyphVertex>,
        quad: Quad,
        color: [f32; 4],
        uv: impl Fn(f64, f64) -> [f64; 2],
    ) -> Result<(), String> {
        let quad = Quad {
            left: quad.left.max(self.visible.left),
            top: quad.top.max(self.visible.top),
            right: quad.right.min(self.visible.right),
            bottom: quad.bottom.min(self.visible.bottom),
        };
        if quad.is_empty() {
            return Ok(());
        }
        if self.mask.is_empty() {
            return self.push_visible(vertices, quad, color, &uv);
        }
        // 글자와 사각형의 끝은 픽셀에 맞춰져 있다.
        let (scale_x, scale_y) = self.mapping.surface_px_per_css();
        let edges = [
            quad.left * scale_x,
            quad.top * scale_y,
            quad.right * scale_x,
            quad.bottom * scale_y,
        ];
        for piece in self.mask.split(edges.map(snap_to_pixel)) {
            let [left, top, right, bottom] = piece.edges.map(f64::from);
            let quad = Quad {
                left: left / scale_x,
                top: top / scale_y,
                right: right / scale_x,
                bottom: bottom / scale_y,
            };
            let [red, green, blue, alpha] = color;
            let color = [red, green, blue, alpha * piece.coverage];
            self.push_visible(vertices, quad, color, &uv)?;
        }
        Ok(())
    }

    fn push_visible(
        &self,
        vertices: &mut Vec<GlyphVertex>,
        quad: Quad,
        color: [f32; 4],
        uv: &impl Fn(f64, f64) -> [f64; 2],
    ) -> Result<(), String> {
        let vertex = |x: f64, y: f64| -> Result<GlyphVertex, String> {
            let [u, v] = uv(x, y);
            Ok(GlyphVertex {
                position: [self.mapping.x_to_ndc(x)?, self.mapping.y_to_ndc(y)?],
                uv: [u as f32, v as f32],
                rgba: u32::from(self.rgba),
                color,
            })
        };
        let top_left = vertex(quad.left, quad.top)?;
        let top_right = vertex(quad.right, quad.top)?;
        let bottom_left = vertex(quad.left, quad.bottom)?;
        let bottom_right = vertex(quad.right, quad.bottom)?;
        vertices.extend_from_slice(&[
            top_left,
            bottom_left,
            top_right,
            top_right,
            bottom_left,
            bottom_right,
        ]);
        Ok(())
    }
}

/// 글자 원점을 표면의 픽셀 모서리에 맞춥니다.
///
/// 글자 모양은 표면과 같은 배율로 미리 그려 둔다. 원점이 반 픽셀에 걸리면 픽셀 중심이 두 texel의
/// 경계에 놓여 옆 글자의 줄을 읽거나 한 줄을 빠뜨린다. 배율이 다른 확대 화면에서는 원점을 그대로
/// 둔다.
fn snap_origin(origin_css_px: f64, raster_scale: f64, surface_scale: f64) -> f64 {
    const SAME_SCALE: f64 = 1.0e-4;
    if (surface_scale / raster_scale - 1.0).abs() > SAME_SCALE {
        return origin_css_px;
    }
    snap_text_origin(origin_css_px, surface_scale)
}

fn srgb_to_linear(encoded: f32) -> f32 {
    if encoded <= 0.04045 {
        encoded / 12.92
    } else {
        ((encoded + 0.055) / 1.055).powf(2.4)
    }
}

#[cfg(test)]
#[path = "glyphs_tests.rs"]
mod tests;
