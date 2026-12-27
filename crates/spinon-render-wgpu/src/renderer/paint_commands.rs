use bytemuck::cast_slice;
use spinon_render::{RuntimePaintCommand, RuntimeRenderSnapshot};
use wgpu::util::DeviceExt;

use crate::geometry::ColoredGeometry;
use crate::renderer::glyphs::{PreparedGlyphs, RuntimeGlyphRenderer};

use super::backgrounds::{BackgroundRenderer, PreparedBackgrounds};
use super::images::{PreparedImages, RuntimeImageRenderer};
use super::precise_compositor::{PreciseCompositor, PreciseSceneDraw};
use super::shadows::{PreparedShadows, ShadowRenderer};

mod pipeline;

use pipeline::create_group_composite_pipeline;

const MAX_OPACITY_GROUP_DEPTH: usize = 64;
const MAX_OPACITY_LAYER_BYTES: u64 = 256 * 1024 * 1024;

struct OpacityLayer {
    _texture: wgpu::Texture,
    view: wgpu::TextureView,
    size: (u32, u32),
}

struct BoxDrawResources<'a> {
    scene: &'a RuntimeRenderSnapshot,
    color_pipeline: &'a wgpu::RenderPipeline,
    vertex_buffer: &'a wgpu::Buffer,
    geometry: &'a ColoredGeometry,
    image_renderer: &'a RuntimeImageRenderer,
    prepared_images: &'a PreparedImages,
    glyph_renderer: &'a RuntimeGlyphRenderer,
    prepared_glyphs: &'a PreparedGlyphs,
    prepared_shadows: Option<&'a PreparedShadows>,
    prepared_backgrounds: Option<&'a PreparedBackgrounds>,
}

pub(crate) struct OpacityGroupRenderer {
    pipeline: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
    layers: Vec<OpacityLayer>,
    precise_compositor: Option<PreciseCompositor>,
    shadow_renderer: ShadowRenderer,
    background_renderer: BackgroundRenderer,
}

