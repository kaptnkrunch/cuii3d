//!
//! HDR Framebuffer Setup
//!
//! Creates an HDR render target with RGBA16Float format for
//! high dynamic range rendering. The scene is rendered to this
//! texture first, then tonemapping is applied for display.
//!

use wgpu::{
    Color, Device, Extent3d, LoadOp, Operations, RenderPassColorAttachment, Texture, TextureAspect,
    TextureFormat, TextureUsages, TextureView, TextureViewDescriptor,
};

/// HDR Framebuffer for rendering high dynamic range content
pub struct HdrFrameBuffer {
    /// The HDR texture (RGBA16Float format)
    pub texture: Texture,
    /// Main color view for reading
    pub color_view: TextureView,
    /// Resolution
    pub width: u32,
    pub height: u32,
}

impl HdrFrameBuffer {
    /// Create a new HDR framebuffer with the given dimensions
    pub fn new(device: &Device, width: u32, height: u32) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("HDR Framebuffer Texture"),
            size: Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            // RGBA16Float for HDR - 16 bits per channel
            format: TextureFormat::Rgba16Float,
            usage: TextureUsages::RENDER_ATTACHMENT
                | TextureUsages::TEXTURE_BINDING
                | TextureUsages::COPY_SRC
                | TextureUsages::COPY_DST,
            view_formats: &[TextureFormat::Rgba16Float],
        });

        let color_view = texture.create_view(&TextureViewDescriptor {
            label: Some("HDR Framebuffer Color View"),
            format: Some(TextureFormat::Rgba16Float),
            dimension: Some(wgpu::TextureViewDimension::D2),
            aspect: TextureAspect::All,
            base_mip_level: 0,
            mip_level_count: None,
            base_array_layer: 0,
            array_layer_count: None,
            usage: Some(
                wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            ),
        });

        Self {
            texture,
            color_view,
            width,
            height,
        }
    }

    /// Recreate the HDR framebuffer with new dimensions
    pub fn resize(&mut self, device: &Device, width: u32, height: u32) {
        *self = Self::new(device, width, height);
    }

    /// Get the render pass color attachment for rendering to HDR
    pub fn color_attachment(&self) -> RenderPassColorAttachment<'_> {
        RenderPassColorAttachment {
            view: &self.color_view,
            resolve_target: None,
            ops: Operations {
                load: LoadOp::Clear(Color {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 1.0,
                }),
                store: wgpu::StoreOp::Store,
            },
            depth_slice: None,
        }
    }
}

/// Depth buffer for the HDR pipeline
pub struct DepthBuffer {
    pub texture: Texture,
    pub view: TextureView,
    pub width: u32,
    pub height: u32,
}

impl DepthBuffer {
    pub fn new(device: &Device, width: u32, height: u32) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Depth Buffer"),
            size: Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: TextureFormat::Depth32Float,
            usage: TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[TextureFormat::Depth32Float],
        });

        let view = texture.create_view(&TextureViewDescriptor {
            label: Some("Depth Buffer View"),
            format: Some(TextureFormat::Depth32Float),
            dimension: Some(wgpu::TextureViewDimension::D2),
            ..Default::default()
        });

        Self {
            texture,
            view,
            width,
            height,
        }
    }

    pub fn resize(&mut self, device: &Device, width: u32, height: u32) {
        *self = Self::new(device, width, height);
    }
}
