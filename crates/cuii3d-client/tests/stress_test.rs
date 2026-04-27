use std::sync::{Arc, Mutex};
use wgpu::{Device, Queue, Instance, Adapter, TextureDescriptor, TextureUsages, TextureViewDescriptor};
use glam::{Mat4, Vec3};
use cuii3d_gateway::world::World;
use cuii3d_gateway::common::{RenderComponent, Transform};
use cuii3d_render::{MeshRenderer, Mesh, types::{MeshMaterial, MeshUniforms}};
use cuii3d_render::render_loop::{RenderContext, RenderLoopConfig};
use cuii3d_render::pbr_material_manager::PbrMaterialManager;
use cuii3d_render::resource_tracker::ResourceTracker;
use cuii3d_render::render_graph::RenderGraph;
use cuii3d_render::post_process::PostStack;
use cuii3d_render::raytrace::{PathTracer, PathTracerResources};
use cuii3d_render::light_manager::LightManager;
use cuii3d_render::sdf_scene::GameplaySdfSystem;
use cuii3d_render::SdfRenderer;
use cuii3d_render::fractals::FractalManager;
use cuii3d_render::TemporalReprojection;

async fn setup_headless_gpu() -> (Arc<Device>, Arc<Queue>, Adapter) {
    let _ = env_logger::builder().is_test(true).try_init();
    let instance = Instance::default();
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions::default())
        .await
        .unwrap_or_else(|e| panic!("Failed to find an appropriate adapter: {:?}", e));
    let (device, queue) = adapter
        .request_device(
            &wgpu::DeviceDescriptor {
                label: Some("Stress Test Device"),
                required_features: wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS,
                required_limits: wgpu::Limits::default(),
                memory_hints: wgpu::MemoryHints::default(),
                experimental_features: wgpu::ExperimentalFeatures::default(),
                trace: wgpu::Trace::default(),
            },
        )
        .await
        .unwrap_or_else(|e| panic!("Failed to create device: {:?}", e));
    (Arc::new(device), Arc::new(queue), adapter)
}


fn create_dummy_mesh(device: &Device) -> Mesh {
    let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("dummy_vertex_buffer"),
        size: 1024,
        usage: wgpu::BufferUsages::VERTEX,
        mapped_at_creation: false,
    });
    let index_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("dummy_index_buffer"),
        size: 1024,
        usage: wgpu::BufferUsages::INDEX,
        mapped_at_creation: false,
    });
    Mesh {
        vertex_buffer,
        index_buffer,
        index_count: 3,
    }
}