impl OpacityGroupRenderer {
    pub(crate) fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let (pipeline, bind_group_layout) = create_group_composite_pipeline(device, format);
        let precise_compositor = PreciseCompositor::try_new(device, format).ok();
        Self {
            pipeline,
            bind_group_layout,
            format,
            layers: Vec::new(),
            precise_compositor,
            shadow_renderer: ShadowRenderer::new(device, format),
            background_renderer: BackgroundRenderer::new(device, format),
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_scene(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        scene: &RuntimeRenderSnapshot,
        target: &wgpu::TextureView,
        width: u32,
        height: u32,
        color_pipeline: &wgpu::RenderPipeline,
        vertex_buffer: &wgpu::Buffer,
        geometry: &ColoredGeometry,
        image_renderer: &RuntimeImageRenderer,
        prepared_images: &PreparedImages,
        glyph_renderer: &RuntimeGlyphRenderer,
        prepared_glyphs: &PreparedGlyphs,
        clear_color: wgpu::Color,
    ) -> Result<usize, String> {
        let precise_draw = PreciseSceneDraw {
            scene,
            target,
            width,
            height,
            vertex_buffer,
            geometry,
            clear_color,
        };
        if let Some(precise_compositor) = self
            .precise_compositor
            .as_mut()
            .filter(|compositor| compositor.handles(&precise_draw))
            && let Ok(image_count) = precise_compositor.draw_scene(device, encoder, precise_draw)
        {
            return Ok(image_count);
        }
        let prepared_shadows = self
            .shadow_renderer
            .prepare(device, scene, [width, height])?;
        let prepared_backgrounds =
            self.background_renderer
                .prepare(device, queue, scene, [width, height])?;
        let draw_resources = BoxDrawResources {
            scene,
            color_pipeline,
            vertex_buffer,
            geometry,
            image_renderer,
            prepared_images,
            glyph_renderer,
            prepared_glyphs,
            prepared_shadows: prepared_shadows.as_ref(),
            prepared_backgrounds: prepared_backgrounds.as_ref(),
        };
        let max_group_depth = maximum_group_depth(scene.paint_commands());
        if max_group_depth > MAX_OPACITY_GROUP_DEPTH {
            return Err(format!(
                "opacity group 깊이가 지원 한도를 넘었습니다: {max_group_depth}"
            ));
        }
        let layer_bytes = u64::from(width)
            .checked_mul(u64::from(height))
            .and_then(|pixels| pixels.checked_mul(4))
            .and_then(|bytes| bytes.checked_mul(max_group_depth as u64))
            .ok_or_else(|| "opacity group layer 메모리 크기가 범위를 넘었습니다".to_owned())?;
        if layer_bytes > MAX_OPACITY_LAYER_BYTES {
            return Err(format!(
                "opacity group layer 메모리가 한도를 넘었습니다: {layer_bytes} bytes"
            ));
        }
        if max_group_depth == 0 {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("spinon-runtime-gpu-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(clear_color),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            return Ok(draw_commands_in_pass(&mut pass, &draw_resources));
        }

        self.ensure_layers(device, max_group_depth, width, height)?;
        {
            let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("spinon-runtime-gpu-root-clear"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(clear_color),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
        }

        // 스냅샷 검증에서 필터가 묶음을 닫기 직전에만 오도록 보장한다.
        let mut filters = Vec::new();
        let mut active_groups = Vec::with_capacity(max_group_depth);
        let mut image_draw_count = 0;
        // 이어서 그리는 상자와 글자는 한 번의 렌더 패스에 모은다.
        let is_draw = |command: &RuntimePaintCommand| {
            !matches!(
                command,
                RuntimePaintCommand::BeginGroup { .. }
                    | RuntimePaintCommand::FilterGroup(_)
                    | RuntimePaintCommand::FillGroup { .. }
                    | RuntimePaintCommand::EndGroup
            )
        };
        let runs = scene
            .paint_commands()
            .chunk_by(|a, b| is_draw(a) && is_draw(b));
        for commands in runs {
            match commands[0] {
                RuntimePaintCommand::BeginGroup { opacity } => {
                    let depth = active_groups.len();
                    clear_layer(encoder, &self.layers[depth].view, wgpu::Color::TRANSPARENT);
                    active_groups.push(opacity);
                }
                RuntimePaintCommand::FilterGroup(filter) => filters.push(filter),
                RuntimePaintCommand::FillGroup { color } => {
                    if let Some(depth) = active_groups.len().checked_sub(1) {
                        let layer = &self.layers[depth].view;
                        clear_layer(encoder, layer, premultiplied(color));
                    }
                }
                RuntimePaintCommand::DrawBox { .. }
                | RuntimePaintCommand::DrawImage { .. }
                | RuntimePaintCommand::DrawText { .. }
                | RuntimePaintCommand::DrawOutline { .. } => {
                    let destination = active_groups
                        .len()
                        .checked_sub(1)
                        .map_or(target, |depth| &self.layers[depth].view);
                    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some("spinon-runtime-opacity-group-child-pass"),
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view: destination,
                            depth_slice: None,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Load,
                                store: wgpu::StoreOp::Store,
                            },
                        })],
                        depth_stencil_attachment: None,
                        timestamp_writes: None,
                        occlusion_query_set: None,
                        multiview_mask: None,
                    });
                    for command in commands {
                        image_draw_count += draw_command(&mut pass, &draw_resources, *command);
                    }
                }
                RuntimePaintCommand::EndGroup => {
                    let Some(opacity) = active_groups.pop() else {
                        unreachable!("validated opacity-group commands must balance")
                    };
                    let depth = active_groups.len();
                    let source = &self.layers[depth].view;
                    let destination = if depth == 0 {
                        target
                    } else {
                        &self.layers[depth - 1].view
                    };
                    composite_layer(
                        device,
                        encoder,
                        &self.pipeline,
                        &self.bind_group_layout,
                        source,
                        destination,
                        (opacity, &filters),
                    );
                    filters.clear();
                }
            }
        }
        debug_assert!(active_groups.is_empty());
        Ok(image_draw_count)
    }

    fn ensure_layers(
        &mut self,
        device: &wgpu::Device,
        depth: usize,
        width: u32,
        height: u32,
    ) -> Result<(), String> {
        if self
            .layers
            .iter()
            .any(|layer| layer.size != (width, height))
        {
            self.layers.clear();
        }
        let missing = depth.saturating_sub(self.layers.len());
        if missing == 0 {
            self.layers.truncate(depth);
            return Ok(());
        }
        let mut new_layers = Vec::new();
        new_layers
            .try_reserve(missing)
            .map_err(|_| "opacity group layer 목록을 할당하지 못했습니다".to_owned())?;
        let out_of_memory_scope = device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
        let validation_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        for _ in 0..missing {
            new_layers.push(create_layer(device, self.format, width, height));
        }
        let validation_error = pollster::block_on(validation_scope.pop());
        let out_of_memory_error = pollster::block_on(out_of_memory_scope.pop());
        if let Some(error) = validation_error {
            return Err(format!("opacity group layer 검증 실패: {error:?}"));
        }
        if let Some(error) = out_of_memory_error {
            return Err(format!("opacity group layer 할당 실패: {error:?}"));
        }
        self.layers.extend(new_layers);
        self.layers.truncate(depth);
        Ok(())
    }
}

fn create_layer(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    width: u32,
    height: u32,
) -> OpacityLayer {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("spinon-runtime-opacity-group-layer"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    OpacityLayer {
        _texture: texture,
        view,
        size: (width, height),
    }
}

fn maximum_group_depth(commands: &[RuntimePaintCommand]) -> usize {
    let mut depth = 0_usize;
    let mut maximum = 0_usize;
    for command in commands {
        match command {
            RuntimePaintCommand::BeginGroup { .. } => {
                depth += 1;
                maximum = maximum.max(depth);
            }
            RuntimePaintCommand::EndGroup => depth -= 1,
            RuntimePaintCommand::FilterGroup(_)
            | RuntimePaintCommand::FillGroup { .. }
            | RuntimePaintCommand::DrawBox { .. }
            | RuntimePaintCommand::DrawImage { .. }
            | RuntimePaintCommand::DrawText { .. }
            | RuntimePaintCommand::DrawOutline { .. } => {}
        }
    }
    maximum
}

fn draw_commands_in_pass<'pass>(
    pass: &mut wgpu::RenderPass<'pass>,
    resources: &'pass BoxDrawResources<'pass>,
) -> usize {
    resources
        .scene
        .paint_commands()
        .iter()
        .map(|command| draw_command(pass, resources, *command))
        .sum()
}

