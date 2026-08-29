//! Representation-only renderer. It neither receives input nor advances simulation.
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};
use liquid_light_gpu::GpuContext;
use liquid_light_sim::RenderRepresentation;
use wgpu::util::DeviceExt;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct PreviewUniform {
    time: f32,
    impulse: f32,
    seed: f32,
    _pad: f32,
    tilt: [f32; 2],
    resolution: [f32; 2],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct PlateVertex {
    position: [f32; 3],
    uv: [f32; 2],
    _pad: f32,
}
impl PlateVertex {
    const ATTRS: [wgpu::VertexAttribute; 2] =
        wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2];
    fn layout() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Self>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &Self::ATTRS,
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct PlateUniform {
    mvp: [[f32; 4]; 4],
    time_speed: [f32; 4],
}

struct DrawResources {
    pipeline: wgpu::RenderPipeline,
    bind_group: wgpu::BindGroup,
    uniform: wgpu::Buffer,
}
pub struct Renderer {
    analytic: DrawResources,
    plate: DrawResources,
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
}

fn resources(
    gpu: &GpuContext,
    label: &'static str,
    shader_source: &'static str,
    size: u64,
    visibility: wgpu::ShaderStages,
    vertex_layout: &[Option<wgpu::VertexBufferLayout<'static>>],
    depth: bool,
) -> DrawResources {
    let uniform = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let bind_layout = gpu
        .device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some(label),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
    let bind_group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some(label),
        layout: &bind_layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: uniform.as_entire_binding(),
        }],
    });
    let layout = gpu
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(label),
            bind_group_layouts: &[Some(&bind_layout)],
            immediate_size: 0,
        });
    let shader = gpu
        .device
        .create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(label),
            source: wgpu::ShaderSource::Wgsl(shader_source.into()),
        });
    let pipeline = gpu
        .device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: vertex_layout,
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: gpu.config.format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: depth.then_some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
    DrawResources {
        pipeline,
        bind_group,
        uniform,
    }
}
impl Renderer {
    pub fn new(gpu: &GpuContext) -> Self {
        let analytic = resources(
            gpu,
            "analytic preview; not a fluid solver",
            include_str!("../../../shaders/preview.wgsl"),
            std::mem::size_of::<PreviewUniform>() as u64,
            wgpu::ShaderStages::FRAGMENT,
            &[],
            false,
        );
        let plate = resources(
            gpu,
            "deterministic kinematic plate preview",
            include_str!("../../../shaders/plate.wgsl"),
            std::mem::size_of::<PlateUniform>() as u64,
            wgpu::ShaderStages::VERTEX_FRAGMENT,
            &[Some(PlateVertex::layout())],
            true,
        );
        let data = [
            PlateVertex {
                position: [-0.8, -0.5, 0.0],
                uv: [0.0, 1.0],
                _pad: 0.0,
            },
            PlateVertex {
                position: [0.8, -0.5, 0.0],
                uv: [1.0, 1.0],
                _pad: 0.0,
            },
            PlateVertex {
                position: [0.8, 0.5, 0.0],
                uv: [1.0, 0.0],
                _pad: 0.0,
            },
            PlateVertex {
                position: [-0.8, 0.5, 0.0],
                uv: [0.0, 0.0],
                _pad: 0.0,
            },
        ];
        let vertices = gpu
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("plate vertices"),
                contents: bytemuck::cast_slice(&data),
                usage: wgpu::BufferUsages::VERTEX,
            });
        let indices = gpu
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("plate indices"),
                contents: bytemuck::cast_slice(&[0_u16, 1, 2, 0, 2, 3]),
                usage: wgpu::BufferUsages::INDEX,
            });
        tracing::info!(
            "analytic and interactive plate pipelines created; neither is a fluid solver"
        );
        Self {
            analytic,
            plate,
            vertices,
            indices,
        }
    }
    #[allow(clippy::cast_precision_loss)]
    pub fn render(
        &self,
        gpu: &GpuContext,
        view: &wgpu::TextureView,
        representation: RenderRepresentation,
    ) {
        let depth = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("plate depth"),
            size: wgpu::Extent3d {
                width: gpu.config.width,
                height: gpu.config.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let depth_view = depth.create_view(&wgpu::TextureViewDescriptor::default());
        match representation {
            RenderRepresentation::AnalyticPreview(f) => gpu.queue.write_buffer(
                &self.analytic.uniform,
                0,
                bytemuck::bytes_of(&PreviewUniform {
                    time: f.interpolated_time_s,
                    impulse: f.impulse_envelope,
                    seed: (f.seed % 65536) as f32,
                    _pad: 0.0,
                    tilt: f.tilt,
                    resolution: [gpu.config.width as f32, gpu.config.height as f32],
                }),
            ),
            RenderRepresentation::InteractivePlate(f) => gpu.queue.write_buffer(
                &self.plate.uniform,
                0,
                bytemuck::bytes_of(&PlateUniform {
                    mvp: plate_mvp(gpu.config.width, gpu.config.height, f.pitch, f.yaw)
                        .to_cols_array_2d(),
                    time_speed: [f.interpolated_time_s, f.angular_speed, 0.0, 0.0],
                }),
            ),
        }
        let mut encoder = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("preview encoder"),
            });
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("preview pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.004,
                        g: 0.006,
                        b: 0.012,
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &depth_view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        match representation {
            RenderRepresentation::AnalyticPreview(_) => {
                pass.set_pipeline(&self.analytic.pipeline);
                pass.set_bind_group(0, &self.analytic.bind_group, &[]);
                pass.draw(0..3, 0..1);
            }
            RenderRepresentation::InteractivePlate(_) => {
                pass.set_pipeline(&self.plate.pipeline);
                pass.set_bind_group(0, &self.plate.bind_group, &[]);
                pass.set_vertex_buffer(0, self.vertices.slice(..));
                pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint16);
                pass.draw_indexed(0..6, 0, 0..1);
            }
        }
        drop(pass);
        gpu.queue.submit(Some(encoder.finish()));
    }
}
#[must_use]
#[allow(clippy::cast_precision_loss)] // Viewport dimensions are bounded GPU sizes represented in f32 matrices.
pub fn plate_mvp(width: u32, height: u32, pitch: f32, yaw: f32) -> Mat4 {
    let aspect = width.max(1) as f32 / height.max(1) as f32;
    glam::camera::rh::proj::directx::perspective(50.0_f32.to_radians(), aspect, 0.1, 100.0)
        * glam::camera::rh::view::look_at_mat4(Vec3::new(0.0, 0.0, 3.0), Vec3::ZERO, Vec3::Y)
        * Mat4::from_rotation_y(yaw)
        * Mat4::from_rotation_x(pitch)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shaders_parse() {
        for s in [
            include_str!("../../../shaders/preview.wgsl"),
            include_str!("../../../shaders/plate.wgsl"),
        ] {
            naga::front::wgsl::parse_str(s).unwrap();
        }
    }
    #[test]
    fn layouts_and_projection() {
        assert_eq!(std::mem::size_of::<PlateVertex>(), 24);
        assert_eq!(std::mem::size_of::<PlateUniform>(), 80);
        assert!(plate_mvp(0, 0, 0.2, -0.4).is_finite());
        assert_ne!(plate_mvp(1280, 720, 0., 0.), plate_mvp(720, 1280, 0., 0.));
    }
}