#[tokio::test]
async fn test_rendering_pipeline_stress() {
    let (device, queue, adapter) = setup_headless_gpu().await;
    let format = wgpu::TextureFormat::Rgba16Float;
    let width = 1920;
    let height = 1080;
    let support = cuii3d_render::format_support::FormatSupport::Ldr;

    let tracker = Arc::new(Mutex::new(ResourceTracker::new()));
    let profiler = Arc::new(Mutex::new(cuii3d_render::memory_profiler::MemoryProfiler::new()));
    let surface_config = wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        format,
        width,
        height,
        present_mode: wgpu::PresentMode::Fifo,
        alpha_mode: wgpu::CompositeAlphaMode::Auto,
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
    };

    let render_graph = RenderGraph::new(Arc::clone(&device), Arc::clone(&queue), &adapter, &surface_config, tracker.clone(), profiler.clone());
    let post = PostStack::new(Arc::clone(&device), &queue, tracker.clone(), profiler.clone(), format, width, height, support);
    let mut path_tracer = PathTracer::new(cuii3d_render::raytrace::PathTracerConfig::default());
    // We skip path_tracer.init if it requires specific GPU features not available in headless
    // path_tracer.init(&device).ok(); 
    let pt_resources = PathTracerResources::new();
    let light_manager = LightManager::default();
    let sdf_system = GameplaySdfSystem::new(&device, tracker.clone(), profiler.clone());
    let bvh_layout = cuii3d_render::bvh_gpu::BvhGpu::create_layout(&device);
    let sdf_renderer = SdfRenderer::new(&device, &queue, &bvh_layout);
    let fractal_manager = FractalManager::new(&device, format);
    let pbr_manager = PbrMaterialManager::new(&device);

    let temporal_reprojection = TemporalReprojection::new(&device, &mut tracker.lock().unwrap_or_else(|e| panic!("Mutex poisoned: {:?}", e)));
    let mut ctx = RenderContext {
        device: Arc::clone(&device),
        queue: Arc::clone(&queue),
        surface: None,
        config: surface_config,
        render_graph,
        temporal_reprojection,
        post,
        path_tracer,
        pt_resources,
        light_manager,
        sdf_system,
        sdf_renderer,
        fractal_manager,
        bvh_gpu: None,
        pbr_manager,
        gpu_profiler: cuii3d_profiler::gpu::GpuProfiler::new(Arc::clone(&device), Arc::clone(&queue)),
        tracker,
        memory_tracker: cuii3d_render::memory_tracker::MemoryTracker::new(),
        memory_profiler: profiler,
        degradation_manager: cuii3d_render::degradation_manager::DegradationManager::new(2 * 1024 * 1024 * 1024),
        streaming_manager: cuii3d_render::texture_streaming::TextureStreamingManager::new(),
        streaming_scheduler: cuii3d_client::assets::streaming::StreamingScheduler::new(2 * 1024 * 1024 * 1024, 4 * 1024 * 1024 * 1024),
        procedural_registry: cuii3d_client::assets::streaming::ProceduralRegistry::new(),
        combustion_solver: cuii3d_physics::combustion::CombustionSolver::new([100, 20, 100], 1.0),
    };

    let mut renderer = MeshRenderer::new(&ctx, format);
    
    let mut world = World::new();
    let num_entities = 10000;
    let num_variants = 5;

    for i in 1..=num_variants {
        renderer.add_mesh(i, create_dummy_mesh(&device));
        renderer.add_material(i, MeshMaterial {
            base_color: [i as f32 / 5.0, 0.5, 1.0 - i as f32 / 5.0, 1.0],
            metallic_roughness: [0.0, 0.0, 0.0, 0.0],
            emissive: [0.0, 0.0, 0.0, 0.0],
            flags: [0, 0, 0, 0],
        });
    }

    for i in 0..num_entities {
        let entity = world.spawn();
        let mut transform = Transform::new();
        transform.position = Vec3::new(i as f32 * 0.1, (i % 10) as f32, (i / 10) as f32);
        world.insert(entity, transform);
        
        let variant = (i % num_variants) + 1;
        world.insert(entity, RenderComponent {
            mesh_id: variant,
            material_id: variant,
        });
    }

    let view_proj = Mat4::IDENTITY;
    let camera_pos = Vec3::ZERO;
    let time = 0.0;
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor::default());

    let history_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("test_history_buffer"),
        size: 64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let history_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("test_history_layout"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }],
    });
    let history_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("test_history_bg"),
        layout: &history_layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: history_buffer.as_entire_binding(),
        }],
    });

    let texture = device.create_texture(&TextureDescriptor {
        label: Some("stress_test_target"),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba16Float,
        usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let view = Arc::new(texture.create_view(&TextureViewDescriptor::default()));
    
    let depth_texture = device.create_texture(&TextureDescriptor {
        label: Some("stress_test_depth"),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let depth_view = depth_texture.create_view(&TextureViewDescriptor::default());

    let final_texture = device.create_texture(&TextureDescriptor {
        label: Some("stress_test_final"),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let final_view = Arc::new(final_texture.create_view(&TextureViewDescriptor::default()));

    let mut total_duration = std::time::Duration::ZERO;
    let mut total_draw_calls = 0;

    for frame in 0..100 {
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        
        let start = std::time::Instant::now();
        
        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("stress_test_mesh_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &depth_view,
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

            let draw_calls = renderer.render_world(
                &mut render_pass, 
                &world, 
                &queue, 
                &view_proj, 
                &camera_pos, 
                time + frame as f32 * 0.016, 
                &ctx.pbr_manager, 
                &sampler, 
                &ctx.sdf_renderer, 
                &ctx.sdf_system,
                ctx.bvh_gpu.as_ref(),
                &history_bind_group,
            );
            total_draw_calls += draw_calls;
        }
    
        ctx.post.render(
            &mut encoder,
            &device,
            &queue,
            Arc::clone(&view),
            Arc::clone(&final_view),
        );

        let duration = start.elapsed();
        total_duration += duration;
        
        queue.submit(Some(encoder.finish()));
    }

    log::info!("System Stress Test Results:");
    log::info!("Total Entities: {}", num_entities);
    log::info!("Average Frame Time: {:?}", total_duration / 100);
    log::info!("Average Draw Calls: {}", total_draw_calls / 100);
    assert!(total_duration / 100 < std::time::Duration::from_millis(33), "Average frame time should be under 33ms");

}
// Rust guideline compliant 2026-02-21
