use clap::Parser;
use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::event::Event;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::Window;

#[derive(Parser, Debug)]
#[command(name = "cuii3d-client", version = "0.2.1", about = "Cuii3D Client")]
struct Args {
    /// Target server address to connect to
    #[arg(long, default_value = "127.0.0.1:7777")]
    connect: String,

    /// Spawn debug UI in a separate window
    #[arg(long, default_value = "false")]
    debug_window: bool,

    /// Enable verbose logging
    #[arg(short, long)]
    verbose: bool,

    /// Run stability and performance stress tests
    #[arg(long)]
    benchmark: bool,
}

fn main() {
    let args = Args::parse();

    if args.verbose {
        env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    }

    cuii3d_profiler::install_crash_handler();

    log::info!("[Client] Initializing Unified Client...");

    let rt = tokio::runtime::Runtime::new().unwrap_or_else(|e| {
        log::error!("Failed to create Tokio runtime: {:?}", e);
        panic!("Fatal: {:?}", e);
    });
    let handle = rt.handle().clone();

    run_client_v2(&args.connect, args.debug_window, handle, args.benchmark);

    // Keep runtime alive
    rt.block_on(async {})
}

enum AppStatus {
    Uninitialized,
    Loading,
    Ready,
    Error(String),
}

struct AppRunner {
    window: Option<Arc<Window>>,
    app: Option<cuii3d_client::client_app::ClientApp>,
    status: AppStatus,
    init_rx: Option<tokio::sync::oneshot::Receiver<cuii3d_client::client_app::ClientApp>>,
    net_event_rx:
        Option<tokio::sync::mpsc::Receiver<cuii3d_net::client::tcp_client::ClientEvent>>,
    server_addr: String,
    rt_handle: tokio::runtime::Handle,
    benchmark: bool,
}

impl ApplicationHandler for AppRunner {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if !matches!(self.status, AppStatus::Uninitialized) {
            return;
        }

        log::info!("[Client] Application resumed - starting async initialization...");
        self.status = AppStatus::Loading;

        let mut attrs = winit::window::WindowAttributes::default();
        attrs.title = "Cuii3D v0.9.6".into();
        attrs.inner_size = Some(winit::dpi::LogicalSize::new(1920, 1080).into());
        attrs.resizable = true;
        
        let window = Arc::new(
            event_loop
                .create_window(attrs)
                .unwrap_or_else(|e| {
                    log::error!("Failed to create window: {:?}", e);
                    panic!("Fatal: {:?}", e);
                }),
        );
        self.window = Some(window.clone());

        let rt_handle = self.rt_handle.clone();
        let server_addr = self.server_addr.clone();
        let benchmark = self.benchmark;

        // Initialize ClientApp on the main thread since it contains non-Send ImGui types
        let app = rt_handle.block_on(async {
            let config = cuii3d_render::render_loop::RenderLoopConfig::default();
            let tuning_config = std::sync::Arc::new(std::sync::Mutex::new(
                cuii3d_render::PostProcessTuningConfig::default(),
            ));

            cuii3d_client::client_app::ClientApp::new(
                window.clone(),
                config,
                tuning_config,
                benchmark,
                Box::new(cuii3d_physics::combustion::PhysicsCombustionFactory),
                Box::new(cuii3d_ai::nca::NeuralCAFactory),
                Box::new(cuii3d_assets::factory::AssetSystemFactory),
            ).await
        });

        let mut app = app;
        app.network_gui = cuii3d_client::client_app::test_gui::NetworkTestGui::new()
            .with_server_address(&server_addr);

        app.network_gui
            .set_command_sender(app.tcp_client.command_sender());

        let cmd_sender = app.tcp_client.command_sender();
        let addr: std::net::SocketAddr = server_addr
            .parse()
            .unwrap_or_else(|_| "127.0.0.1:7777".parse().unwrap_or_else(|e| {
                log::error!("Failed to parse default address: {:?}", e);
                panic!("Fatal: {:?}", e);
            }));
        
        let _ = cmd_sender.try_send(cuii3d_net::client::tcp_client::ClientCommand::Connect {
            address: addr,
            name: "Player".to_string(),
        });

        self.app = Some(app);
        self.status = AppStatus::Ready;
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        if let (Some(app), Some(window)) = (&mut self.app, &self.window) {
            let event = Event::WindowEvent {
                window_id: id,
                event,
            };
            app.process_event(&event, window);

            if !app.is_running() {
                event_loop.exit();
            }
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if let (Some(app), Some(_window)) = (&mut self.app, &self.window) {
            if !app.is_running() {
                event_loop.exit();
                return;
            }
            if let Some(ref mut rx) = self.net_event_rx {
                while let Ok(net_event) = rx.try_recv() {
                    app.network_gui.process_event(net_event);
                }
            }
            app.network_gui.update();
            if let Err(e) = app.render() {
                log::error!("Render error: {:?}", e);
            }
        }
    }
}

fn run_client_v2(
    server_addr: &str,
    _enable_debug_window: bool,
    rt_handle: tokio::runtime::Handle,
    benchmark: bool,
) {
    log::info!("[Client] ═════════════════════════════════════════════════");
    log::info!("[Client]       NEW RENDER PIPELINE (RenderLoop + PostStack)");
    log::info!("[Client] ════════════════════════════════════════════════");
    log::info!("");

    let event_loop = EventLoop::new().unwrap_or_else(|e| {
        log::error!("Failed to create event loop: {:?}", e);
        panic!("Fatal: {:?}", e);
    });

    let mut app_runner = AppRunner {
        window: None,
        app: None,
        status: AppStatus::Uninitialized,
        init_rx: None,
        net_event_rx: None,
        server_addr: server_addr.to_string(),
        rt_handle,
        benchmark,
    };

    event_loop
        .run_app(&mut app_runner)
        .unwrap_or_else(|e| {
            log::error!("Event loop failed: {:?}", e);
            panic!("Fatal: {:?}", e);
        });
}
