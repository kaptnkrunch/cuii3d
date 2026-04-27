//! Post-Processing Composite Pass
//!
//! Orchestrates all post-processing effects: HDR → Bloom → Tonemap → FXAA → Vignette → Output
//! MF01 from MISSING_FEATURES.md

use bytemuck::{Pod, Zeroable};
use std::sync::Arc;
use wgpu::{
    BindGroup, BindGroupLayout, Device, Queue, RenderPass, RenderPipeline, TextureFormat,
    TextureView,
};

use super::{TonemapCurve, COMPOSITE_SHADER};

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct CompositeUniforms {
    pub bloom_intensity: f32,
    pub exposure: f32,
    pub tone_mapping: u32,
    pub vignette_radius: f32,
    pub vignette_smoothness: f32,
    pub vignette_intensity: f32,
    pub _pad: [f32; 2],
}

pub struct CompositeRenderer {
    pipeline: RenderPipeline,
    bind_group_layout: BindGroupLayout,
    uniform_buffer: wgpu::Buffer,
    cached_bind_group: Option<BindGroup>,
    cached_hdr_view: Option<Arc<TextureView>>,
    cached_bloom_view: Option<Arc<TextureView>>,
}

impl CompositeRenderer {
    pub fn new(device: &Device, surface_format: TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("composite"),
            source: wgpu::ShaderSource::Wgsl(COMPOSITE_SHADER.into()),
        });

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("composite_bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("composite_pl"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("composite_pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: surface_format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Cw,
                cull_mode: None,
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview_mask: None,
            cache: None,
        });

        let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("composite_uniforms"),
            size: std::mem::size_of::<CompositeUniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        Self {
            pipeline,
            bind_group_layout,
            uniform_buffer,
            cached_bind_group: None,
            cached_hdr_view: None,
            cached_bloom_view: None,
        }
    }

    pub fn get_or_create_bind_group(
        &mut self,
        device: &Device,
        hdr_view: Arc<TextureView>,
        bloom_view: Arc<TextureView>,
        sampler: &wgpu::Sampler,
    ) -> BindGroup {
        let needs_update = self.cached_bind_group.is_none()
            || self.cached_hdr_view.as_ref().map_or(true, |v| !Arc::ptr_eq(v, &hdr_view))
            || self.cached_bloom_view.as_ref().map_or(true, |v| !Arc::ptr_eq(v, &bloom_view));

        if needs_update {
            let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("composite_bg"),
                layout: &self.bind_group_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: self.uniform_buffer.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&hdr_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::TextureView(&bloom_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: wgpu::BindingResource::Sampler(sampler),
                    },
                ],
            });
            self.cached_bind_group = Some(bg);
            self.cached_hdr_view = Some(hdr_view);
            self.cached_bloom_view = Some(bloom_view);
        }

        self.cached_bind_group.as_ref().unwrap().clone()
    }

    pub fn update_uniforms(&self, queue: &Queue, uniforms: CompositeUniforms) {
        queue.write_buffer(&self.uniform_buffer, 0, bytemuck::cast_slice(&[uniforms]));
    }

    pub fn render<'a>(&'a self, render_pass: &mut RenderPass<'a>, bind_group: &'a BindGroup) {
        render_pass.set_pipeline(&self.pipeline);
        render_pass.set_bind_group(0, bind_group, &[]);
        render_pass.draw(0..6, 0..1);
    }
}

/// Composite configuration
#[derive(Debug, Clone)]
pub struct CompositeConfig {
    pub bloom_intensity: f32,
    pub exposure: f32,
    pub tone_mapping: TonemapCurve,
    pub vignette_radius: f32,
    pub vignette_smoothness: f32,
    pub vignette_intensity: f32,
}

impl Default for CompositeConfig {
    fn default() -> Self {
        Self {
            bloom_intensity: 1.0,
            exposure: 1.0,
            tone_mapping: TonemapCurve::Aces,
            vignette_radius: 0.3,
            vignette_smoothness: 0.5,
            vignette_intensity: 0.5,
        }
    }
}

impl From<CompositeConfig> for CompositeUniforms {
    fn from(config: CompositeConfig) -> Self {
        Self {
            bloom_intensity: config.bloom_intensity,
            exposure: config.exposure,
            tone_mapping: match config.tone_mapping {
                TonemapCurve::None => 0,
                TonemapCurve::Aces => 1,
                TonemapCurve::Reinhard => 2,
                TonemapCurve::Filmic => 3,
            },
            vignette_radius: config.vignette_radius,
            vignette_smoothness: config.vignette_smoothness,
            vignette_intensity: config.vignette_intensity,
            _pad: [0.0; 2],
        }
    }
}
