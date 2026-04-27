//!
//! FXAA (Fast Approximate Anti-Aliasing) Implementation
//!
//! Edge detection based on luminance with smoothed local contrast.
//! Applied to the final output for smooth edges.
//!
//! Quality levels control the tradeoff between performance and visual quality:
//! - Low: 12 edge search steps, higher thresholds (fastest)
//! - Medium: 22 edge search steps, balanced thresholds (default)
//! - High: 32 edge search steps, lowest thresholds (best quality)
//!

use std::sync::Arc;
use crate::memory_tracker::ResourceTracker;
use crate::post_process::utils::{create_post_process_bind_group_layout, create_post_process_pipeline, create_post_process_sampler};
use wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayout,
    BindingType, BlendState, Color, ColorTargetState, ColorWrites,
    CommandEncoder, Device, FragmentState, LoadOp, Operations,
    PrimitiveState, PrimitiveTopology, Queue, RenderPassColorAttachment, RenderPassDescriptor,
    RenderPipeline, RenderPipelineDescriptor, ShaderModule, ShaderStages, TextureFormat,
    TextureUsages, TextureView, TextureViewDescriptor, VertexState,
};

/// FXAA quality preset controlling edge search depth and thresholds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FxaaQuality {
    /// Low quality - 12 search steps, higher thresholds, fastest.
    Low,
    /// Medium quality (default) - 22 search steps, balanced.
    Medium,
    /// High quality - 32 search steps, lowest thresholds, best smoothing.
    High,
}

impl FxaaQuality {
    /// Convert quality to shader uniform value (0.0 = low, 0.5 = medium, 1.0 = high)
    pub fn to_shader_value(self) -> f32 {
        match self {
            FxaaQuality::Low => 0.0,
            FxaaQuality::Medium => 0.5,
            FxaaQuality::High => 1.0,
        }
    }
}

