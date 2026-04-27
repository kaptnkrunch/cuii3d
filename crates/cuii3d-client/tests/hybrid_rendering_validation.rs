use std::sync::Arc;
use wgpu::util::DeviceExt;
use cuii3d_render::sdf_renderer::SdfRenderer;
use cuii3d_render::sdf_scene::{GameplaySdfSystem, arcane_nexus_sdf, SdfPrimitiveDef, SdfLayer};
use cuii3d_render::bvh_gpu::{BvhGpu, GpuTriangle};
use cuii3d_profiler::gpu::GpuProfiler;
use glam::{Mat4, Vec4, Vec3};

async fn setup_headless_gpu() -> (Arc<wgpu::Device>, Arc<wgpu::Queue>) {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface: None,
        force_fallback_adapter: false,
    }).await.expect("Failed to find adapter");

    let (device, queue) = adapter.request_device(
        &wgpu::DeviceDescriptor {
            required_features: wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS,
            required_limits: wgpu::Limits {
                max_bind_groups: 8,
                ..wgpu::Limits::default()
            },
            ..Default::default()
        },
    ).await.expect("Failed to create device");

    (Arc::new(device), Arc::new(queue))
}

fn create_box_triangles(min: Vec3, max: Vec3, mat_id: u32) -> Vec<GpuTriangle> {
    let v = [
        Vec3::new(min.x, min.y, min.z),
        Vec3::new(max.x, min.y, min.z),
        Vec3::new(max.x, max.y, min.z),
        Vec3::new(min.x, max.y, min.z),
        Vec3::new(min.x, min.y, max.z),
        Vec3::new(max.x, min.y, max.z),
        Vec3::new(max.x, max.y, max.z),
        Vec3::new(min.x, max.y, max.z),
    ];

    let indices = [
        [0, 1, 2], [0, 2, 3], // Front
        [4, 6, 5], [4, 7, 6], // Back
        [0, 4, 5], [0, 5, 1], // Bottom
        [3, 7, 2], [3, 2, 6], // Top
        [0, 3, 7], [0, 7, 4], // Left
        [1, 5, 6], [1, 6, 2], // Right
    ];

    indices.iter().map(|idx| {
        GpuTriangle {
            v0: v[idx[0]].extend(0.0).into(),
            v1: v[idx[1]].extend(0.0).into(),
            v2: v[idx[2]].extend(0.0).into(),
            material_index: mat_id,
            triangle_index: 0,
            _pad: [0, 0],
        }
    }).collect()
}

