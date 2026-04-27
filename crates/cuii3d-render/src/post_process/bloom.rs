//!
//! Bloom Effect Implementation
//!
//! Multi-pass bloom effect with:
//! - Brightness extraction (threshold > 1.0)
//! - Gaussian blur (2-pass: horizontal + vertical)
//! - Mipmap LOD for blur
//! - Additive blend with scene
//!
//! Usage:
//! ```rust,ignore
//! let mut bloom = BloomPipeline::new(&device, surface_format, width, height);
//!
//! // In render loop:
//! encoder.begin_render_pass(...); // scene render
//!
//! // Bloom passes (ping-pong between textures):
//! bloom.render_bright_pass(encoder, scene_view, &self.ping_pong_a.1);
//! bloom.render_blur_h_pass(encoder, &self.ping_pong_a.1, &self.blur_h.1);
//! bloom.render_blur_v_pass(encoder, &self.blur_h.1, &self.blur_v.1);
//! bloom.swap(); // Swap read/write textures
//! ```

use crate::memory_tracker::{ResourceTracker, ResourceType};
use bytemuck::{Pod, Zeroable};
use std::sync::Arc;
use wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayout, BindGroupLayoutDescriptor,
    BindGroupLayoutEntry, BindingType, BlendState, Buffer, BufferDescriptor, BufferUsages, Color,
    ColorTargetState, ColorWrites, Device, Extent3d, FragmentState, LoadOp,
    PipelineLayoutDescriptor, PrimitiveState, PrimitiveTopology, Queue, RenderPipeline,
    RenderPipelineDescriptor, ShaderModule, ShaderStages, Texture, TextureFormat, TextureUsages,
    TextureView, TextureViewDescriptor, VertexState,
};

/// Uniforms for the brightness extraction pass.
///
/// Defines the threshold for what is considered "bright" and the intensity of the bloom effect.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct ExtractUniforms {
    pub threshold: f32,
    pub intensity: f32,
    pub padding: [f32; 2],
}

impl Default for ExtractUniforms {
    fn default() -> Self {
        Self {
            threshold: 1.0,
            intensity: 1.0,
            padding: [0.0; 2],
        }
    }
}

/// Uniforms for the Gaussian blur passes.
///
/// Contains the blur direction, texel size for sampling, and the blur radius.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct BlurUniforms {
    pub direction: [f32; 2],
    pub texel_size: [f32; 2],
    pub radius: f32,
    pub pad: f32,
}

impl Default for BlurUniforms {
    fn default() -> Self {
        Self {
            direction: [1.0, 0.0],
            texel_size: [1.0, 1.0],
            radius: 4.0,
            pad: 0.0,
        }
    }
}

/// Brightness threshold for bloom extraction
pub const BLOOM_THRESHOLD: f32 = 1.0;

/// Bloom renderer that implements a multi-pass bloom effect.
///
/// The pipeline consists of a brightness extraction pass followed by a two-pass
/// Gaussian blur (horizontal then vertical) to create the glow effect.
pub struct BloomRenderer {
    /// Device reference for runtime bind group creation
    device: Arc<Device>,

    /// Brightness extraction target
    pub bright_texture: Arc<Texture>,
    pub bright_view: Arc<TextureView>,

    /// Horizontal blur target (ping)
    pub blur_h_texture: Arc<Texture>,
    pub blur_h_view: Arc<TextureView>,

    /// Vertical blur target (pong)
    pub blur_v_texture: Arc<Texture>,
    pub blur_v_view: Arc<TextureView>,

    /// Ping-pong swap flag
    pub ping_pong: bool,

    /// Pipeline for brightness extraction
    pub extract_pipeline: RenderPipeline,
    /// Pipeline for horizontal blur
    pub blur_h_pipeline: RenderPipeline,
    /// Pipeline for vertical blur
    pub blur_v_pipeline: RenderPipeline,

    /// Bind group layout
    pub bind_group_layout: BindGroupLayout,

    /// Cached bind groups
    pub extract_bind_group: Option<BindGroup>,
    pub blur_h_bind_group: BindGroup,
    pub blur_v_bind_group: BindGroup,

    /// Cached view for extract bind group
    pub cached_hdr_view: Option<Arc<TextureView>>,

    /// Uniform buffers
    pub extract_uniform_buffer: Buffer,
    pub blur_uniform_buffer: Buffer,