/// 상자, 이미지 또는 글자 하나를 그리고 실제로 그린 이미지 수를 반환합니다.
fn draw_command<'pass>(
    pass: &mut wgpu::RenderPass<'pass>,
    resources: &'pass BoxDrawResources<'pass>,
    command: RuntimePaintCommand,
) -> usize {
    match command {
        RuntimePaintCommand::DrawBox { index } => {
            let draw_shadows = |pass: &mut wgpu::RenderPass<'pass>, is_inset| {
                if let Some(shadows) = resources.prepared_shadows {
                    shadows.draw(pass, index, is_inset);
                }
            };
            // 안쪽 그림자는 테두리의 안쪽만 덮으므로 테두리보다 나중에 그려도 된다.
            draw_shadows(pass, false);
            let [background, border] = resources.geometry.layers_for_box(index);
            draw_colored(pass, resources, background);
            if let Some(backgrounds) = resources.prepared_backgrounds {
                backgrounds.draw(pass, index);
            }
            draw_colored(pass, resources, border);
            draw_shadows(pass, true);
            0
        }
        RuntimePaintCommand::DrawImage { index } => usize::from(
            resources
                .image_renderer
                .draw_image(pass, resources.prepared_images, index),
        ),
        RuntimePaintCommand::DrawText { index } => {
            resources.glyph_renderer.draw_text(
                pass,
                resources.prepared_glyphs,
                resources.prepared_backgrounds,
                index,
            );
            0
        }
        RuntimePaintCommand::DrawOutline { index } => {
            draw_colored(pass, resources, resources.geometry.outline(index));
            0
        }
        RuntimePaintCommand::BeginGroup { .. }
        | RuntimePaintCommand::FilterGroup(_)
        | RuntimePaintCommand::FillGroup { .. }
        | RuntimePaintCommand::EndGroup => 0,
    }
}

fn draw_colored<'pass>(
    pass: &mut wgpu::RenderPass<'pass>,
    resources: &'pass BoxDrawResources<'pass>,
    range: std::ops::Range<u32>,
) {
    if !range.is_empty() {
        pass.set_pipeline(resources.color_pipeline);
        pass.set_vertex_buffer(0, resources.vertex_buffer.slice(..));
        pass.draw(range, 0..1);
    }
}

/// 묶음의 색에는 불투명도를 미리 곱해 둔다.
pub(super) fn premultiplied(color: spinon_render::RuntimeSrgbColor) -> wgpu::Color {
    let alpha = f64::from(color.alpha());
    wgpu::Color {
        r: f64::from(color.red()) * alpha,
        g: f64::from(color.green()) * alpha,
        b: f64::from(color.blue()) * alpha,
        a: alpha,
    }
}

fn clear_layer(encoder: &mut wgpu::CommandEncoder, target: &wgpu::TextureView, color: wgpu::Color) {
    let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("spinon-runtime-opacity-group-clear"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: target,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(color),
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
}

fn composite_layer(
    device: &wgpu::Device,
    encoder: &mut wgpu::CommandEncoder,
    pipeline: &wgpu::RenderPipeline,
    bind_group_layout: &wgpu::BindGroupLayout,
    source: &wgpu::TextureView,
    target: &wgpu::TextureView,
    (opacity, filters): (f32, &[spinon_render::ColorFilter]),
) {
    // 첫 줄에는 불투명도와 행렬 개수, 그 뒤로 색상 함수마다 세 줄을 쓴다.
    let mut uniform_values = [[0.0_f32; 4]; 1 + 3 * spinon_render::ColorFilter::MAX_COUNT];
    uniform_values[0][0] = opacity;
    let mut next = 1;
    for &filter in filters {
        if let spinon_render::ColorFilter::Opacity(factor) = filter {
            uniform_values[0][0] *= factor;
        } else {
            uniform_values[next..next + 3].copy_from_slice(&spinon_render::color_matrix(filter));
            uniform_values[0][1] += 1.;
            next += 3;
        }
    }
    let uniform = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("spinon-runtime-opacity-group-uniform"),
        contents: cast_slice(&uniform_values),
        usage: wgpu::BufferUsages::UNIFORM,
    });
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("spinon-runtime-opacity-group-bind-group"),
        layout: bind_group_layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(source),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: uniform.as_entire_binding(),
            },
        ],
    });
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("spinon-runtime-opacity-group-composite"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: target,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Load,
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, &bind_group, &[]);
    pass.draw(0..3, 0..1);
}
