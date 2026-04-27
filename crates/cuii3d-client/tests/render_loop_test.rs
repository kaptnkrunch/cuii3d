//! Phase 2 integration test — render graph + post-stack offline validation.
//!
//! These tests run without a real window by using wgpu's Vulkan/DX12/GL
//! backend with a headless (no-surface) device.  They verify pipeline
//! creation succeeds and the post-stack produces correctly-sized textures.

#[cfg(test)]
mod render_loop_tests {
    use cuii3d_render::memory_profiler::MemoryProfiler;
    use cuii3d_render::post_process::PostStack;
    use cuii3d_render::resource_tracker::ResourceTracker;
    use std::sync::{Arc, Mutex};
    use wgpu::{DeviceDescriptor, InstanceDescriptor, TextureFormat};

    /// Request a headless (no surface) wgpu device for offline testing.
    fn headless_device() -> Option<(Arc<wgpu::Device>, Arc<wgpu::Queue>, wgpu::Adapter)> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::None,
            compatible_surface: None,
            force_fallback_adapter: true,
        }))
        .ok()?;
        let (device, queue) =
            pollster::block_on(adapter.request_device(&DeviceDescriptor::default())).ok()?;
        Some((Arc::new(device), Arc::new(queue), adapter))
    }

    #[test]
    fn test_post_stack_creates_without_panic() {
        let Some((device, queue, _adapter)) = headless_device() else {
            return;
        };
        let tracker = Arc::new(Mutex::new(ResourceTracker::new()));
        let profiler = Arc::new(Mutex::new(MemoryProfiler::new()));
        // PostStack construction must not panic
        let _post = PostStack::new(
            device,
            &queue,
            tracker,
            profiler,
            TextureFormat::Bgra8UnormSrgb,
            1920,
            1080,
            cuii3d_render::format_support::FormatSupport::Ldr,
            Arc::new(std::sync::Mutex::new(
                cuii3d_render::post_process::PostProcessTuningConfig::default(),
            )),
        );
    }

    #[test]
    fn test_post_stack_resize() {
        let Some((device, queue, _adapter)) = headless_device() else {
            return;
        };
        let tracker = Arc::new(Mutex::new(ResourceTracker::new()));
        let profiler = Arc::new(Mutex::new(MemoryProfiler::new()));
        let mut post = PostStack::new(
            Arc::clone(&device),
            &queue,
            tracker.clone(),
            profiler.clone(),
            TextureFormat::Bgra8UnormSrgb,
            1280,
            720,
            cuii3d_render::format_support::FormatSupport::Ldr,
            Arc::new(std::sync::Mutex::new(
                cuii3d_render::post_process::PostProcessTuningConfig::default(),
            )),
        );
        // Must not panic on resize
        post.resize(
            Arc::clone(&device),
            &queue,
            tracker.clone(),
            profiler.clone(),
            TextureFormat::Bgra8UnormSrgb,
            1920,
            1080,
            cuii3d_render::format_support::FormatSupport::Ldr,
        );
        post.resize(
            Arc::clone(&device),
            &queue,
            tracker.clone(),
            profiler.clone(),
            TextureFormat::Bgra8UnormSrgb,
            320,
            180,
            cuii3d_render::format_support::FormatSupport::Ldr,
        );
    }

    #[test]
    fn test_render_graph_creates_hdr_target() {
        let Some((device, queue, adapter)) = headless_device() else {
            return;
        };
        let tracker = Arc::new(Mutex::new(ResourceTracker::new()));
        let profiler = Arc::new(Mutex::new(MemoryProfiler::new()));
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
        let graph = cuii3d_render::RenderGraph::new(
            device, queue, &adapter, &config, tracker, profiler,
        );
        assert_eq!(graph.current_hdr().texture.get().size().width, 1920);
        assert_eq!(graph.current_hdr().texture.get().size().height, 1080);
    }

    #[test]
    fn test_frame_pacer_ticks() {
        use cuii3d_render::FramePacer;
        let mut pacer = FramePacer::new(144);
        let dt = pacer.tick();
        assert!(dt >= 0.0, "dt must be non-negative");
        assert!(pacer.frame_ms_budget() > 0.0);
    }

    #[test]
    fn test_render_graph_updates_prev_view_proj() {
        let Some((device, queue, adapter)) = headless_device() else {
            return;
        };
        let tracker = Arc::new(Mutex::new(ResourceTracker::new()));
        let profiler = Arc::new(Mutex::new(MemoryProfiler::new()));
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
        let mut graph = cuii3d_render::RenderGraph::new(
            device, queue, &adapter, &config, tracker, profiler,
        );

        let view_proj_1 = glam::Mat4::IDENTITY;
        let view_proj_2 = glam::Mat4::from_translation(glam::Vec3::new(1.0, 0.0, 0.0));

        // First frame: prev should be identity (default)
        graph.update_frame_history(&view_proj_1);
        assert_eq!(graph.frame_history().prev_view_proj, glam::Mat4::IDENTITY);

        // Second frame: prev should be view_proj_1
        graph.update_frame_history(&view_proj_2);
        assert_eq!(graph.frame_history().prev_view_proj, view_proj_1);
    }

    #[test]
    fn test_pipeline_integration() {
        let Some((device, queue, adapter)) = headless_device() else {
            return;
        };
        let tracker = Arc::new(Mutex::new(ResourceTracker::new()));
        let profiler = Arc::new(Mutex::new(MemoryProfiler::new()));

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

        let graph = cuii3d_render::RenderGraph::new(
            Arc::clone(&device),
            Arc::clone(&queue),
            &adapter,
            &config,
            tracker.clone(),
            profiler.clone(),
        );

        let mut post = PostStack::new(
            Arc::clone(&device),
            &queue,
            tracker.clone(),
            profiler.clone(),
            config.format,
            config.width,
            config.height,
            cuii3d_render::format_support::FormatSupport::Ldr,
            Arc::new(std::sync::Mutex::new(
                cuii3d_render::post_process::PostProcessTuningConfig::default(),
            )),
        );

        let hdr_view = &graph.current_hdr().view;

        // Create a dummy output texture to act as the surface
        let output_texture = device.create_texture(&wgpu::TextureDescriptor {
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

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("test_encoder"),
        });

        // Execute the post-stack
        post.render(
            &mut encoder,
            &device,
            &queue,
            graph.current_hdr().view.arc(),
            Arc::new(output_view),
        );

        // Submit and ensure no panic
        queue.submit(Some(encoder.finish()));
    }
}
