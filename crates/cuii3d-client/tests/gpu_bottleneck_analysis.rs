use std::sync::Arc;
use wgpu::util::DeviceExt;
use cuii3d_render::sdf_renderer::SdfRenderer;
use cuii3d_render::raytrace::path_tracer::{PathTracer, PathTracerConfig, PathTracerResources};
use cuii3d_render::post_process::PostStack;
use cuii3d_render::pbr_material_manager::PbrMaterialManager;
use cuii3d_render::sdf_scene::{GameplaySdfSystem, arcane_nexus_sdf};
use cuii3d_profiler::gpu::GpuProfiler;
use glam::{Mat4, Vec4};

async fn setup_headless_gpu() -> (Arc<wgpu::Device>, Arc<wgpu::Queue>) {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::default(),
        compatible_surface: None,
        force_fallback_adapter: false,
    }).await.expect("Failed to find adapter");

    let (device, queue) = adapter.request_device(
        &wgpu::DeviceDescriptor {
            required_features: wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS,
            ..Default::default()
        },
    ).await.expect("Failed to create device");

    (Arc::new(device), Arc::new(queue))
}

#[test]
fn analyze_gpu_bottlenecks() {
    pollster::block_on(async {
        let (device, queue) = setup_headless_gpu().await;
        let mut profiler = GpuProfiler::new(device.clone(), queue.clone());
        
        // Setup Camera / Global Uniforms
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
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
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

        // Setup Render Targets
        let hdr_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("HDR Target"),
            size: wgpu::Extent3d { width: 1920, height: 1080, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::STORAGE_BINDING,
            view_formats: &[],
        });
        let hdr_view = Arc::new(hdr_texture.create_view(&wgpu::TextureViewDescriptor::default()));
        
        let ldr_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("LDR Target"),
            size: wgpu::Extent3d { width: 1920, height: 1080, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Bgra8UnormSrgb,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let ldr_view = Arc::new(ldr_texture.create_view(&wgpu::TextureViewDescriptor::default()));

        let depth_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Depth Target"),
            size: wgpu::Extent3d { width: 1920, height: 1080, depth_or_array_layers: 1 },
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

        // 1. PBR Setup (Simulated high load via clear pass for now)
        let pbr_manager = PbrMaterialManager::new(&device);
        let sdf_system = GameplaySdfSystem::new(&device, tracker.clone(), mem_profiler.clone());
        let bvh_layout = cuii3d_render::bvh_gpu::BvhGpu::create_layout(&device);
        let sdf_renderer = SdfRenderer::new(&device, &queue, &bvh_layout);
        let bvh_gpu = cuii3d_render::bvh_gpu::BvhGpu::new(&device, wgpu::TextureFormat::Rgba16Float, &[]).expect("Failed to create BVH");
        let mut post = PostStack::new(
            device.clone(),
            &queue,
            tracker.clone(),
            mem_profiler.clone(),
            wgpu::TextureFormat::Bgra8UnormSrgb,
            1920,
            1080,
            support,
        );

        // 2. Path Tracer Setup (Heavy Scene)
        let mut path_tracer = PathTracer::new(PathTracerConfig::default());
        path_tracer.init(&device).expect("Failed to init PathTracer");
        
        let mut pt_res = PathTracerResources::new();
        let mut triangles = Vec::new();
        for i in 0..1000 {
            triangles.push(cuii3d_render::raytrace::bvh::Triangle {
                v0: glam::Vec3::new(i as f32, 0.0, 0.0),
                v1: glam::Vec3::new(0.0, i as f32, 0.0),
                v2: glam::Vec3::new(0.0, 0.0, i as f32),
                index: i as u32,
            });
        }
        pt_res.build_bvh(&triangles);
        path_tracer.prepare_gpu_resources(&device, &queue, &pt_res, 1920, 1080);
        
        let pt_bg = path_tracer.get_bind_group(&device, &hdr_view, &depth_view);
        let pt_wf_bg = path_tracer.get_wavefront_bind_group(&device);
        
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

        // Setup PBR Bind Group for Path Tracer

        let pbr_bind_group = pbr_manager.create_array_bind_group(&device, &post.sampler)
            .expect("Failed to create PBR array bind group");

        println!("Starting GPU Bottleneck Analysis (High Entity Scene)...");
        
        for frame in 0..2 {
            let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
            
            // PBR Pass
            profiler.begin_section("pbr_forward", &mut encoder);
            {
                let _rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("PBR Forward Benchmark"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &*hdr_view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
                    })],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &*depth_view,
                        depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                        stencil_ops: None,
                    }),
                    ..Default::default()
                });
            }
            profiler.end_section("pbr_forward", &mut encoder);
            
            // Path Tracer Pass
            profiler.begin_section("path_tracer", &mut encoder);
            path_tracer.dispatch_wavefront(
                &mut encoder,
                1920,
                1080,
                &pt_bg,
                &pt_wf_bg,
                &pbr_bind_group,
            );
            profiler.end_section("path_tracer", &mut encoder);
            
            // SDF Procedural Pass
            profiler.begin_section("sdf_procedural", &mut encoder);
                      sdf_renderer.render_items(
                          &device,
                          &queue,
                          &mut encoder,
                          &sdf_system,
                          &*hdr_view,
                          &*depth_view,
                          &pbr_manager,
                          &post.sampler,
                          &bind_group_0,
                          &bvh_gpu,
                          &Mat4::IDENTITY,
                      );



            profiler.end_section("sdf_procedural", &mut encoder);
            
            // Post Process Pass
            profiler.begin_section("post_process", &mut encoder);
            post.render(
                &mut encoder,
                &device,
                &queue,
                hdr_view.clone(),
                ldr_view.clone(),
            );
            profiler.end_section("post_process", &mut encoder);
            
            profiler.resolve(&mut encoder);
            queue.submit(Some(encoder.finish()));
            
            if frame > 0 {
                profiler.read_results(&device, &queue);
                println!("Frame {}:", frame);
                for (name, duration) in &profiler.last_results {
                    println!("  {}: {:?}", name, duration);
                }
            }
        }
    });
}
