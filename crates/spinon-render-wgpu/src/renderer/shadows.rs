use std::num::NonZeroU64;

use bytemuck::cast_slice;
use spinon_render::RuntimeRenderSnapshot;
use wgpu::util::DeviceExt;

use crate::geometry::{
    ColorEncoding, ShadowGeometry, ShadowUniform, ShadowVertex, build_shadow_geometry,
};

const SHADOW_SHADER: &str = include_str!("shadow.wgsl");
const UNIFORM_BYTES: usize = std::mem::size_of::<ShadowUniform>();

/// 상자의 그림자를 그립니다. 그림자가 있는 장면에서만 버퍼를 만듭니다.
pub(crate) struct ShadowRenderer {
    pipeline: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    color_encoding: ColorEncoding,
}

/// 한 장면의 그림자입니다.
pub(crate) struct PreparedShadows {
    pipeline: wgpu::RenderPipeline,
    geometry: ShadowGeometry,
    vertices: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    /// 그림자 하나의 값이 버퍼에서 차지하는 바이트 수
    stride: usize,
}

impl ShadowRenderer {
    pub(crate) fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("spinon-runtime-shadow-bind-group-layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: NonZeroU64::new(UNIFORM_BYTES as u64),
                },
                count: None,
            }],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("spinon-runtime-shadow-pipeline-layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("spinon-runtime-shadow-shader"),
            source: wgpu::ShaderSource::Wgsl(SHADOW_SHADER.into()),
        });
        const ATTRIBUTES: [wgpu::VertexAttribute; 2] =
            wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32];
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("spinon-runtime-shadow-pipeline"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_shadow"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<ShadowVertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &ATTRIBUTES,
                })],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_shadow"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        Self {
            pipeline,
            bind_group_layout,
            color_encoding: super::color_encoding(format),
        }
    }

    /// 화면에 보이는 그림자가 없으면 `None`입니다.
    pub(crate) fn prepare(
        &self,
        device: &wgpu::Device,
        scene: &RuntimeRenderSnapshot,
        size: [u32; 2],
    ) -> Result<Option<PreparedShadows>, String> {
        if !scene.has_box_shadows() {
            return Ok(None);
        }
        let geometry = build_shadow_geometry(scene, size, self.color_encoding)?;
        if geometry.uniforms.is_empty() {
            return Ok(None);
        }
        let alignment = device.limits().min_uniform_buffer_offset_alignment as usize;
        let stride = UNIFORM_BYTES.next_multiple_of(alignment.max(1));
        let mut bytes = vec![0; stride * geometry.uniforms.len()];
        for (slot, uniform) in bytes.chunks_mut(stride).zip(&geometry.uniforms) {
            slot[..UNIFORM_BYTES].copy_from_slice(bytemuck::bytes_of(uniform));
        }
        let buffer = |label, contents: &[u8], usage| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(label),
                contents,
                usage,
            })
        };
        let uniforms = buffer(
            "spinon-runtime-shadow-uniforms",
            &bytes,
            wgpu::BufferUsages::UNIFORM,
        );
        let vertices = buffer(
            "spinon-runtime-shadow-vertices",
            cast_slice(&geometry.vertices),
            wgpu::BufferUsages::VERTEX,
        );
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("spinon-runtime-shadow-bind-group"),
            layout: &self.bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &uniforms,
                    offset: 0,
                    size: NonZeroU64::new(UNIFORM_BYTES as u64),
                }),
            }],
        });
        Ok(Some(PreparedShadows {
            pipeline: self.pipeline.clone(),
            geometry,
            vertices,
            bind_group,
            stride,
        }))
    }
}

impl PreparedShadows {
    /// 상자의 바깥이나 안쪽 그림자를 아래에 있는 것부터 그립니다.
    pub(crate) fn draw(&self, pass: &mut wgpu::RenderPass<'_>, box_index: usize, is_inset: bool) {
        for (index, range) in self.geometry.draws(box_index, is_inset) {
            // GPU 버퍼의 크기는 u32 범위를 넘지 않으므로 이 변환은 실패하지 않는다.
            let Ok(offset) = u32::try_from(index * self.stride) else {
                return;
            };
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bind_group, &[offset]);
            pass.set_vertex_buffer(0, self.vertices.slice(..));
            pass.draw(range, 0..1);
        }
    }
}
