//! Client Application - Unified entry point for the Cuii3D client
//!
//! This module provides the high-level client application that ties together:
//! - RenderLoop (wgpu device, surface, swap chain)
//! - RenderGraph (depth prepass, PBR forward)
//! - PostStack (bloom, ACES, FXAA, vignette)
//! - UI systems (MainMenu, HUD, Minimap, Lobby)
//! - Network (TCP client, server browser)
//! - Input handling
//! - Game state

use std::sync::{Arc, Mutex};
use cuii3d_render::render_loop::RenderContext;
use winit::event::{Event, WindowEvent, KeyEvent};
use winit::window::Window;
use winit::keyboard::{PhysicalKey};

use cuii3d_render::{RenderLoop, RenderLoopConfig, MeshRenderer};
use crate::ui::{MainMenu, ImGuiContext, DisplaySettingsWindow, Hud, MultiplayerLobby, DevConsole};
use crate::main_menu_scene::MainMenuScene;
use cuii3d_net::client::TcpClient;
pub mod test_gui;
use test_gui::NetworkTestGui;
use cuii3d_profiler::Profiler;
use crate::input::{InputBridge, InputComponent, InputVelocitySystem, MovementSettings, Velocity};
use cuii3d_render::light_manager::LightManager;
use cuii3d_render::{RenderComponent, Transform};
use cuii3d_world::{Entity, World};
use cuii3d_world::update_thread::{WorldStateBuffer, WorldUpdateHandle, spawn_update_thread};
use crate::game::simulation::WorldSimulation;
use glam::{Mat4, Vec3};
 
/// High-level client application state
pub struct ClientApp {
    pub render_context: RenderContext,
    pub render_loop: RenderLoop,
    pub mesh_renderer: MeshRenderer,
    pub player_entity: Entity,
    pub dummy_mesh: Arc<cuii3d_render::Mesh>,
    pub dummy_material: Arc<cuii3d_render::MeshMaterial>,
    
    // Input
    pub input_bridge: Arc<Mutex<InputBridge>>,
    
    // UI
    pub imgui_ctx: ImGuiContext,
    pub imgui_renderer: crate::imgui_wgpu::Renderer,
    pub main_menu: MainMenu,
    pub display_settings: DisplaySettingsWindow,
    pub network_gui: NetworkTestGui,
    pub hud: Hud,
    pub lobby: MultiplayerLobby,
    pub dev_console: DevConsole,
    pub main_menu_scene: MainMenuScene,
    pub tuning_config: Arc<Mutex<cuii3d_render::post_process::PostProcessTuningConfig>>,
    #[cfg(debug_assertions)]
    pub post_process_debug: Arc<Mutex<crate::ui::post_process_debug::PostProcessDebugWindow>>,
    pub light_manager: LightManager,
    // Network
    pub tcp_client: TcpClient,
    
    // Camera
    pub camera_pos: Vec3,
    pub camera_yaw: f32,
    pub camera_pitch: f32,
    pub mouse_captured: bool,
    
    // Timing
    pub profiler: Profiler,
    pub last_frame: std::time::Instant,
    pub fps_counter: u32,
    pub fps_timer: std::time::Instant,
    
    // State
    pub connected: bool,
    pub in_game: bool,
    pub running: bool,
    pub benchmark_mode: bool,
    pub benchmark_frames: u64,
    pub total_batches: u64,

    // Decoupled World
    pub world_state_buffer: Arc<WorldStateBuffer>,
    pub update_handle: WorldUpdateHandle,
}