impl Default for FxaaQuality {
    fn default() -> Self {
        Self::Medium
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct FxaaUniforms {
    texel_size: [f32; 2],
    quality: f32,
    _pad: [f32; 5],
}

unsafe impl bytemuck::Zeroable for FxaaUniforms {}
unsafe impl bytemuck::Pod for FxaaUniforms {}

/// FXAA processor for anti-aliasing.
///
/// Implements Fast Approximate Anti-Aliasing to smooth edges in the final image.
pub struct FxaaProcessor {
    /// Pipeline for FXAA
    pipeline: RenderPipeline,

    /// Bind group layout
    bind_group_layout: BindGroupLayout,

    /// Bind group for source texture (rebuilt on source change)
    bind_group: BindGroup,

    /// Uniform buffer for FXAA parameters
    uniform_buffer: wgpu::Buffer,

    /// Sampler for texture reads
    sampler: wgpu::Sampler,

    /// Resolution
    width: u32,
    height: u32,

    /// FXAA quality setting
    quality: FxaaQuality,

    /// Cached source view to avoid redundant bind group recreation
    cached_source_view: Option<Arc<TextureView>>,
}

/// Create the bind group layout for FXAA.
pub fn create_bind_group_layout(device: &Device) -> BindGroupLayout {
    create_post_process_bind_group_layout(device, "FXAA Bind Group Layout")
}

impl FxaaProcessor {
    /// Creates a new `FxaaProcessor` instance.
    ///
    /// Initializes the rendering pipeline, uniform buffers, and samplers.
    pub fn new(
        device: &Device,
        _tracker: &mut ResourceTracker,
        width: u32,
        height: u32,
        shader_module: &ShaderModule,
        format: TextureFormat,
    ) -> Self {
        let bind_group_layout = create_bind_group_layout(device);

        // Create uniform buffer
        let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("FXAA Uniform Buffer"),
            size: std::mem::size_of::<FxaaUniforms>() as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        // Create sampler
        let sampler = create_post_process_sampler(device, "FXAA Sampler");

        // Create pipeline
           let pipeline = create_post_process_pipeline(
               device,
               "FXAA Pipeline",
               shader_module,
               &bind_group_layout,
               format,
               None,
               None,
           );

        // Create placeholder bind group (will be updated with actual source)
        let placeholder_view = device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("FXAA Placeholder Texture"),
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
            quality: FxaaQuality::default(),
            cached_source_view: None,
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
            label: Some("FXAA Bind Group"),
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

    /// Determine if the source view has changed and the bind group needs updating.
    fn should_update_source(&self, source_view: &Arc<TextureView>) -> bool {
        check_source_updated(&self.cached_source_view, source_view)
    }

    /// Update bind group with new source texture.
    ///
    /// Only recreates the bind group if the provided `source_view` differs from the cached one.
    ///
    /// # Returns
    ///
    /// Returns `true` if the bind group was updated, `false` otherwise.
    pub fn update_source(&mut self, device: &Device, source_view: Arc<TextureView>) -> bool {
        if !self.should_update_source(&source_view) {
            return false;
        }

        self.cached_source_view = Some(Arc::clone(&source_view));
        self.bind_group = Self::create_bind_group_internal(
            device,
            &self.bind_group_layout,
            &self.uniform_buffer,
            &source_view,
            &self.sampler,
        );
        true
    }

    /// Set the FXAA quality level.
    pub fn set_quality(&mut self, queue: &Queue, quality: FxaaQuality) {
        self.quality = quality;
        self.update_uniforms(queue);
    }

    /// Get current quality level.
    pub fn quality(&self) -> FxaaQuality {
        self.quality
    }

    /// Update uniforms (texel size and quality)
    pub fn update_uniforms(&self, queue: &Queue) {
        let uniforms = FxaaUniforms {
            texel_size: [1.0 / self.width as f32, 1.0 / self.height as f32],
            quality: self.quality.to_shader_value(),
            _pad: [0.0; 5],
        };
        queue.write_buffer(&self.uniform_buffer, 0, bytemuck::bytes_of(&uniforms));
    }

    /// Render FXAA to the provided output target.
    ///
    /// Updates internal uniforms and executes the FXAA pass.
    pub fn render(&self, encoder: &mut CommandEncoder, _queue: &Queue, output_view: &TextureView) {
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("FXAA Pass"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: output_view,
                resolve_target: None,
                ops: Operations {
                    load: LoadOp::Clear(Color::BLACK),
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

    /// Resizes the FXAA processor to new dimensions.
    ///
    /// Re-initializes the processor to match the new resolution and format.
    pub fn resize(
        &mut self,
        device: &Device,
        queue: &Queue,
        tracker: &mut ResourceTracker,
        width: u32,
        height: u32,
        shader_module: &ShaderModule,
        format: TextureFormat,
    ) {
        *self = Self::new(device, tracker, width, height, shader_module, format);
        self.update_uniforms(queue);
    }
}

// Rust guideline compliant 2026-02-21

/// Logic to check if the source texture view has changed.
fn check_source_updated(cached: &Option<Arc<TextureView>>, current: &Arc<TextureView>) -> bool {
    check_source_updated_generic(cached, current)
}

fn check_source_updated_generic<T>(cached: &Option<Arc<T>>, current: &Arc<T>) -> bool {
    match cached {
        Some(c) => !Arc::ptr_eq(c, current),
        None => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn test_check_source_updated_logic() {
        let view1 = Arc::new(1u8);
        let view2 = Arc::new(2u8);

        // Case 1: Nothing cached -> should update
        assert!(
            check_source_updated_generic(&None, &view1),
            "Should update when nothing is cached"
        );

        // Case 2: Same view cached -> should NOT update
        assert!(
            !check_source_updated_generic(&Some(Arc::clone(&view1)), &view1),
            "Should NOT update when same view is cached"
        );

        // Case 3: Different view cached -> should update
        assert!(
            check_source_updated_generic(&Some(Arc::clone(&view1)), &view2),
            "Should update when different view is cached"
        );
    }
}
