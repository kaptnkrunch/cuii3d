//! Cinematic vignette post-processing effect implementation.
//!
//! This module implements a vignette effect that darkens the corners of the screen,
//! creating a focused, cinematic look. It uses a radial falloff function in the
//! fragment shader to determine darkening intensity based on the distance from the
//! screen center.
//!
//! ## Parameters
//! - **Radius**: Distance from center where darkening begins (0.0 - 1.0, default 0.5)
//! - **Smoothness**: Softness of the falloff edge (0.0 - 1.0, default 0.5)
//! - **Intensity**: Strength of the darkening effect (0.0 - 1.0, default 0.5)
//!
use std::sync::Arc;
use wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayout,
    BindingType, BlendState, ColorTargetState, ColorWrites, CommandEncoder,
    Device, FragmentState, LoadOp, Operations, PrimitiveState,
    PrimitiveTopology, Queue, RenderPassColorAttachment, RenderPassDescriptor, RenderPipeline,
    RenderPipelineDescriptor, ShaderModule, ShaderStages, TextureFormat, TextureUsages,
    TextureView, TextureViewDescriptor, VertexState,
};
use crate::post_process::utils::{create_post_process_bind_group_layout, create_post_process_pipeline, create_post_process_sampler};

/// GPU uniform data for the vignette effect.
///
/// Stores the operational parameters for the vignette shader, including radius,
/// smoothness, and intensity. These are uploaded to the GPU as a uniform buffer.
///
/// # Examples
///
/// ```rust
/// use crate::render::post_process::vignette::VignetteUniforms;
///
/// let uniforms = VignetteUniforms {
///     params: [0.5, 0.5, 0.5, 0.0],
/// };
/// ```
///
/// # Errors
/// None
///
/// # Panics
/// None
///
/// # Safety
/// None
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct VignetteUniforms {
    /// x: radius, y: smoothness, z: intensity, w: padding
    pub params: [f32; 4],
}

unsafe impl bytemuck::Zeroable for VignetteUniforms {}
unsafe impl bytemuck::Pod for VignetteUniforms {}

/// Default radius for the vignette effect.
///
/// Defines the distance from the center of the screen where the darkening effect
/// begins. A value of 0.5 means the effect starts halfway to the edge.
///
/// # Examples
///
/// ```rust
/// use crate::render::post_process::vignette::VIGNETTE_RADIUS;
///
/// let radius = VIGNETTE_RADIUS;
/// assert_eq!(radius, 0.5);
/// ```
///
/// # Errors
/// None
///
/// # Panics
/// None
///
/// # Safety
/// None
pub const VIGNETTE_RADIUS: f32 = 0.5;
/// Default smoothness for the vignette falloff.
///
/// Controls how softly the vignette transitions from the clear center to the
/// darkened edges. Higher values result in a more gradual transition.
///
/// # Examples
///
/// ```rust
/// use crate::render::post_process::vignette::VIGNETTE_SMOOTHNESS;
///
/// let smoothness = VIGNETTE_SMOOTHNESS;
/// assert_eq!(smoothness, 0.5);
/// ```
///
/// # Errors
/// None
///
/// # Panics
/// None
///
/// # Safety
/// None
pub const VIGNETTE_SMOOTHNESS: f32 = 0.5;
/// Default intensity of the vignette darkening.
///
/// Sets the maximum strength of the darkening effect at the screen edges.
/// A value of 1.0 represents maximum darkening.
///
/// # Examples
///
/// ```rust
/// use crate::render::post_process::vignette::VIGNETTE_INTENSITY;
///
/// let intensity = VIGNETTE_INTENSITY;
/// assert_eq!(intensity, 0.5);
/// ```
///
/// # Errors
/// None
///
/// # Panics
/// None
///
/// # Safety
/// None
pub const VIGNETTE_INTENSITY: f32 = 0.5;

