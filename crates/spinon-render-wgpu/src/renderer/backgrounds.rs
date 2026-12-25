use std::ops::Range;

use bytemuck::cast_slice;
use spinon_render::RuntimeRenderSnapshot;
use wgpu::util::DeviceExt;

use crate::geometry::{BackgroundGeometry, BackgroundVertex, ColorEncoding};

const BACKGROUND_SHADER: &str = include_str!("background.wgsl");
/// 층과 색을 담는 텍스처의 너비입니다. 모든 기기가 받는 크기보다 작습니다.
const VALUES_WIDTH: u32 = 1024;

/// 상자의 배경에 놓은 그러데이션을 그립니다. 그러데이션이 있는 장면에서만 버퍼를 만듭니다.
pub(crate) struct BackgroundRenderer {
    pipeline: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    settings: wgpu::Buffer,
}

/// 한 장면의 배경입니다.
pub(crate) struct PreparedBackgrounds {
    pipeline: wgpu::RenderPipeline,
    geometry: BackgroundGeometry,
    vertices: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
}

impl BackgroundRenderer {
    pub(crate) fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("spinon-runtime-background-bind-group-layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("spinon-runtime-background-pipeline-layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("spinon-runtime-background-shader"),
            source: wgpu::ShaderSource::Wgsl(BACKGROUND_SHADER.into()),
        });
        const ATTRIBUTES: [wgpu::VertexAttribute; 4] = wgpu::vertex_attr_array![
            0 => Float32x2, 1 => Float32, 2 => Float32x2, 3 => Uint32x2
        ];
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("spinon-runtime-background-pipeline"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_background"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<BackgroundVertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &ATTRIBUTES,
                })],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_background"),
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
        let is_linear = super::color_encoding(format) == ColorEncoding::Linear;
        let settings = [
            f32::from(u8::from(is_linear)),
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
        ];
        let settings = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("spinon-runtime-background-settings"),
            contents: cast_slice(&settings),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        Self {
            pipeline,
            bind_group_layout,
            settings,
        }
    }

    /// 화면에 보이는 그러데이션이 없으면 `None`입니다.
    pub(crate) fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        scene: &RuntimeRenderSnapshot,
        size: [u32; 2],
    ) -> Result<Option<PreparedBackgrounds>, String> {
        if !scene.has_backgrounds() {
            return Ok(None);
        }
        let mut geometry = BackgroundGeometry::build(scene, size)?;
        if geometry.vertices.is_empty() {
            return Ok(None);
        }
        let mut values = std::mem::take(&mut geometry.values);
        values.resize(
            values.len().next_multiple_of(VALUES_WIDTH as usize),
            [0.0; 4],
        );
        let rows = u32::try_from(values.len())
            .map_err(|_| "배경의 값이 너무 많습니다".to_owned())?
            / VALUES_WIDTH;
        if rows > device.limits().max_texture_dimension_2d {
            return Err("배경의 값이 텍스처의 한도를 넘었습니다".to_owned());
        }
        let texture = device.create_texture_with_data(
            queue,
            &wgpu::TextureDescriptor {
                label: Some("spinon-runtime-background-values"),
                size: wgpu::Extent3d {
                    width: VALUES_WIDTH,
                    height: rows,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba32Float,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
            wgpu::util::TextureDataOrder::LayerMajor,
            cast_slice(&values),
        );
        let vertices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("spinon-runtime-background-vertices"),
            contents: cast_slice(&geometry.vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("spinon-runtime-background-bind-group"),
            layout: &self.bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: self.settings.as_entire_binding(),
                },
            ],
        });
        Ok(Some(PreparedBackgrounds {
            pipeline: self.pipeline.clone(),
            geometry,
            vertices,
            bind_group,
        }))
    }
}

impl PreparedBackgrounds {
    pub(crate) fn draw(&self, pass: &mut wgpu::RenderPass<'_>, box_index: usize) {
        self.draw_range(pass, self.geometry.vertices_for_box(box_index));
    }

    /// 문단의 글자 사이에 놓은 `number`번째 그러데이션을 그립니다.
    pub(crate) fn draw_in_text(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        text_index: usize,
        number: usize,
    ) {
        self.draw_range(pass, self.geometry.vertices_in_text(text_index, number));
    }

    fn draw_range(&self, pass: &mut wgpu::RenderPass<'_>, range: Range<u32>) {
        if range.is_empty() {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind_group, &[]);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.draw(range, 0..1);
    }
}
