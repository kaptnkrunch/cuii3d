//! Post-Processing Stack
//!
//! Manages the sequence of post-processing effects applied to the HDR scene.
//! Chain: HDR -> Bloom -> Composite (Tonemap) -> FXAA -> Vignette -> Final Output

use super::{
    bloom::{create_bind_group_layout as create_bloom_bgl, BloomRenderer},
    composite::{CompositeRenderer},
    fxaa::FxaaProcessor,
    vignette::VignetteRenderer,
    glint::GlintRenderer,
};
use crate::post_process::utils::{create_post_process_sampler, create_post_process_bind_group_layout};
use std::sync::Arc;
use wgpu::{
    CommandEncoder, Device, Extent3d, Queue, TextureDescriptor, TextureDimension, TextureFormat,
    TextureUsages, TextureView, TextureViewDescriptor,
};


/// Post-processing stack manager.
///
/// Orchestrates the execution of a sequence of post-effects including bloom, tonemapping, and FXAA.
pub struct PostStack {
    pub bloom: BloomRenderer,
    pub composite: CompositeRenderer,
    pub fxaa: FxaaProcessor,
    pub vignette: VignetteRenderer,
    pub glint: GlintRenderer,
    pub tonemapped_view: Arc<TextureView>,
    pub fxaa_view: Arc<TextureView>,
    pub sampler: wgpu::Sampler,
}

impl PostStack {
    /// Creates a new `PostStack` instance.
    ///
    /// Initializes all post-processing renderers and allocates intermediate textures.
    pub fn new(
        device: Arc<Device>,
        queue: &Queue,
        tracker: &mut crate::memory_tracker::ResourceTracker,
        format: TextureFormat,
        width: u32,
        height: u32,
    ) -> Self {
        let device_ref = &device;
        let bloom_bgl = create_bloom_bgl(device_ref);

        let bloom_shader = device_ref.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("bloom_shader"),
            source: wgpu::ShaderSource::Wgsl(super::BLOOM_EXTRACT_SHADER.into()),
        });

        let bloom_blur_shader = device_ref.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("bloom_blur_shader"),
            source: wgpu::ShaderSource::Wgsl(super::BLOOM_BLUR_SHADER.into()),
        });

        let fxaa_shader = device_ref.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("fxaa_shader"),
            source: wgpu::ShaderSource::Wgsl(super::FXAA_SHADER.into()),
        });

        let vignette_shader = device_ref.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("vignette_shader"),
            source: wgpu::ShaderSource::Wgsl(super::VIGNETTE_SHADER.into()),
        });

        let sampler = create_post_process_sampler(device_ref, "PostStack Sampler");

        let tonemapped_texture = Arc::new(device_ref.create_texture(&TextureDescriptor {
            label: Some("Tonemapped Texture"),
            size: Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
            view_formats: &[format],
        }));
        tracker.track(
            crate::memory_tracker::ResourceType::Texture,
            Some("tonemapped_texture"),
        );

        let tonemapped_view = Arc::new(tonemapped_texture.create_view(&TextureViewDescriptor {
            label: Some("Tonemapped View"),
            format: Some(format),
            usage: Some(TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING),
            ..Default::default()
        }));
        tracker.track(
            crate::memory_tracker::ResourceType::TextureView,
            Some("tonemapped_view"),
        );

        let fxaa_texture = Arc::new(device_ref.create_texture(&TextureDescriptor {
            label: Some("FXAA Texture"),
            size: Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
            view_formats: &[format],
        }));
        tracker.track(
            crate::memory_tracker::ResourceType::Texture,
            Some("fxaa_texture"),
        );

        let fxaa_view = Arc::new(fxaa_texture.create_view(&TextureViewDescriptor {
            label: Some("FXAA View"),
            format: Some(format),
            usage: Some(TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING),
            ..Default::default()
        }));
        tracker.track(
            crate::memory_tracker::ResourceType::TextureView,
            Some("fxaa_view"),
        );

        let fxaa = FxaaProcessor::new(device_ref, tracker, width, height, &fxaa_shader, format);
        fxaa.update_uniforms(queue);

        let vignette = VignetteRenderer::new(device_ref, width, height, &vignette_shader, format);
        let glint = GlintRenderer::new(device_ref, format);

        Self {
            bloom: BloomRenderer::new(
                Arc::clone(&device),
                tracker,
                width,
                height,
                &bloom_shader,
                &bloom_blur_shader,
                &bloom_bgl,
            ),
            composite: CompositeRenderer::new(device_ref, format),
            fxaa,
            vignette,
            glint,
            tonemapped_view,
            fxaa_view,
            sampler,
        }
    }

    /// Resizes the post-processing stack to new dimensions.
    ///
    /// Re-allocates all internal textures to match the new width and height.
    pub fn resize(
        &mut self,
        device: Arc<Device>,
        queue: &Queue,
        tracker: &mut crate::memory_tracker::ResourceTracker,
        format: TextureFormat,
        width: u32,
        height: u32,
    ) {
        // Note: We recreate the entire stack to ensure all internal textures and pipelines match the new resolution/format
        *self = Self::new(device, queue, tracker, format, width, height);
    }

    /// Renders the post-processing chain.
    ///
    /// Sequentially applies bloom, tonemapping, and FXAA.
    pub fn render(
        &mut self,
        encoder: &mut CommandEncoder,
        device: &Device,
        queue: &Queue,
        hdr_view: Arc<TextureView>,
        final_view: Arc<TextureView>,
        time: f32,
        tuning: &super::PostProcessTuningConfig,
    ) {
        // 1. Bloom Pass
        self.bloom.render(encoder, queue, &hdr_view);

        // 2. Composite Pass (HDR + Bloom -> LDR Tonemapped)
        let composite_bind_group = self.composite.get_or_create_bind_group(
            device,
            hdr_view,
            Arc::new(self.bloom.bloom_texture_view().clone()),
            &self.sampler,
        );

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("PostStack Composite Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.tonemapped_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            self.composite.render(&mut pass, &composite_bind_group);
        }

        // 3. Glint Pass (Tonemapped -> Tonemapped)
        self.glint.update_uniforms(queue, time, tuning.glint_intensity, tuning.glint_scale);
        let glint_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Glint Bind Group"),
            layout: &self.glint.bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: self.glint.uniform_buffer.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&self.tonemapped_view) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&self.sampler) },
            ],
        });

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("PostStack Glint Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.tonemapped_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            self.glint.render(&mut pass, &glint_bind_group);
        }

        // 4. FXAA Pass (Tonemapped -> Final)
        self.fxaa
            .update_source(device, Arc::clone(&self.tonemapped_view));
        self.fxaa.render(encoder, queue, &final_view);

        // 5. Vignette Pass (Final -> Final) - Disabled to avoid surface texture conflict
        // self.vignette.update_source(device, Arc::clone(&final_view));
        // self.vignette.render(encoder, queue, final_view);
    }

}

// Rust guideline compliant 2026-02-21

#[cfg(test)]
mod tests {
    use super::*;
}