/// Renderer for the cinematic vignette effect.
///
/// Manages the wgpu pipeline and resources required to apply a vignette effect to a
/// render target. It handles parameter updates and efficient bind group management.
///
/// # Examples
///
/// ```rust
/// use crate::render::post_process::vignette::VignetteRenderer;
/// use wgpu::{Device, ShaderModule, TextureFormat};
///
/// // Assume device, shader_module, and format are provided by the GPU context
/// let renderer = VignetteRenderer::new(&device, 1920, 1080, &shader_module, format);
/// ```
///
/// # Errors
/// None
///
/// # Panics
/// None
///
/// # Safety
/// None
pub struct VignetteRenderer {
    pipeline: RenderPipeline,
    bind_group_layout: BindGroupLayout,
    bind_group: BindGroup,
    uniform_buffer: wgpu::Buffer,
    sampler: wgpu::Sampler,
    width: u32,
    height: u32,
    radius: f32,
    smoothness: f32,
    intensity: f32,
    cached_source_view: Option<Arc<TextureView>>,
    #[cfg(test)]
    bind_group_creation_count: usize,
}
/// Creates the bind group layout for the vignette renderer.
///
/// Defines the resource layout for the vignette shader, specifying the uniform
/// buffer (binding 0), source texture (binding 1), and sampler (binding 2).
///
/// # Examples
///
/// ```rust
/// use crate::render::post_process::vignette::create_bind_group_layout;
/// use wgpu::Device;
///
/// // Assume device is provided
/// let layout = create_bind_group_layout(&device);
/// ```
///
/// # Errors
/// None
///
/// # Panics
/// None
///
/// # Safety
/// None
pub fn create_bind_group_layout(device: &Device) -> BindGroupLayout {
    create_post_process_bind_group_layout(device, "Vignette Bind Group Layout")
}

impl VignetteRenderer {
    /// Creates a new `VignetteRenderer` instance.
    ///
    /// Initializes the rendering pipeline, uniform buffers, and sampler. Creates a
    /// placeholder texture view to initialize the bind group.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use crate::render::post_process::vignette::VignetteRenderer;
    /// use wgpu::{Device, ShaderModule, TextureFormat};
    ///
    /// // Assume device, shader_module, and format are provided
    /// let renderer = VignetteRenderer::new(
    ///     &device,
    ///     1920,
    ///     1080,
    ///     &shader_module,
    ///     TextureFormat::Bgra8UnormSrgb,
    /// );
    /// ```
    ///
    /// # Errors
    /// None
    ///
    /// # Panics
    /// None
    ///
    /// # Safety
    /// None
    pub fn new(
        device: &Device,
        width: u32,
        height: u32,
        shader_module: &ShaderModule,
        format: TextureFormat,
    ) -> Self {
        let bind_group_layout = create_bind_group_layout(device);

        let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Vignette Uniform Buffer"),
            size: std::mem::size_of::<VignetteUniforms>() as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let sampler = create_post_process_sampler(device, "Vignette Sampler");


           let pipeline = create_post_process_pipeline(
               device,
               "Vignette Pipeline",
               shader_module,
               &bind_group_layout,
               format,
               None,
               None,
           );

        let placeholder_view = device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("Vignette Placeholder Texture"),
                size: wgpu::Extent3d {
                    width: 1,
                    height: 1,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: format,
                usage: TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&TextureViewDescriptor::default());

        let bind_group = Self::create_bind_group_internal(
            device,
            &bind_group_layout,
            &uniform_buffer,
            &placeholder_view,
            &sampler,
        );

        Self {
            pipeline,
            bind_group_layout,
            bind_group,
            uniform_buffer,
            sampler,
            width,
            height,
            radius: VIGNETTE_RADIUS,
            smoothness: VIGNETTE_SMOOTHNESS,
            intensity: VIGNETTE_INTENSITY,
            cached_source_view: None,
            #[cfg(test)]
            bind_group_creation_count: 1,
        }
    }