#[test]
fn validate_hybrid_rendering() {
    pollster::block_on(async {
        let (device, queue) = setup_headless_gpu().await;
        let mut profiler = GpuProfiler::new(device.clone(), queue.clone());

        // Setup Render targets
        let hdr_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("HDR Target"),
            size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::STORAGE_BINDING,
            view_formats: &[],
        });
        let hdr_view = Arc::new(hdr_texture.create_view(&wgpu::TextureViewDescriptor::default()));
        let depth_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Depth Target"),
            size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let depth_view = Arc::new(depth_texture.create_view(&wgpu::TextureViewDescriptor::default()));

        let tracker = Arc::new(std::sync::Mutex::new(cuii3d_render::resource_tracker::ResourceTracker::new()));
        let mem_profiler = Arc::new(std::sync::Mutex::new(cuii3d_render::memory_profiler::MemoryProfiler::new()));
        let support = cuii3d_render::format_support::FormatSupport::Ldr;

        // Setup SdfRenderer
        let bvh_layout = BvhGpu::create_layout(&device);
        let sdf_renderer = SdfRenderer::new(&device, &queue, &bvh_layout);
        let mut sdf_system = GameplaySdfSystem::new(&device, tracker.clone(), mem_profiler.clone());
        let mut scene = cuii3d_render::sdf_scene::MapSdfScene::new();
        scene.push_world(cuii3d_render::sdf_scene::SdfPrimitiveDef::sphere(Vec3::ZERO, 5.0, Vec3::ZERO));
        sdf_system.scene = scene;
        sdf_system.upload(&queue);

        // Global Uniforms
        let view_proj = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("ViewProj"),
            contents: bytemuck::cast_slice(&Mat4::IDENTITY.to_cols_array()),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let camera_pos_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("CameraPos"),
            contents: bytemuck::cast_slice(&Vec4::ONE.to_array()),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let bgl_0 = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("BGL_0"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                    count: None,
                },
            ],
        });
        let history_dummy = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Dummy History"),
            contents: bytemuck::cast_slice(&[0.0f32; 16]),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let bind_group_0 = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("BG_0"),
            layout: &bgl_0,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: view_proj.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: camera_pos_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 2, resource: history_dummy.as_entire_binding() },
            ],
        });

        let pbr_manager = cuii3d_render::pbr_material_manager::PbrMaterialManager::new(&device);
        let post_sampler = cuii3d_render::post_process::PostStack::new(
            Arc::clone(&device), &queue, tracker.clone(), mem_profiler.clone(),
            wgpu::TextureFormat::Bgra8UnormSrgb, 1920, 1080, support,
            Arc::new(std::sync::Mutex::new(cuii3d_render::post_process::PostProcessTuningConfig::default()))
        ).sampler;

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
                ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                count: None,
            }],
        });
        let history_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("test_history_bg"),
            layout: &history_layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: history_buffer.as_entire_binding() }],
        });

        // Build a BVH that bounds the entire scene
        let mut scene_tris = Vec::new();
        scene_tris.extend(create_box_triangles(Vec3::splat(-100.0), Vec3::splat(100.0), 0));
        let bvh_gpu = BvhGpu::new(&device, wgpu::TextureFormat::Rgba16Float, &scene_tris).expect("Failed to create BVH");

        // Benchmark Hybrid
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        profiler.begin_section("hybrid_sdf", &mut encoder);
        sdf_renderer.render_items(
            &device, &queue, &mut encoder, &sdf_system, &*hdr_view, &*depth_view,
            &pbr_manager, &post_sampler, &bind_group_0, &bvh_gpu, &Mat4::IDENTITY
        );
        profiler.end_section("hybrid_sdf", &mut encoder);
        profiler.resolve(&mut encoder);
        queue.submit(Some(encoder.finish()));
        profiler.read_results(&device, &queue);
        let hybrid_time = profiler.last_results.get("hybrid_sdf").cloned().unwrap_or_default();

        // Benchmark Standard (use a dummy BVH that doesn't prune anything)
        let dummy_tris = vec![GpuTriangle {
            v0: Vec4::splat(0.0).into(), v1: Vec4::splat(0.0).into(), v2: Vec4::splat(0.0).into(),
            material_index: 0, triangle_index: 0, _pad: [0, 0],
        }];
        // To make it act as "no hit", we should ensure the BVH root is a leaf with 0 prims or very far away.
        // Since BvhGpu::new is a black box, we'll just use a BVH with a triangle at 1e10.
        let mut far_tris = Vec::new();
        far_tris.push(GpuTriangle {
            v0: Vec4::new(1e10, 1e10, 1e10, 0.0).into(),
            v1: Vec4::new(1e10+1.0, 1e10, 1e10, 0.0).into(),
            v2: Vec4::new(1e10, 1e10+1.0, 1e10, 0.0).into(),
            material_index: 0, triangle_index: 0, _pad: [0, 0],
        });
        let bvh_dummy = BvhGpu::new(&device, wgpu::TextureFormat::Rgba16Float, &far_tris).expect("Failed to create dummy BVH");

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        profiler.begin_section("standard_sdf", &mut encoder);
        sdf_renderer.render_items(
            &device, &queue, &mut encoder, &sdf_system, &*hdr_view, &*depth_view,
            &pbr_manager, &post_sampler, &bind_group_0, &bvh_dummy, &Mat4::IDENTITY
        );
        profiler.end_section("standard_sdf", &mut encoder);
        profiler.resolve(&mut encoder);
        queue.submit(Some(encoder.finish()));
        profiler.read_results(&device, &queue);
        let standard_time = profiler.last_results.get("standard_sdf").cloned().unwrap_or_default();

        println!("Hybrid Time: {:?}", hybrid_time);
        println!("Standard Time: {:?}", standard_time);

        if standard_time > std::time::Duration::ZERO {
            let improvement = (standard_time.as_secs_f64() - hybrid_time.as_secs_f64()) / standard_time.as_secs_f64();
            println!("Improvement: {:.2}%", improvement * 100.0);
            assert!(improvement >= 0.4, "Hybrid rendering should provide at least 40% improvement, got {:.2}%", improvement * 100.0);
        }
    });
}
