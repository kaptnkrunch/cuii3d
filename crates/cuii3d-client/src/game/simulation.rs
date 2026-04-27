//! World simulation orchestration for the update thread
//!
//! This struct holds all systems and state required to simulate the world
//! independently of the render loop.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use std::thread;
use cuii3d_gateway::world::World;
use crate::input::{InputBridge, InputVelocitySystem};
use crate::main_menu_scene::MainMenuScene;
use cuii3d_world::update_thread::{WorldStateBuffer, WorldUpdateHandle};
use cuii3d_world::snapshot::snapshot_world;

// L2 Service Imports
use cuii3d_ai::cellular_automata::system::CellularAutomataSystem;
use cuii3d_ai::locomotion::service as ai_locomotion;
use cuii3d_physics::thermal::ThermalService;
use cuii3d_common::lattice_types::LatticeRewardConfig;
use cuii3d_common::TelemetryRecorderInterface;

/// Simple telemetry recorder that does nothing (for simulation loop)
struct NullTelemetryRecorder;
impl TelemetryRecorderInterface for NullTelemetryRecorder {
    fn record_transition(&self, _transition: &cuii3d_common::lattice_types::LatticeTransition) {}
    fn flush(&self) -> Result<(), String> { Ok(()) }
}

pub struct WorldSimulation {
    pub world: World,
    pub input_bridge: Arc<Mutex<InputBridge>>,
    pub movement_system: InputVelocitySystem,
    pub buffer: Arc<WorldStateBuffer>,
    pub thermal_service: ThermalService,
    pub ca_system: CellularAutomataSystem,
}

impl WorldSimulation {
    pub fn new(
        world: World,
        input_bridge: Arc<Mutex<InputBridge>>,
        movement_system: InputVelocitySystem,
        buffer: Arc<WorldStateBuffer>,
    ) -> Self {
        Self {
            world,
            input_bridge,
            movement_system,
            buffer,
            thermal_service: ThermalService::new(20.0, 1.0 / 60.0),
            ca_system: CellularAutomataSystem::new(
                Box::new(NullTelemetryRecorder),
                LatticeRewardConfig::default(),
            ),
        }
    }

    pub fn update(&mut self, dt: f32, tick: u32) {
        // 1. Update ECS from input
        {
            let mut input = self.input_bridge.lock().unwrap();
            input.update_ecs(&mut self.world);
        }

        // 2. AI - Locomotion
        ai_locomotion::update(&mut self.world, dt);

        // 3. AI - Cellular Automata
        self.ca_system.update(dt);

        // 4. Physics & Thermal
        self.thermal_service.update(&mut self.world);

        // 5. Movement
        {
            let input = self.input_bridge.lock().unwrap();
            self.movement_system.update(&mut self.world, input.state(), dt);
        }

        // 6. Snapshot
        let snapshot = snapshot_world(&self.world, tick, Instant::now().elapsed().as_secs_f64());
        self.buffer.push(snapshot);
    }

    pub fn spawn(mut self) -> WorldUpdateHandle {
        let stop_signal = Arc::new(Mutex::new(false));
        let stop_signal_clone = Arc::clone(&stop_signal);

        thread::spawn(move || {
            let timestep = Duration::from_secs_f32(1.0 / 60.0);
            let mut last_tick = Instant::now();
            let mut tick_count = 0u32;

            while !*stop_signal_clone.lock().unwrap() {
                let now = Instant::now();
                let elapsed = now.duration_since(last_tick);

                if elapsed >= timestep {
                    self.update(timestep.as_secs_f32(), tick_count);
                    tick_count += 1;
                    last_tick = now;
                } else {
                    thread::sleep(Duration::from_millis(1));
                }
            }
        });

        WorldUpdateHandle { stop_signal }
    }
}