impl ClientApp {
    /// Create a new client application
    pub async fn new(
        window: Arc<winit::window::Window>,
        config: RenderLoopConfig,
        tuning_config: Arc<Mutex<cuii3d_render::post_process::PostProcessTuningConfig>>,
        benchmark_mode: bool,
        combustion_factory: Box<dyn cuii3d_physics::CombustionSolverFactory>,
        procedural_factory: Box<dyn cuii3d_render::ProceduralGeneratorFactory>,
        asset_factory: Box<dyn cuii3d_assets::AssetProviderFactory>,
    ) -> Self {
        log::info!("[ClientApp] Initializing render loop...");
        
        let combustion_solver = combustion_factory.create_solver([100, 20, 100], 1.0);
        let ca_system = procedural_factory.create_generator(128, 42);
        let asset_provider = asset_factory.create_provider();

        let mut render_context = RenderContext::new(
            window.clone(),
            config,
            Arc::clone(&tuning_config),
            combustion_solver,
            ca_system,
            asset_provider,
        ).await;
        
        let render_loop = RenderLoop::new(
            &render_context,
            &mut render_context.resource_tracker.lock().unwrap(),
            render_context.config.format,
        );


        
        log::info!("[ClientApp] Render system ready");
        
        // Create ECS world
        let mut world = World::new();
        
        // Mesh renderer
        let mut mesh_renderer = MeshRenderer::new(
            &render_context,
            render_context.config.format,
        );
        
        let dummy_mesh = Arc::new(cuii3d_render::Mesh {
            vertex_buffer: render_context.create_buffer(&wgpu::BufferDescriptor {
                label: Some("dummy_vb"),
                size: 0,
                usage: wgpu::BufferUsages::VERTEX,
                mapped_at_creation: false,
            }, Some("dummy_vb")),
            index_buffer: render_context.create_buffer(&wgpu::BufferDescriptor {
                label: Some("dummy_ib"),
                size: 0,
                usage: wgpu::BufferUsages::INDEX,
                mapped_at_creation: false,
            }, Some("dummy_ib")),
            index_count: 0,
        });
        let dummy_material = Arc::new(cuii3d_render::MeshMaterial::default());

        // Initialize Main Menu Scene and its sandbox
        let mut config_manager = crate::config::ConfigManager::new("game.ini");
        let game_settings = config_manager.load();
        let mut main_menu_scene = MainMenuScene::new(&game_settings);
        main_menu_scene.init_sandbox(&mut world, &mut render_context, &mut mesh_renderer);
        
        // Spawn player entity
        let player_entity = world.spawn();
        world.insert(player_entity, InputComponent::default());
        world.insert(player_entity, Velocity {
            linear: Vec3::ZERO.into(),
            angular: Vec3::ZERO.into(),
        });
        world.insert(player_entity, Transform::default());
        
        // Input system
        let mut input_bridge = InputBridge::new();
        input_bridge.set_player(player_entity);
        let input_bridge = Arc::new(Mutex::new(input_bridge));
        
        let movement_settings = MovementSettings {
            move_speed: 8.0,
            sprint_multiplier: 1.8,
            jump_velocity: 8.0,
            mouse_sensitivity: 0.002,
            invert_mouse_y: false,
            gravity: -20.0,
            damping: 0.85,
            grounded: true,
        };
        let movement_system = InputVelocitySystem::with_settings(movement_settings);
        
        // UI systems
        let mut imgui_ctx = ImGuiContext::new();
        let imgui_renderer = crate::imgui_wgpu::Renderer::new(
            &render_context.device,
            &render_context.queue,
            imgui_ctx.context_mut(),
            render_context.config.format,
        );
        let main_menu = MainMenu::new();
        let display_settings = DisplaySettingsWindow::new();
        let hud = Hud::new();
        let lobby = MultiplayerLobby::new(false);
        let mut light_manager = LightManager::new();
        for light in cuii3d_render::create_default_lights() {
            light_manager.add_light(light);
        }
        // Network
        let tcp_client = TcpClient::new();
        let network_gui = NetworkTestGui::new().with_server_address("127.0.0.1:7777");
        
        // Camera
        let camera_pos = Vec3::new(0.0, 2.0, 5.0);
        let camera_yaw: f32 = 0.0;
        let camera_pitch: f32 = -0.2;
        
        // Profiler
        let profiler = Profiler::new(120);
        
        // Decoupled World Setup
        let world_state_buffer = Arc::new(WorldStateBuffer::new(3));
        let simulation = WorldSimulation::new(
            world,
            Arc::clone(&input_bridge),
            movement_system,
            Arc::clone(&world_state_buffer),
        );
        
        let update_handle = simulation.spawn();
        
        Self {
            render_context,
            render_loop,
            mesh_renderer,
            player_entity,
            dummy_mesh,
            dummy_material,
            input_bridge,
            imgui_ctx,
            imgui_renderer,
            main_menu: MainMenu::new(), // Re-init as we moved the original to simulation
            display_settings,
            network_gui,
            hud,
            lobby,
            dev_console: DevConsole::new(),
            main_menu_scene,
            #[cfg(debug_assertions)]
            post_process_debug: Arc::new(Mutex::new(crate::ui::post_process_debug::PostProcessDebugWindow::new(Arc::clone(&tuning_config)))),
            tuning_config: Arc::clone(&tuning_config),
            light_manager,
            tcp_client,
            camera_pos,
            camera_yaw,
            camera_pitch,
            mouse_captured: false,
            profiler,
            last_frame: std::time::Instant::now(),
            fps_counter: 0,
            fps_timer: std::time::Instant::now(),
            connected: false,
            in_game: false,
            running: true,
            benchmark_mode,
            benchmark_frames: 0,
            total_batches: 0,
            world_state_buffer,
            update_handle,
        }
    }

    
    /// Check if running
    pub fn is_running(&self) -> bool {
        self.running
    }
    
