//! Phase 2 — RenderGraph
//!
//! Executes the engine render pass sequence:
//!   Depth pre-pass → PBR forward/clustered → (post-stack handled by PostStack)
//!
//! The graph owns the HDR offscreen texture that is handed off to PostStack.
//!
//! Rust guideline compliant 2026-02-21

use glam::{Mat4, Vec3};
use std::sync::Arc;
use wgpu::{
    Device, Extent3d, Queue, SurfaceConfiguration, TextureDescriptor, TextureDimension,
    TextureFormat, TextureUsages, TextureView,
};

use crate::mesh_renderer::MeshRenderer;
use crate::restir::renderer::{RestirRenderer, RenderParams};
use crate::memory_tracker::{ResourceTracker, ResourceType};
use cuii3d_world::snapshot::WorldState;

// ─── HDR Offscreen Target ────────────────────────────────────────────────────

pub struct HdrTarget {
    pub texture: wgpu::Texture,
    pub view: Arc<TextureView>,
    pub depth: wgpu::Texture,
    pub depth_view: Arc<TextureView>,
    pub format: TextureFormat,
    pub width: u32,
    pub height: u32,
}

impl HdrTarget {
    pub fn new(device: &Device, tracker: &mut ResourceTracker, width: u32, height: u32) -> Self {
        let format = TextureFormat::Rgba16Float; // HDR

        let texture = device.create_texture(&TextureDescriptor {
            label: Some("hdr_target"),
            size: Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format,
            usage: TextureUsages::RENDER_ATTACHMENT
                | TextureUsages::TEXTURE_BINDING
                | TextureUsages::COPY_DST
                | TextureUsages::STORAGE_BINDING,
            view_formats: &[],
        });
        tracker.track(ResourceType::Texture, Some("hdr_target"));

        let view = Arc::new(texture.create_view(&wgpu::TextureViewDescriptor::default()));
        tracker.track(ResourceType::TextureView, Some("hdr_target_view"));

        let depth = device.create_texture(&TextureDescriptor {
            label: Some("depth_target"),
            size: Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Depth32Float,
            usage: TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        tracker.track(ResourceType::Texture, Some("depth_target"));

        let depth_view = Arc::new(depth.create_view(&wgpu::TextureViewDescriptor::default()));
        tracker.track(ResourceType::TextureView, Some("depth_target_view"));

        Self {
            texture,
            view,
            depth,
            depth_view,
            format,
            width,
            height,
        }
    }
}

// ─── RenderGraph ─────────────────────────────────────────────────────────────

/// Manages the ordered render pass sequence and the HDR offscreen target.
pub struct RenderGraph {
    device: Arc<Device>,
    queue: Arc<Queue>,
    pub hdr: HdrTarget,
    surface_format: TextureFormat,
    pub restir: RestirRenderer,
}

impl RenderGraph {
    pub fn new(
        device: Arc<Device>,
        queue: Arc<Queue>,
        config: &SurfaceConfiguration,
        tracker: &mut ResourceTracker,
    ) -> Self {
        let hdr = HdrTarget::new(&device, tracker, config.width.max(1), config.height.max(1));
        let restir = RestirRenderer::new(RenderParams::default());
        Self {
            device,
            queue,
            hdr,
            surface_format: config.format,
            restir,
        }
    }

    pub fn queue(&self) -> &Arc<Queue> {
        &self.queue
    }

    pub fn surface_format(&self) -> TextureFormat {
        self.surface_format
    }

    pub fn device(&self) -> &Arc<Device> {
        &self.device
    }

    /// Execute all pre-post render passes.
    /// Returns the HDR texture view for post-stack consumption.
    pub fn render_scene(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        world_state: &WorldState,
        mesh_renderer: &MeshRenderer,
        _queue: &Queue,
        view_proj: &Mat4,
        camera_pos: &Vec3,
        time: f32,
    ) -> Arc<TextureView> {
        // ── ReSTIR Pass ──────────────────────────────────────────────────────────
        {
            use cuii3d_world::restir::{Scene, Camera, CameraSettings};
            use cuii3d_math::restir::transform::Transform;

            let scene = Scene::empty();
            let camera = Camera::new(
                Transform::identity(),
                CameraSettings::default(),
            );

            if let Ok(output) = self.restir.render_frame(&scene, &camera) {
                // Convert Vec<Vec3> to Vec<[f32; 4]> for Rgba16Float
                let data: Vec<f32> = output.color.iter()
                    .flat_map(|c| [c.x, c.y, c.z, 1.0])
                    .collect();

                self.queue.write_texture(
                    wgpu::TexelCopyTextureInfo {
                        texture: &self.hdr.texture,
                        mip_level: 0,
                        origin: wgpu::Origin3d::ZERO,
                        aspect: wgpu::TextureAspect::All,
                    },
                    bytemuck::cast_slice(&data),
                    wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(16 * 4), // 4 floats * 4 bytes
                        rows_per_image: Some(self.hdr.height),
                    },
                    Extent3d {
                        width: self.hdr.width,
                        height: self.hdr.height,
                        depth_or_array_layers: 1,
                    },
                );
            }
        }

        // ── Depth pre-pass ────────────────────────────────────────────────────
        {
            let _depth_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("depth_prepass"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.hdr.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            // Currently empty: depth pre-pass logic would go here.
        }

        // ── PBR forward pass → HDR target ─────────────────────────────────────
        {
            let mut pbr_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("pbr_forward"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.hdr.view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.05,
                            g: 0.05,
                            b: 0.1,
                            a: 1.0,
                        }),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {

                    view: &self.hdr.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            mesh_renderer.render(
                &mut pbr_pass,
                world_state,
                self.queue(),
                view_proj,
                camera_pos,
                time,
                &[],
            );
        }

        Arc::clone(&self.hdr.view)
    }

    /// Resize the HDR target when window resizes.
    pub fn resize(&mut self, w: u32, h: u32, tracker: &mut ResourceTracker) {
        self.hdr = HdrTarget::new(&self.device, tracker, w.max(1), h.max(1));
    }
}