    fn create_bind_group_internal(
        device: &Device,
        layout: &BindGroupLayout,
        uniform_buffer: &wgpu::Buffer,
        source_view: &TextureView,
        sampler: &wgpu::Sampler,
    ) -> BindGroup {
        device.create_bind_group(&BindGroupDescriptor {
            label: Some("Vignette Bind Group"),
            layout,
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: uniform_buffer,
                        offset: 0,
                        size: None,
                    }),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(source_view),
                },
                BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        })
    }

    /// Updates the source texture for the vignette effect.
    ///
    /// Sets the input texture view that the vignette effect will be applied to.
    /// It recreates the internal bind group only if the source view has changed.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use crate::render::post_process::vignette::VignetteRenderer;
    /// use wgpu::{Device, TextureView};
    /// use std::sync::Arc;
    ///
    /// // Assume renderer, device, and source_view are provided
    /// renderer.update_source(&device, Arc::clone(&source_view));
    /// ```
    ///
    /// # Errors
    /// None
    ///
    /// # Panics
    /// None
    ///
    /// # Safety
    /// None
    pub fn update_source(&mut self, device: &Device, source_view: Arc<TextureView>) {
        if let Some(ref cached) = self.cached_source_view {
            if Arc::ptr_eq(cached, &source_view) {
                return;
            }
        }

        self.cached_source_view = Some(source_view);
        #[cfg(test)]
        {
            self.bind_group_creation_count += 1;
        }

        self.bind_group = Self::create_bind_group_internal(
            device,
            &self.bind_group_layout,
            &self.uniform_buffer,
            self.cached_source_view.as_ref().unwrap(),
            &self.sampler,
        );
    }

    /// Checks if the renderer requires resizing.
    ///
    /// Compares the current internal dimensions of the renderer with the provided
    /// width and height. Returns true if they differ.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use crate::render::post_process::vignette::VignetteRenderer;
    ///
    /// // Assume renderer is provided
    /// if renderer.needs_resize(1920, 1080) {
    ///     // Trigger resize
    /// }
    /// ```
    ///
    /// # Errors
    /// None
    ///
    /// # Panics
    /// None
    ///
    /// # Safety
    /// None
    pub fn needs_resize(&self, width: u32, height: u32) -> bool {
        self.width != width || self.height != height
    }
    /// Returns the current dimensions of the renderer.
    ///
    /// Returns a tuple containing the width and height used for the current render
    /// pipeline configuration.
    ///
    /// # Examples
    ///