    pub fn process_event(&mut self, event: &Event<()>, _window: &Window) {
        if let Event::WindowEvent { event: window_event, .. } = event {

            // Bridge window events to ImGui
            let io = self.imgui_ctx.context_mut().io_mut();
            match window_event {
                WindowEvent::CloseRequested => {
                    self.running = false;
                }
                WindowEvent::KeyboardInput { event, .. } => {
                    if let KeyEvent {
                        physical_key: PhysicalKey::Code(keycode),
                        state,
                        ..
                    } = event {
                        self.input_bridge.lock().unwrap().on_key_event(*keycode, *state);
                        
                        let imgui_key = match keycode {
                            winit::keyboard::KeyCode::KeyA => Some(imgui::Key::A),
                            winit::keyboard::KeyCode::KeyB => Some(imgui::Key::B),
                            winit::keyboard::KeyCode::KeyC => Some(imgui::Key::C),
                            winit::keyboard::KeyCode::KeyD => Some(imgui::Key::D),
                            winit::keyboard::KeyCode::KeyE => Some(imgui::Key::E),
                            winit::keyboard::KeyCode::KeyF => Some(imgui::Key::F),
                            winit::keyboard::KeyCode::KeyG => Some(imgui::Key::G),
                            winit::keyboard::KeyCode::KeyH => Some(imgui::Key::H),
                            winit::keyboard::KeyCode::KeyI => Some(imgui::Key::I),
                            winit::keyboard::KeyCode::KeyJ => Some(imgui::Key::J),
                            winit::keyboard::KeyCode::KeyK => Some(imgui::Key::K),
                            winit::keyboard::KeyCode::KeyL => Some(imgui::Key::L),
                            winit::keyboard::KeyCode::KeyM => Some(imgui::Key::M),
                            winit::keyboard::KeyCode::KeyN => Some(imgui::Key::N),
                            winit::keyboard::KeyCode::KeyO => Some(imgui::Key::O),
                            winit::keyboard::KeyCode::KeyP => Some(imgui::Key::P),
                            winit::keyboard::KeyCode::KeyQ => Some(imgui::Key::Q),
                            winit::keyboard::KeyCode::KeyR => Some(imgui::Key::R),
                            winit::keyboard::KeyCode::KeyS => Some(imgui::Key::S),
                            winit::keyboard::KeyCode::KeyT => Some(imgui::Key::T),
                            winit::keyboard::KeyCode::KeyU => Some(imgui::Key::U),
                            winit::keyboard::KeyCode::KeyV => Some(imgui::Key::V),
                            winit::keyboard::KeyCode::KeyW => Some(imgui::Key::W),
                            winit::keyboard::KeyCode::KeyX => Some(imgui::Key::X),
                            winit::keyboard::KeyCode::KeyY => Some(imgui::Key::Y),
                            winit::keyboard::KeyCode::KeyZ => Some(imgui::Key::Z),
                            winit::keyboard::KeyCode::Enter => Some(imgui::Key::Enter),
                            winit::keyboard::KeyCode::Escape => Some(imgui::Key::Escape),
                            winit::keyboard::KeyCode::Backspace => Some(imgui::Key::Backspace),
                            winit::keyboard::KeyCode::Tab => Some(imgui::Key::Tab),
                            winit::keyboard::KeyCode::Space => Some(imgui::Key::Space),
                            _ => None,
                        };
                        if let Some(k) = imgui_key {
                            io.add_key_event(k, *state == winit::event::ElementState::Pressed);
                        }
                    }
                }
                WindowEvent::CursorMoved { position, .. } => {
                    self.input_bridge.lock().unwrap().on_mouse_position((position.x as f32, position.y as f32));
                    io.mouse_pos = [position.x as f32, position.y as f32];
                }
                WindowEvent::MouseInput { state, button, .. } => {
                    self.input_bridge.lock().unwrap().on_mouse_button(*button, *state);
                    // Map winit mouse buttons to ImGui mouse buttons
                    let imgui_btn = match button {
                        winit::event::MouseButton::Left => imgui::MouseButton::Left,
                        winit::event::MouseButton::Right => imgui::MouseButton::Right,
                        winit::event::MouseButton::Middle => imgui::MouseButton::Middle,
                        _ => return,
                    };
                    io.add_mouse_button_event(imgui_btn, *state == winit::event::ElementState::Pressed);
                }
                WindowEvent::MouseWheel { delta, .. } => {
                    if let winit::event::MouseScrollDelta::LineDelta(_dx, dy) = delta {
                        self.input_bridge.lock().unwrap().on_scroll(*dy);
                        io.add_mouse_wheel_event([0.0, *dy]);
                    }
                }
                _ => {}
            }
        }
    }