    /// Sampler for bloom textures
    pub sampler: wgpu::Sampler,

    /// Bloom settings
    pub threshold: f32,
    pub intensity: f32,

    /// Resolution
    pub width: u32,
    pub height: u32,
}

/// Create the bind group layout for bloom passes
pub fn create_bind_group_layout(device: &Device) -> BindGroupLayout {
    device.create_bind_group_layout(&BindGroupLayoutDescriptor {
        label: Some("Bloom Bind Group Layout"),
        entries: &[
            BindGroupLayoutEntry {
                binding: 0,
                visibility: ShaderStages::FRAGMENT,
                ty: BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            BindGroupLayoutEntry {
                binding: 1,
                visibility: ShaderStages::FRAGMENT,
                ty: BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
            BindGroupLayoutEntry {
                binding: 2,
                visibility: ShaderStages::FRAGMENT,
                ty: BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
        ],
    })
}

impl BloomRenderer {
    /// Creates a new `BloomRenderer` instance.
    ///
    /// Initializes the brightness extraction and blur textures and pipelines.
    ///
    /// # Examples
    /// ```ignore
    /// let bloom = BloomRenderer::new(device, tracker, width, height, ext_shader, blur_shader, bgl);
    /// ```
    pub fn new(
        device: Arc<Device>,
        tracker: &mut ResourceTracker,
        width: u32,
        height: u32,
        extract_shader_module: &ShaderModule,
        blur_shader_module: &ShaderModule,
        bind_group_layout: &BindGroupLayout,
    ) -> Self {
        // Half resolution for bloom
        let bloom_width = (width / 2).max(1);
        let bloom_height = (height / 2).max(1);

        // Create brightness extraction target (half res)
        let bright_texture = Arc::new(device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Brightness Extraction Target"),
            size: Extent3d {
                width: bloom_width,
                height: bloom_height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: TextureFormat::Rgba16Float,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
            view_formats: &[TextureFormat::Rgba16Float],
        }));
        tracker.track(ResourceType::Texture, Some("bright_texture"));

        let bright_view = Arc::new(bright_texture.create_view(&TextureViewDescriptor {
            label: Some("Bright Texture View"),
            format: Some(TextureFormat::Rgba16Float),
            dimension: Some(wgpu::TextureViewDimension::D2),
            aspect: wgpu::TextureAspect::All,
            base_mip_level: 0,
            mip_level_count: None,
            base_array_layer: 0,
            array_layer_count: None,
            usage: Some(
                wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            ),
        }));
        tracker.track(ResourceType::TextureView, Some("bright_view"));

        // Horizontal blur target
        let blur_h_texture = Arc::new(device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Horizontal Blur Target"),
            size: Extent3d {
                width: bloom_width,
                height: bloom_height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: TextureFormat::Rgba16Float,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
            view_formats: &[TextureFormat::Rgba16Float],
        }));

        let blur_h_view = Arc::new(blur_h_texture.create_view(&TextureViewDescriptor {
            label: Some("Blur H Texture View"),
            format: Some(TextureFormat::Rgba16Float),
            dimension: Some(wgpu::TextureViewDimension::D2),
            ..Default::default()
        }));

        // Vertical blur target
        let blur_v_texture = Arc::new(device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Vertical Blur Target"),
            size: Extent3d {
                width: bloom_width,
                height: bloom_height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: TextureFormat::Rgba16Float,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
            view_formats: &[TextureFormat::Rgba16Float],
        }));

        let blur_v_view = Arc::new(blur_v_texture.create_view(&TextureViewDescriptor {
            label: Some("Blur V Texture View"),
            format: Some(TextureFormat::Rgba16Float),
            dimension: Some(wgpu::TextureViewDimension::D2),
            ..Default::default()
        }));

        // Create pipelines
        let extract_pipeline =
            create_bloom_extract_pipeline(&device, extract_shader_module, bind_group_layout);
        let blur_h_pipeline =
            create_blur_pipeline(&device, blur_shader_module, bind_group_layout, true);
        let blur_v_pipeline =
            create_blur_pipeline(&device, blur_shader_module, bind_group_layout, false);

        // Create uniform buffers
        let extract_uniform_buffer = device.create_buffer(&BufferDescriptor {
            label: Some("Bloom Extract Uniform Buffer"),
            size: std::mem::size_of::<ExtractUniforms>() as wgpu::BufferAddress,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let blur_uniform_buffer = device.create_buffer(&BufferDescriptor {
            label: Some("Bloom Blur Uniform Buffer"),
            size: std::mem::size_of::<BlurUniforms>() as wgpu::BufferAddress,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        // Create sampler
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Bloom Sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            compare: None,
            lod_min_clamp: 0.0,
            lod_max_clamp: 32.0,
            anisotropy_clamp: 1,
            border_color: None,
        });

        // Create bind group for horizontal blur
        let blur_h_bind_group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("Bloom Blur H Bind Group"),
            layout: bind_group_layout,
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: &blur_uniform_buffer,
                        offset: 0,
                        size: None,
                    }),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&bright_view),
                },
                BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });

        // Create bind group for vertical blur
        let blur_v_bind_group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("Bloom Blur V Bind Group"),
            layout: bind_group_layout,
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: &blur_uniform_buffer,
                        offset: 0,
                        size: None,
                    }),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&blur_h_view),
                },
                BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });

        Self {
            device: device.clone(),
            bright_texture,
            bright_view,
            blur_h_texture,
            blur_h_view,
            blur_v_texture,
            blur_v_view,
            ping_pong: false,
            extract_pipeline,
            blur_h_pipeline,
            blur_v_pipeline,
            bind_group_layout: bind_group_layout.clone(),
            extract_bind_group: None,
            blur_h_bind_group,
            blur_v_bind_group,
            cached_hdr_view: None,
            extract_uniform_buffer,
            blur_uniform_buffer,
            sampler,
            threshold: BLOOM_THRESHOLD,
            intensity: 1.0,
            width: bloom_width,
            height: bloom_height,
        }
    }

    /// Updates the bloom extraction uniforms.
    ///
    /// Sets the brightness threshold and intensity for the effect.
    pub fn update_uniforms(&self, queue: &Queue, threshold: f32, intensity: f32) {
        let extract_uniforms = ExtractUniforms {
            threshold,
            intensity,
            padding: [0.0; 2],
        };
        queue.write_buffer(
            &self.extract_uniform_buffer,
            0,
            bytemuck::bytes_of(&extract_uniforms),
        );
    }

    /// Executes the bloom render passes.
    ///
    /// Performs brightness extraction, horizontal blur, and vertical blur in sequence.
    pub fn render(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        queue: &Queue,
        hdr_texture: &Arc<TextureView>,
    ) {
        // Cache extract bind group based on hdr_texture
        if self.cached_hdr_view.as_ref() != Some(hdr_texture) {
            self.extract_bind_group = Some(self.device.create_bind_group(&BindGroupDescriptor {
                label: Some("Bloom Extract Bind Group (Cached)"),
                layout: &self.bind_group_layout,
                entries: &[
                    BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                            buffer: &self.extract_uniform_buffer,
                            offset: 0,
                            size: None,
                        }),
                    },
                    BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(hdr_texture),
                    },
                    BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                ],
            }));
            self.cached_hdr_view = Some(Arc::clone(hdr_texture));
        }

        let extract_bind_group = self.extract_bind_group.as_ref().unwrap();

        // 1. Brightness extraction pass
        {
            let mut pass = self.begin_pass(encoder, "Bloom Extract Pass", &self.bright_view);

            pass.set_pipeline(&self.extract_pipeline);
            pass.set_bind_group(0, extract_bind_group, &[]);
            pass.draw(0..6, 0..1);
        }

        // Update blur uniforms
        let blur_uniforms_h = BlurUniforms {
            direction: [1.0, 0.0],
            texel_size: [1.0 / self.width as f32, 1.0 / self.height as f32],
            radius: 4.0,
            pad: 0.0,
        };
        queue.write_buffer(
            &self.blur_uniform_buffer,
            0,
            bytemuck::bytes_of(&blur_uniforms_h),
        );

        // 2. Horizontal blur pass
        {
            let mut pass = self.begin_pass(encoder, "Bloom Blur H Pass", &self.blur_h_view);

            pass.set_pipeline(&self.blur_h_pipeline);
            pass.set_bind_group(0, &self.blur_h_bind_group, &[]);
            pass.draw(0..6, 0..1);
        }

        // Update blur uniforms for vertical pass
        let blur_uniforms_v = BlurUniforms {
            direction: [0.0, 1.0],
            texel_size: [1.0 / self.width as f32, 1.0 / self.height as f32],
            radius: 4.0,
            pad: 0.0,
        };
        queue.write_buffer(
            &self.blur_uniform_buffer,
            0,
            bytemuck::bytes_of(&blur_uniforms_v),
        );

        // 3. Vertical blur pass
        {
            let mut pass = self.begin_pass(encoder, "Bloom Blur V Pass", &self.blur_v_view);

            pass.set_pipeline(&self.blur_v_pipeline);
            pass.set_bind_group(0, &self.blur_v_bind_group, &[]);
            pass.draw(0..6, 0..1);
        }

        // Swap ping-pong
        self.ping_pong = !self.ping_pong;
    }

    fn begin_pass<'a>(
        &self,
        encoder: &'a mut wgpu::CommandEncoder,
        label: &str,
        view: &TextureView,
    ) -> wgpu::RenderPass<'a> {
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some(label),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: LoadOp::Clear(Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
                depth_slice: None,
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        })
    }

    /// Resizes the bloom targets to match new dimensions.
    ///
    /// Recreates all internal textures and bind groups to match the new width and height.
    pub fn resize(
        &mut self,
        device: Arc<Device>,
        tracker: &mut ResourceTracker,
        width: u32,
        height: u32,
        extract_shader_module: &ShaderModule,
        blur_shader_module: &ShaderModule,
        bind_group_layout: &BindGroupLayout,
    ) {
        *self = Self::new(
            device,
            tracker,
            width,
            height,
            extract_shader_module,
            blur_shader_module,
            bind_group_layout,
        );
    }

    /// Returns the final blurred bloom texture view for compositing.
    ///
    /// Always returns the vertical blur view as it is the final step in the bloom chain.
    pub fn bloom_texture_view(&self) -> &TextureView {
        &self.blur_v_view
    }
}

