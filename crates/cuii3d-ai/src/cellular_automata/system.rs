//! CellularAutomataSystem — integrates CA updates into the ECS tick.

use super::CellularAutomaton;
use super::LatticeEnvProvider;
use crate::lattice::LatticeEnvironment;
use cuii3d_common::TelemetryRecorderInterface;
use crate::lattice::LatticeRewardConfig;

struct LatticeEnv {
    // In a real impl, this would query the world for fire/temp
}

impl LatticeEnvProvider for LatticeEnv {
    fn get_env_at(&self, _pos: (i32, i32, i32)) -> LatticeEnvironment {
        LatticeEnvironment {
            temperature: 25.0,
            humidity: 50.0,
            near_fire: false,
            fire_intensity: 0.0,
            player_within_range: false,
            player_distance: f32::MAX,
            wildlife_nearby: 0.0,
            precipitation: 0.0,
            neighbor_aggression: 0.1,
        }
    }
}

/// Runs the CA at a fixed 20 Hz sub-tick inside the main engine loop.
pub struct CellularAutomataSystem {
    pub automaton: CellularAutomaton,
    env_provider: LatticeEnv,
    pub telemetry: Box<dyn TelemetryRecorderInterface>,
    pub reward_config: LatticeRewardConfig,
}

impl CellularAutomataSystem {
    pub fn new(telemetry: Box<dyn TelemetryRecorderInterface>, reward_config: LatticeRewardConfig) -> Self {
        Self {
            automaton: CellularAutomaton::new(),
            env_provider: LatticeEnv {},
            telemetry,
            reward_config,
        }
    }

    /// Call once per engine frame; the automaton self-gates to 20 Hz.
    pub fn update(&mut self, _dt: f32) {
        self.automaton.tick();

        // We use a temporary vector to store transitions to avoid borrowing issues
        let mut transitions = Vec::new();
        let deaths = self
            .automaton
            .update_lattice_needs(&self.env_provider, &mut transitions);

        for mut transition in transitions {
            let reward = self.reward_config.calculate(&transition.reward_event);
            transition.reward = reward;
            self.telemetry.record_transition(&transition);
        }

        // Periodically flush telemetry (simplification: every tick for now,
        // but should be buffered in production)
        let _ = self.telemetry.flush();

        for pos in deaths {
            self.automaton
                .insert_cell(pos.0, pos.1, pos.2, super::CellState::Dead);
        }
    }

    pub fn metrics_report(&self) -> String {
        self.automaton.metrics.report()
    }
}

impl Default for CellularAutomataSystem {
    fn default() -> Self {
        // This is now a partial default; telemetry and config must be provided in production.
        // For simplicity in tests, we'll keep a minimal structure but remove the concrete L2 recorder.
        unimplemented!("Default for CellularAutomataSystem requires injected telemetry; use new()")
    }
}