    fn run_benchmark_tick(&mut self, _dt: f32) {
        self.benchmark_frames += 1;
        
        if self.benchmark_frames >= 100 {
            self.write_benchmark_report();
            self.running = false;
        }
    }

    fn write_benchmark_report(&self) {
        log::info!("[Benchmark] Completed {} frames", self.benchmark_frames);
    }

    
    /// Update game state

    pub fn update(&mut self, dt: f32) {
        if self.benchmark_mode {
            self.run_benchmark_tick(dt);
            return;
        }

        // Update main menu scene
        if !self.in_game {
            self.main_menu_scene.update(dt);
        }
        
        // FPS counter
        self.fps_counter += 1;
        if self.fps_timer.elapsed().as_secs_f32() >= 1.0 {
            self.fps_counter = 0;
            self.fps_timer = std::time::Instant::now();
        }
        
        // Clear frame state
        self.input_bridge.lock().unwrap().clear_frame_state();
    }

    
    /// Render one frame — 3-D scene + post-processing + HUD overlay.
    pub fn render(&mut self) -> Result<(), ()> {
        let dt = self.last_frame.elapsed().as_secs_f32();
        self.last_frame = std::time::Instant::now();

        // Get interpolated world state
        let world_state = if let Some((prev, next)) = self.world_state_buffer.get_interpolation_pair() {
            let alpha = (dt % (1.0/60.0)) / (1.0/60.0);
            cuii3d_world::snapshot::interpolate_states(&prev, &next, alpha)
        } else {
            self.world_state_buffer.latest().unwrap_or_else(|| {
                // Fallback if no snapshots yet
                cuii3d_world::snapshot::WorldState {
                    tick: 0,
                    timestamp: 0.0,
                    entity_states: std::collections::HashMap::new(),
                }
            })
        };

        // Collect lights from manager
        let lights: Vec<cuii3d_render::MeshLight> = self.light_manager
            .lights
            .iter()
            .map(|l| cuii3d_render::MeshLight {
                position: [l.position[0], l.position[1], l.position[2], 1.0],
                color: [l.color[0], l.color[1], l.color[2], 1.0],
                intensity: l.intensity,
                _pad: [0.0; 3],
            })
            .collect();
        
        // Compute view/projection
        let aspect = self.render_context.config.width as f32 / self.render_context.config.height as f32;
        let proj = Mat4::perspective_rh(std::f32::consts::FRAC_PI_4, aspect, 0.1, 1000.0);
        
        let view = if !self.in_game {
            self.main_menu_scene.get_view_matrix()
        } else {
            let forward = Vec3::new(
                self.camera_yaw.sin() * self.camera_pitch.cos(),
                self.camera_pitch.sin(),
                -self.camera_yaw.cos() * self.camera_pitch.cos(),
            )
            .normalize();
            let right = forward.cross(Vec3::Y).normalize();
            let up = right.cross(forward).normalize();
            Mat4::look_at_rh(self.camera_pos, self.camera_pos + forward, up)
        };
        let view_proj = proj * view;
        
        // Update ImGui IO
        let io = self.imgui_ctx.context_mut().io_mut();
        io.display_size = [
            self.render_context.config.width as f32,
            self.render_context.config.height as f32,
        ];
        io.display_framebuffer_scale = [1.0, 1.0];
        io.delta_time = dt.max(f32::EPSILON);
        
        // Build HUD frame
        self.hud.tick();
        
        // Update memory diagnostics
        self.hud.memory_diagnostics.update(
            &self.render_context.memory_profiler.lock().unwrap_or_else(|e| panic!("Mutex poisoned: {:?}", e)),
            &self.render_context.texture_pool,
            &self.render_context.degradation_manager.lock().unwrap_or_else(|e| panic!("Mutex poisoned: {:?}", e)),
        );
        
        let display_size = [self.render_context.config.width as f32, self.render_context.config.height as f32];

        // Capture dependencies to avoid borrow checker conflicts in closures
        let mesh_renderer = &self.mesh_renderer;
        let queue = Arc::clone(&self.render_context.queue);
        let camera_pos = self.camera_pos;
        let view_proj = view_proj;
        let _dummy_mesh = Arc::clone(&self.dummy_mesh);
        let _dummy_material = Arc::clone(&self.dummy_material);
        #[cfg(debug_assertions)]
        let post_process_debug = Arc::clone(&self.post_process_debug);

        // Render scene + post + HUD overlay in one encoder / present cycle
        let result = self.render_loop.render_frame(
            &mut self.render_context,
            &world_state,
            mesh_renderer,
            &queue,
            &view_proj,
            &camera_pos,
            dt,
            &lights,
            &self.tuning_config.lock().unwrap(),
            dt,
        );
        
        if let Ok((mut encoder, output)) = result {
            let final_view = output.texture.create_view(&wgpu::TextureViewDescriptor::default());
            
            // Build ImGui UI
            let ui = self.imgui_ctx.new_frame(dt);
            log::info!("[Render] ImGui frame started");

            self.hud.render(ui, display_size);
            
            #[cfg(debug_assertions)]
            {
                if let Ok(mut debug) = self.post_process_debug.lock() {
                    debug.render(ui);
                }
            }

            log::info!("[Render] Drawing MainMenu and Lobby forced");
            let connect_requested = std::cell::Cell::new(None);
            self.main_menu.draw(ui, |address: &str| {
                connect_requested.set(Some(address.to_owned()));
            });
            if let Some(addr) = connect_requested.take() {
                log::info!("[client] connect requested to {}", addr);
                self.connected = true;
            }
            self.display_settings.render(ui);
            self.lobby.draw(ui);
            if self.lobby.is_game_started() {
                self.in_game = true;
            }

            let draw_data = self.imgui_ctx.render();

            {
                let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("hud_overlay"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &final_view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Load,
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                    timestamp_writes: None,
                });
                self.imgui_renderer.render(&self.render_context.device, &queue, &mut render_pass, draw_data);
            }
            
            queue.submit(std::iter::once(encoder.finish()));
            output.present();
        } else {
            return Err(());
        }
        
        // Update profiler stats
        let frame_time = cuii3d_profiler::FrameTime {
            total_ms: dt * 1000.0,
            cpu_ms: dt * 1000.0 * 0.5, // Simplified for now
            gpu_ms: dt * 1000.0 * 0.5,
            render_ms: dt * 1000.0 * 0.4,
            physics_ms: dt * 1000.0 * 0.1,
            audio_ms: dt * 1000.0 * 0.05,
            network_ms: dt * 1000.0 * 0.05,
            script_ms: dt * 1000.0 * 0.1,
        };
        self.profiler.record_frame(frame_time);
        
        Ok(())
    }
}

 
// Rust guideline compliant 2026-02-21