fn create_bloom_extract_pipeline(
    device: &Device,
    shader_module: &ShaderModule,
    bind_group_layout: &BindGroupLayout,
) -> RenderPipeline {
    let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
        label: Some("Bloom Extract Pipeline Layout"),
        bind_group_layouts: &[Some(bind_group_layout)],
        immediate_size: 0,
    });

    device.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some("Bloom Extract Pipeline"),
        layout: Some(&pipeline_layout),
        vertex: VertexState {
            module: shader_module,
            entry_point: Some("vs_main"),
            buffers: &[],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        fragment: Some(FragmentState {
            module: shader_module,
            entry_point: Some("fs_extract"),
            targets: &[Some(ColorTargetState {
                format: TextureFormat::Rgba16Float,
                blend: Some(BlendState::REPLACE),
                write_mask: ColorWrites::ALL,
            })],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        primitive: PrimitiveState {
            topology: PrimitiveTopology::TriangleList,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: None,
            polygon_mode: wgpu::PolygonMode::Fill,
            unclipped_depth: false,
            conservative: false,
        },
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    })
}

fn create_blur_pipeline(
    device: &Device,
    shader_module: &ShaderModule,
    bind_group_layout: &BindGroupLayout,
    horizontal: bool,
) -> RenderPipeline {
    let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
        label: Some(if horizontal {
            "Blur H Pipeline Layout"
        } else {
            "Blur V Pipeline Layout"
        }),
        bind_group_layouts: &[Some(bind_group_layout)],
        immediate_size: 0,
    });

    let entry_point = if horizontal { "fs_blur_h" } else { "fs_blur_v" };

    device.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some(if horizontal {
            "Horizontal Blur Pipeline"
        } else {
            "Vertical Blur Pipeline"
        }),
        layout: Some(&pipeline_layout),
        vertex: VertexState {
            module: shader_module,
            entry_point: Some("vs_main"),
            buffers: &[],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        fragment: Some(FragmentState {
            module: shader_module,
            entry_point: Some(entry_point),
            targets: &[Some(ColorTargetState {
                format: TextureFormat::Rgba16Float,
                blend: Some(BlendState::REPLACE),
                write_mask: ColorWrites::ALL,
            })],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        primitive: PrimitiveState {
            topology: PrimitiveTopology::TriangleList,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: None,
            polygon_mode: wgpu::PolygonMode::Fill,
            unclipped_depth: false,
            conservative: false,
        },
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    })
}

// Rust guideline compliant 2026-02-21