/// ```rust
/// use crate::render::post_process::vignette::VignetteRenderer;
///
/// // Assume renderer is provided
/// let (w, h) = renderer.current_dimensions();
/// ```
///
/// # Errors
/// None
///
/// # Panics
/// None
///
/// # Safety
/// None
    pub fn current_dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// Updates the vignette effect parameters.
    ///
    /// Sets the radius, smoothness, and intensity of the vignette. Each parameter
    /// is clamped to the range [0.0, 1.0] to ensure shader stability.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use crate::render::post_process::vignette::VignetteRenderer;
    ///
    /// // Assume renderer is provided
    /// renderer.set_params(0.6, 0.4, 0.7);
    /// ```
    ///
    /// # Errors
    /// None
    ///
    /// # Panics
    /// None
    ///
    /// # Safety
    /// None
    pub fn set_params(&mut self, radius: f32, smoothness: f32, intensity: f32) {
        self.radius = radius.clamp(0.0, 1.0);
        self.smoothness = smoothness.clamp(0.0, 1.0);
        self.intensity = intensity.clamp(0.0, 1.0);
    }

    /// Returns the current vignette radius.
    ///
    /// Gets the distance from center where the vignette darkening begins.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use crate::render::post_process::vignette::VignetteRenderer;
    ///
    /// // Assume renderer is provided
    /// let r = renderer.radius();
    /// ```
    ///
    /// # Errors
    /// None
    ///
    /// # Panics
    /// None
    ///
    /// # Safety
    /// None
    pub fn radius(&self) -> f32 {
        self.radius
    }
    /// Returns the current vignette smoothness.
    ///
    /// Gets the softness of the vignette falloff edge.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use crate::render::post_process::vignette::VignetteRenderer;
    ///
    /// // Assume renderer is provided
    /// let s = renderer.smoothness();
    /// ```
    ///
    /// # Errors
    /// None
    ///
    /// # Panics
    /// None
    ///
    /// # Safety
    /// None
    pub fn smoothness(&self) -> f32 {
        self.smoothness
    }
    /// Returns the current vignette intensity.
    ///
    /// Gets the strength of the darkening effect.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use crate::render::post_process::vignette::VignetteRenderer;
    ///
    /// // Assume renderer is provided
    /// let i = renderer.intensity();
    /// ```
    ///
    /// # Errors
    /// None
    ///
    /// # Panics
    /// None
    ///
    /// # Safety
    /// None
    pub fn intensity(&self) -> f32 {
        self.intensity
    }

    fn update_uniforms(&self, queue: &Queue) {
        let uniforms = VignetteUniforms {
            params: [self.radius, self.smoothness, self.intensity, 0.0],
        };
        queue.write_buffer(&self.uniform_buffer, 0, bytemuck::bytes_of(&uniforms));
    }

    /// Renders the vignette effect to the output.
    ///
    /// Updates GPU uniforms and executes a render pass that samples the source
    /// texture and applies the vignette darkening to the output view.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use crate::render::post_process::vignette::VignetteRenderer;
    /// use wgpu::{CommandEncoder, Queue, TextureView};
    ///
    /// // Assume renderer, encoder, queue, and output_view are provided
    /// renderer.render(&mut encoder, &queue, &output_view);
    /// ```
    ///
    /// # Errors
    /// None
    ///
    /// # Panics
    /// None
    ///
    /// # Safety
    /// None
    pub fn render(&self, encoder: &mut CommandEncoder, queue: &Queue, output_view: &TextureView) {
        self.update_uniforms(queue);

        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("Vignette Pass"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: output_view,
                resolve_target: None,
                ops: Operations {
                    load: LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
                depth_slice: None,
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });

        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind_group, &[]);
        pass.draw(0..6, 0..1);
    }

    /// Resizes the vignette renderer.
    ///
    /// Updates the internal dimensions and recreates the render pipeline and
    /// uniform buffer to match the new resolution.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use crate::render::post_process::vignette::VignetteRenderer;
    /// use wgpu::{Device, ShaderModule, TextureFormat};
    ///
    /// // Assume renderer, device, shader_module, and format are provided
    /// renderer.resize(&device, 1920, 1080, &shader_module, format);
    /// ```
    ///
    /// # Errors
    /// None
    ///
    /// # Panics
    /// None
    ///
    /// # Safety
    /// None
    pub fn resize(
        &mut self,
        device: &Device,
        width: u32,
        height: u32,
        shader_module: &ShaderModule,
        format: TextureFormat,
    ) {
        self.width = width;
        self.height = height;
        self.pipeline = Self::create_pipeline(
            device,
            width,
            height,
            shader_module,
            &self.bind_group_layout,
            format,
        );
    }

    fn create_pipeline(
        device: &Device,
        _width: u32,
        _height: u32,
        shader_module: &ShaderModule,
        bind_group_layout: &BindGroupLayout,
        format: TextureFormat,
    ) -> RenderPipeline {
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Vignette Pipeline Layout"),
            bind_group_layouts: &[Some(bind_group_layout)],
            immediate_size: 0,
        });

        device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("Vignette Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: VertexState {
                module: shader_module,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(FragmentState {
                module: shader_module,
                entry_point: Some("fs_main"),
                targets: &[Some(ColorTargetState {
                    format,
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
}

// Rust guideline compliant 2026-02-21

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::resource_tracker::ResourceTracker;
    use std::sync::Arc;

    async fn setup_gpu() -> (Arc<Device>, Queue) {
        let instance = wgpu::Instance::default();
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions::default())
            .await
            .expect("Failed to find an appropriate adapter");

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await
            .expect("Failed to create device");

        (Arc::new(device), queue)
    }

    #[test]
    fn test_vignette_caching() {
        pollster::block_on(async {
            let (device, _queue) = setup_gpu().await;
            let mut tracker = ResourceTracker::new();
            let shader_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: None,
                source: wgpu::ShaderSource::Wgsl(
                    "@vertex fn vs_main() -> @builtin(position) vec4<f32> { return vec4<f32>(0.0, 0.0, 0.0, 1.0); } @fragment fn fs_main() -> @location(0) vec4<f32> { return vec4<f32>(0.0, 0.0, 0.0, 1.0); }".into(),
                ), // Dummy shader
            });
            let format = TextureFormat::Bgra8UnormSrgb;
            
            let mut renderer = VignetteRenderer::new(&device, 100, 100, &shader_module, format);
            
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d { width: 100, height: 100, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            let view = Arc::new(texture.create_view(&TextureViewDescriptor::default()));

            // First update - should increment count
            renderer.update_source(&device, Arc::clone(&view));
            let count_after_first = renderer.bind_group_creation_count;
            
            // Second update with same view - should NOT increment count
            renderer.update_source(&device, Arc::clone(&view));
            let count_after_second = renderer.bind_group_creation_count;
            
            assert_eq!(count_after_first, 2, "Bind group should have been created twice (1 in new, 1 in first update)");
            assert_eq!(count_after_second, 2, "Bind group should NOT have been recreated for same view");
            
            // Third update with different view - should increment count
            let texture2 = device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d { width: 100, height: 100, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            let view2 = Arc::new(texture2.create_view(&TextureViewDescriptor::default()));
            
            renderer.update_source(&device, Arc::clone(&view2));
            assert_eq!(renderer.bind_group_creation_count, 3, "Bind group should have been recreated for different view");
        });
    }
}
