//! Render loop and context management.

use std::sync::{Arc, Mutex};
use glam::{Vec3, Mat4};
use winit::window::Window;
use wgpu::{
    Device, Queue, 
    Surface, SurfaceConfiguration, CommandEncoder, TextureView,
};
use crate::types::{MeshLight, Frustum};
use crate::{DegradationManager, MemoryProfiler, TexturePool};

use cuii3d_common::combustion_types::CombustionInterface;
use cuii3d_world::procedural::ProceduralGenerator;
use cuii3d_world::services::assets::AssetProvider;

pub struct RenderLoopConfig {
    pub width: u32,
    pub height: u32,
    pub present_mode: wgpu::PresentMode,
    pub hdr: bool,
}

impl Default for RenderLoopConfig {
    fn default() -> Self {
        Self {
            width: 1920,
            height: 1080,
            present_mode: wgpu::PresentMode::Fifo,
            hdr: true,
        }
    }
}

pub struct RenderContext {
    pub device: Arc<Device>,
    pub queue: Arc<Queue>,
    pub surface: Option<Surface<'static>>,
    pub config: SurfaceConfiguration,
    pub render_config: RenderLoopConfig,
    pub frustum: Frustum,
    pub memory_profiler: Arc<Mutex<MemoryProfiler>>,
    pub resource_tracker: Arc<Mutex<crate::memory_tracker::ResourceTracker>>,
    pub degradation_manager: Arc<Mutex<DegradationManager>>,
    pub texture_pool: Arc<TexturePool<TextureView>>,
    pub vram_pressure: Arc<Mutex<crate::vram_pressure::VramPressureManager>>,
    pub combustion_solver: Box<dyn CombustionInterface>,
    pub ca_system: Box<dyn ProceduralGenerator>,
    pub asset_provider: Box<dyn AssetProvider>,
}

impl RenderContext {
    pub async fn new(
        window: Arc<Window>,
        render_config: RenderLoopConfig,
        _tuning_config: Arc<Mutex<crate::post_process::PostProcessTuningConfig>>,
        combustion_solver: Box<dyn CombustionInterface>,
        ca_system: Box<dyn ProceduralGenerator>,
        asset_provider: Box<dyn AssetProvider>,
    ) -> Self {
        let instance = wgpu::Instance::default();
        let surface = instance.create_surface(window).expect("Failed to create surface");
        let adapter = instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
        }).await.expect("Failed to find an appropriate adapter");

        let (device, queue) = adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: None,
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                experimental_features: wgpu::ExperimentalFeatures::disabled(),
                memory_hints: wgpu::MemoryHints::default(),
                trace: wgpu::Trace::Off,
            },
        ).await.expect("Failed to create device");

        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps.formats[0];
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: render_config.width,
            height: render_config.height,
            present_mode: render_config.present_mode,
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        Self {
            device: Arc::new(device),
            queue: Arc::new(queue),
            surface: Some(surface),
            config,
            render_config,
            frustum: Frustum::default(),
            memory_profiler: Arc::new(Mutex::new(MemoryProfiler::default())),
            resource_tracker: Arc::new(Mutex::new(crate::memory_tracker::ResourceTracker::new())),
            degradation_manager: Arc::new(Mutex::new(DegradationManager::new(1024 * 1024 * 128))),
            texture_pool: Arc::new(TexturePool::new(1024 * 1024 * 512)), // 512MB budget
            vram_pressure: Arc::new(Mutex::new(crate::vram_pressure::VramPressureManager::new())),
            combustion_solver,
            ca_system,
            asset_provider,
        }
    }

    pub fn create_buffer(&mut self, desc: &wgpu::BufferDescriptor, _label: Option<&str>) -> Arc<wgpu::Buffer> {
        let buffer = self.device.create_buffer(desc);
        Arc::new(buffer)
    }

    pub fn update_vram_metrics(&mut self) {
        let used = self.memory_profiler.lock().unwrap().current_gpu_usage();
        let available = self.memory_profiler.lock().unwrap().gpu_budget();
        
        let mut pressure = self.vram_pressure.lock().unwrap();
        pressure.update(used, available);
    }

}

use crate::post_process::PostStack;
use crate::render_graph::RenderGraph;

pub struct RenderLoop {
    pub post_stack: PostStack,
    pub render_graph: RenderGraph,
}

impl RenderLoop {
    pub fn new(
        context: &RenderContext,
        tracker: &mut crate::memory_tracker::ResourceTracker,
        format: wgpu::TextureFormat,
    ) -> Self {
        let render_graph = RenderGraph::new(
            Arc::clone(&context.device),
            Arc::clone(&context.queue),
            &context.config,
            tracker,
        );

        let post_stack = PostStack::new(
            Arc::clone(&context.device),
            &context.queue,
            tracker,
            format,
            context.render_config.width,
            context.render_config.height,
        );

        Self {
            post_stack,
            render_graph,
        }
    }

    pub fn render_frame(
        &mut self,
        context: &mut RenderContext,
        world_state: &cuii3d_world::snapshot::WorldState,
        mesh_renderer: &crate::MeshRenderer,
        _queue: &Queue,
        _view_proj: &Mat4,
        _camera_pos: &Vec3,
        _dt: f32,
        _lights: &[MeshLight],
        tuning: &crate::post_process::PostProcessTuningConfig,
        time: f32,
    ) -> Result<(wgpu::CommandEncoder, wgpu::SurfaceTexture), ()> {
        let surface = context.surface.as_ref().ok_or(())?;
        let output = match surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(tex) => tex,
            wgpu::CurrentSurfaceTexture::Suboptimal(tex) => tex,
            _ => return Err(()),
        };
        
        let view = output.texture.create_view(&wgpu::TextureViewDescriptor::default());
        
        let mut encoder = context.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Render Encoder"),
        });

        // 1. Render the world to HDR target
        let hdr_view = self.render_graph.render_scene(
            &mut encoder,
            world_state,
            mesh_renderer,
            &context.queue,
            _view_proj,
            _camera_pos,
            time,
        );

        // 2. Post-Processing
        // Use the HDR view as source and surface view as final output
        self.post_stack.render(
            &mut encoder,
            &context.device,
            &context.queue,
            hdr_view,
            Arc::new(view),
            time,
            tuning,
        );
        
        Ok((encoder, output))
    }

}
