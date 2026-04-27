//!
//! Tonemapping Module
//!
//! Provides configurable tone mapping operators for HDR rendering.
//! Supports ACES Filmic, Reinhard, and Filmic curve tone mapping.
//!

use bytemuck::{Pod, Zeroable};
use wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayout,
    BindingType, Device, RenderPipeline, ShaderModule, TextureFormat,
};
use crate::types::TonemapCurve;
use crate::post_process::utils::{create_post_process_bind_group_layout, create_post_process_pipeline};

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct TonemapUniforms {
    pub exposure: f32,
    pub curve: u32,
    pub padding: [f32; 2],
}

impl Default for TonemapUniforms {
    fn default() -> Self {
        Self {
            exposure: 1.0,
            curve: TonemapCurve::Aces as u32,
            padding: [0.0; 2],
        }
    }
}

pub struct Tonemapper {
    pub pipeline: RenderPipeline,
    pub bind_group: BindGroup,
    pub uniform_buffer: wgpu::Buffer,
}

impl Tonemapper {
    pub fn new(
        device: &Device,
        shader_module: &ShaderModule,
        bind_group_layout: &BindGroupLayout,
        output_format: TextureFormat,
    ) -> Self {
        let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Tonemap Uniform Buffer"),
            size: std::mem::size_of::<TonemapUniforms>() as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        // Create placeholder textures for required bindings
        let placeholder_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Tonemap Placeholder Texture"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let placeholder_view =
            placeholder_texture.create_view(&wgpu::TextureViewDescriptor::default());

        let sampler = crate::post_process::utils::create_post_process_sampler(device, "Tonemap Sampler");

        let bind_group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("Tonemap Bind Group"),
            layout: bind_group_layout,
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: &uniform_buffer,
                        offset: 0,
                        size: None,
                    }),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&placeholder_view),
                },
                BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&placeholder_view),
                },
                BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });

        let pipeline =
            create_tonemap_pipeline(device, shader_module, bind_group_layout, output_format);

        Self {
            pipeline,
            bind_group,
            uniform_buffer,
        }
    }

    pub fn update_uniforms(&self, queue: &wgpu::Queue, exposure: f32, curve: TonemapCurve) {
        let uniforms = TonemapUniforms {
            exposure,
            curve: curve as u32,
            padding: [0.0; 2],
        };
        queue.write_buffer(&self.uniform_buffer, 0, bytemuck::bytes_of(&uniforms));
    }
}

fn create_tonemap_pipeline(
    device: &Device,
    shader_module: &ShaderModule,
    bind_group_layout: &BindGroupLayout,
    output_format: TextureFormat,
) -> RenderPipeline {
       create_post_process_pipeline(
           device,
           "Tonemap Pipeline",
           shader_module,
           bind_group_layout,
           output_format,
           None,
           None,
       )
}

pub fn create_bind_group_layout(device: &Device) -> BindGroupLayout {
    create_post_process_bind_group_layout(device, "Tonemap Bind Group Layout")
}

pub const TONEMAP_SHADER: &str = include_str!("composite.wgsl");
