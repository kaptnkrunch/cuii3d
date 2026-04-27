use wgpu::util::DeviceExt;
use cuii3d_render::raytrace::path_tracer::{
    PathTracer, PathTracerConfig, PathTracerResources, PathTracerCamera,
};
use cuii3d_render::pbr_material_manager::PbrMaterialManager;
use cuii3d_render::raytrace::bvh::Triangle;
use cuii3d_profiler::gpu::GpuProfiler;
use glam::Vec3;
use std::sync::Arc;

async fn setup_gpu() -> (wgpu::Device, wgpu::Queue) {
    let _ = env_logger::builder().is_test(true).try_init();
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface: None,
        force_fallback_adapter: false,
    }).await.unwrap_or_else(|e| panic!("Failed to find an appropriate adapter: {:?}", e));
    let (device, queue) = adapter.request_device(
        &wgpu::DeviceDescriptor {
            required_features: wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS,
            ..Default::default()
        },
    ).await.unwrap_or_else(|e| panic!("Failed to create device: {:?}", e));
    (device, queue)
}

#[test]
fn test_path_tracer_wavefront_perf() {
    pollster::block_on(async {
        let (device, queue) = setup_gpu().await;
        let device_arc = Arc::new(device);
        let queue_arc = Arc::new(queue);
        
        let mut profiler = GpuProfiler::new(device_arc.clone(), queue_arc.clone());
        
        let config = PathTracerConfig::default();
        let mut pt = PathTracer::new(config);
        
        // More complex scene to make BVH traversal meaningful
        let mut triangles = Vec::new();
        for x in -5i32..5 {
            for z in -5i32..5 {
                triangles.push(Triangle {
                    v0: Vec3::new(x as f32, 0.0, z as f32),
                    v1: Vec3::new(x as f32 + 1.0, 0.0, z as f32),
                    v2: Vec3::new(x as f32, 0.0, z as f32 + 1.0),
                    index: ((x + 5) * 10 + (z + 5)) as u32,
                });
            }
        }
        
        // ... (previous code)
        let mut resources = PathTracerResources::new();
        let build_start = std::time::Instant::now();
        resources.build_bvh(&triangles);
        let build_duration = build_start.elapsed();
        log::info!("BVH build time: {:?}", build_duration);
        pt.prepare_gpu_resources(&device_arc, &queue_arc, &resources, 256, 256);
        // ... (previous code)
        pt.init(&device_arc).unwrap_or_else(|e| panic!("Failed to init PathTracer: {:?}", e));
        let pbr_manager = PbrMaterialManager::new(&device_arc);
        let sampler = device_arc.create_sampler(&wgpu::SamplerDescriptor::default());
        let pbr_bind_group = pbr_manager.create_array_bind_group(&device_arc, &sampler).unwrap_or_else(|e| panic!("Failed to create pbr bind group: {:?}", e));
        
        let camera = PathTracerCamera {
            position: [0.0, 1.0, 5.0],
            _pad0: 0.0,
            forward: [0.0, -0.2, -1.0],
            _pad1: 0.0,
            right: [1.0, 0.0, 0.0],
            _pad2: 0.0,
            up: [0.0, 1.0, 0.0],
            _pad3: 0.0,
            fov: 45.0f32.to_radians(),
            aspect_ratio: 1.0,
            _pad4: [0.0, 0.0],
        };
        pt.update_camera(&queue_arc, &camera);
        
        // Create a dummy output texture
        let texture = device_arc.create_texture(&wgpu::TextureDescriptor {
            label: Some("PT Output Texture"),
            size: wgpu::Extent3d {
                width: 256,
                height: 256,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        
        let bind_group = pt.get_bind_group(&device_arc, &view, &view);
        let wf_bind_group = pt.get_wavefront_bind_group(&device_arc);
        
        // Warm up
        for _ in 0..5 {
            let mut encoder = device_arc.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
            pt.dispatch_wavefront(&mut encoder, 256, 256, &bind_group, &wf_bind_group, &pbr_bind_group);
            queue_arc.submit(Some(encoder.finish()));
        }
        device_arc.poll(wgpu::PollType::Poll);

        // Profiled run
        let mut encoder = device_arc.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        
        profiler.begin_section("path_tracer_wavefront", &mut encoder);
            pt.dispatch_wavefront(&mut encoder, 256, 256, &bind_group, &wf_bind_group, &pbr_bind_group);
        profiler.end_section("path_tracer_wavefront", &mut encoder);
        
        queue_arc.submit(Some(encoder.finish()));
        
        profiler.resolve(&mut device_arc.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None }));
        profiler.read_results(&device_arc, &queue_arc);
        
        log::info!("Wavefront PathTracer profiled successfully.");
    });
}

#[test]
fn test_ray_sorting_baseline() {
    pollster::block_on(async {
        let (device, queue) = setup_gpu().await;
        let device_arc = Arc::new(device);
        let queue_arc = Arc::new(queue);
        
        let mut profiler = GpuProfiler::new(device_arc.clone(), queue_arc.clone());
        
        let config = PathTracerConfig::default();
        let mut pt = PathTracer::new(config);
        
        let mut triangles = Vec::new();
        for x in -10i32..10 {
            for z in -10i32..10 {
                triangles.push(Triangle {
                    v0: Vec3::new(x as f32, 0.0, z as f32),
                    v1: Vec3::new(x as f32 + 1.0, 0.0, z as f32),
                    v2: Vec3::new(x as f32, 0.0, z as f32 + 1.0),
                    index: ((x + 10) * 20 + (z + 10)) as u32,
                });
            }
        }
        
        let mut resources = PathTracerResources::new();
        resources.build_bvh(&triangles);
        
        pt.prepare_gpu_resources(&device_arc, &queue_arc, &resources, 512, 512);
        pt.init(&device_arc).unwrap_or_else(|e| panic!("Failed to init PathTracer: {:?}", e));
        let pbr_manager = PbrMaterialManager::new(&device_arc);
        let sampler = device_arc.create_sampler(&wgpu::SamplerDescriptor::default());
        let pbr_bind_group = pbr_manager.create_array_bind_group(&device_arc, &sampler).unwrap_or_else(|e| panic!("Failed to create pbr bind group: {:?}", e));
        
        let camera = PathTracerCamera {
            position: [0.0, 1.0, 5.0],
            _pad0: 0.0,
            forward: [0.0, -0.2, -1.0],
            _pad1: 0.0,
            right: [1.0, 0.0, 0.0],
            _pad2: 0.0,
            up: [0.0, 1.0, 0.0],
            _pad3: 0.0,
            fov: 45.0f32.to_radians(),
            aspect_ratio: 1.0,
            _pad4: [0.0, 0.0],
        };
        pt.update_camera(&queue_arc, &camera);
        
        let texture = device_arc.create_texture(&wgpu::TextureDescriptor {
            label: Some("PT Output Texture"),
            size: wgpu::Extent3d {
                width: 512,
                height: 512,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        
        let bind_group = pt.get_bind_group(&device_arc, &view, &view);
        let wf_bind_group = pt.get_wavefront_bind_group(&device_arc);
        
        // Warm up
        for _ in 0..5 {
            let mut encoder = device_arc.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
            pt.dispatch_wavefront(&mut encoder, 512, 512, &bind_group, &wf_bind_group, &pbr_bind_group);
            queue_arc.submit(Some(encoder.finish()));
        }
        device_arc.poll(wgpu::PollType::Poll);

        // Profile
        let mut encoder = device_arc.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        profiler.begin_section("total_wavefront", &mut encoder);
        pt.dispatch_wavefront(&mut encoder, 512, 512, &bind_group, &wf_bind_group, &pbr_bind_group);
        profiler.end_section("total_wavefront", &mut encoder);

        queue_arc.submit(Some(encoder.finish()));
        
        profiler.resolve(&mut device_arc.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None }));
        profiler.read_results(&device_arc, &queue_arc);
        
        log::info!("Ray sorting baseline profiled successfully.");
    });
}

