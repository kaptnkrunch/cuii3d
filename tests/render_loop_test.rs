//! Phase 2 integration test — render graph + post-stack offline validation.
//!
//! These tests run without a real window by using wgpu's Vulkan/DX12/GL
//! backend with a headless (no-surface) device.  They verify pipeline
//! creation succeeds and the post-stack produces correctly-sized textures.

#[cfg(test)]
mod render_loop_tests {
    use std::sync::Arc;
    use wgpu::{DeviceDescriptor, InstanceDescriptor, TextureFormat};

    /// Request a headless (no surface) wgpu device for offline testing.
    fn headless_device() -> Option<(wgpu::Device, wgpu::Queue)> {
        let instance = wgpu::Instance::new(InstanceDescriptor::default());
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::None,
            compatible_surface: None,
            force_fallback_adapter: true,
        }))?;
        Some(pollster::block_on(adapter.request_device(&DeviceDescriptor::default(), None)).ok()?)
    }

    #[test]
    fn test_post_stack_resize() {
        let Some((device, queue)) = headless_device() else {
            return;
        };
        let mut post = cuii3d_client::render::PostStack::new(
            &device,
            &queue,
            TextureFormat::Bgra8UnormSrgb,
            1280,
            720,
        );
        // Must not panic on resize
        post.resize(&device, 1920, 1080);
        post.resize(&device, 320, 180);
    }

    #[test]
    fn test_post_stack_resize() {
        let Some((device, queue)) = headless_device() else {
            return;
        };
        let mut post = rustengine_client::render::PostStack::new(
            &device,
            &queue,
            TextureFormat::Bgra8UnormSrgb,
            1280,
            720,
        );
        // Must not panic on resize
        post.resize(&device, 1920, 1080);
        post.resize(&device, 320, 180);
    }

    #[test]
    fn test_render_graph_creates_hdr_target() {
        let Some((device, queue)) = headless_device() else {
            return;
        };
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: TextureFormat::Bgra8UnormSrgb,
            width: 1920,
            height: 1080,
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        let graph = cuii3d_client::render::RenderGraph::new(
            std::sync::Arc::new(device),
            std::sync::Arc::new(queue),
            &config,
        );
        assert_eq!(graph.hdr.width, 1920);
        assert_eq!(graph.hdr.height, 1080);
    }

    #[test]
    fn test_frame_pacer_ticks() {
        use cuii3d_client::render::FramePacer;
        let mut pacer = FramePacer::new(144);
        let dt = pacer.tick();
        assert!(dt >= 0.0, "dt must be non-negative");
        assert!(pacer.frame_ms_budget() > 0.0);
    }

    #[test]
    fn test_pipeline_integration() {
        let Some((device, queue)) = headless_device() else {
            return;
        };
        let device_arc = std::sync::Arc::new(device);
        let queue_arc = std::sync::Arc::new(queue);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            format: TextureFormat::Bgra8UnormSrgb,
            width: 1920,
            height: 1080,
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };

        let graph = cuii3d_client::render::RenderGraph::new(
            Arc::clone(&device_arc),
            Arc::clone(&queue_arc),
            &config,
        );

        let mut post = cuii3d_client::render::PostStack::new(
            Arc::clone(&device_arc),
            Arc::clone(&queue_arc),
            config.format,
            config.width,
            config.height,
        );

        let hdr_view = &graph.hdr.view;

        // Create a dummy output texture to act as the surface
        let output_texture = device_arc.create_texture(&wgpu::TextureDescriptor {
            label: Some("dummy_output"),
            size: wgpu::Extent3d {
                width: config.width,
                height: config.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: config.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[config.format],
        });
        let output_view = output_texture.create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = device_arc.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("test_encoder"),
        });

        // Execute the post-stack
        post.render(
            &mut encoder,
            &device_arc,
            &queue_arc,
            hdr_view,
            &output_view,
            config.width,
            config.height,
        );

        // Submit and ensure no panic
        queue_arc.submit(Some(encoder.finish()));
    }
}
