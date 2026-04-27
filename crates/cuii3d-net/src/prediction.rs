use crate::network::input::{ConfirmedState, InputCommand, MovementInput};
use crate::network::input_buffer::InputBuffer;
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy)]
pub struct PredictionConfig {
    pub reconciliation_threshold: f32,
    pub max_snap_distance: f32,
    pub smoothing_factor: f32,
    pub snap_instantly: bool,
}

impl Default for PredictionConfig {
    fn default() -> Self {
        Self {
            reconciliation_threshold: 0.1,
            max_snap_distance: 2.0,
            smoothing_factor: 0.8,
            snap_instantly: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PredictionStatus {
    Predicted,
    Reconciled,
    Snapped,
}

#[derive(Debug, Clone)]
pub struct PredictionSnapshot {
    pub tick: u64,
    pub position: Vec3,
    pub velocity: Vec3,
    pub status: PredictionStatus,
}

impl Default for PredictionSnapshot {
    fn default() -> Self {
        Self {
            tick: 0,
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            status: PredictionStatus::Predicted,
        }
    }
}

pub struct PredictionEngine {
    buffer: InputBuffer,
    config: PredictionConfig,
    snapshots: Vec<PredictionSnapshot>,
    last_confirmed: Option<ConfirmedState>,
    move_speed: f32,
    sprint_multiplier: f32,
}

impl Default for PredictionEngine {
    fn default() -> Self {
        Self::new(PredictionConfig::default())
    }
}

impl PredictionEngine {
    pub fn new(config: PredictionConfig) -> Self {
        Self {
            buffer: InputBuffer::default(),
            config,
            snapshots: Vec::with_capacity(256),
            last_confirmed: None,
            move_speed: 5.0,
            sprint_multiplier: 1.5,
        }
    }

    pub fn set_move_speed(&mut self, speed: f32) {
        self.move_speed = speed;
    }

    pub fn set_sprint_multiplier(&mut self, multiplier: f32) {
        self.sprint_multiplier = multiplier;
    }

    pub fn capture_input(&mut self, movement: MovementInput) -> InputCommand {
        let seq = self.buffer.next_seq();
        let tick = self.buffer.next_tick();

        let input = InputCommand::new(seq, tick, movement, Default::default(), Default::default());

        self.buffer.push(input.clone());
        input
    }

    pub fn get_unconfirmed_inputs(&self) -> Vec<&InputCommand> {
        self.buffer.get_unconfirmed()
    }

    pub fn apply_prediction(&mut self, position: &mut Vec3, velocity: &mut Vec3, dt: f32) {
        let unconfirmed = self.buffer.get_unconfirmed();

        for input in unconfirmed {
            let move_vel = input
                .movement
                .to_velocity(self.move_speed, self.sprint_multiplier);
            *velocity = move_vel;
            *position += move_vel * dt;
        }
    }

    pub fn reconcile(
        &mut self,
        position: &mut Vec3,
        velocity: &mut Vec3,
        dt: f32,
        confirmed: &ConfirmedState,
    ) -> ReconciliationResult {
        let predicted_pos = *position;
        let difference = (predicted_pos - confirmed.position).length();

        let result = if difference > self.config.reconciliation_threshold {
            if difference > self.config.max_snap_distance {
                ReconciliationResult::LargeSnap { error: difference }
            } else {
                ReconciliationResult::SmallCorrection { error: difference }
            }
        } else {
            ReconciliationResult::NoCorrection
        };

        self.last_confirmed = Some(*confirmed);

        if matches!(result, ReconciliationResult::LargeSnap { .. }) || self.config.snap_instantly {
            *position = confirmed.position;
            *velocity = confirmed.velocity;
        }

        self.buffer.confirm(confirmed.seq, confirmed.tick);

        // Replay unconfirmed inputs on top of the corrected state
        self.replay_unconfirmed(position, velocity, dt);

        self.snapshots.push(PredictionSnapshot {
            tick: confirmed.tick,
            position: *position,
            velocity: *velocity,
            status: match result {
                ReconciliationResult::LargeSnap { .. } => PredictionStatus::Snapped,
                ReconciliationResult::SmallCorrection { .. } => PredictionStatus::Reconciled,
                ReconciliationResult::NoCorrection => PredictionStatus::Predicted,
            },
        });

        result
    }

    pub fn replay_unconfirmed(&self, position: &mut Vec3, velocity: &mut Vec3, dt: f32) {
        let unconfirmed = self
            .buffer
            .get_unconfirmed_since(self.last_confirmed.map(|c| c.seq).unwrap_or(0));

        for input in unconfirmed {
            let move_vel = input
                .movement
                .to_velocity(self.move_speed, self.sprint_multiplier);
            *velocity = move_vel;
            *position += move_vel * dt;
        }
    }

    pub fn get_last_confirmed(&self) -> Option<&ConfirmedState> {
        self.last_confirmed.as_ref()
    }

    pub fn pending_count(&self) -> usize {
        self.buffer.pending_count()
    }

    pub fn buffer_len(&self) -> usize {
        self.buffer.pending_count()
    }

    pub fn clear(&mut self) {
        self.buffer.clear();
        self.snapshots.clear();
        self.last_confirmed = None;
    }
}

#[derive(Debug, Clone)]
pub enum ReconciliationResult {
    NoCorrection,
    SmallCorrection { error: f32 },
    LargeSnap { error: f32 },
}

impl ReconciliationResult {
    pub fn is_snap(&self) -> bool {
        matches!(self, ReconciliationResult::LargeSnap { .. })
    }

    pub fn error(&self) -> Option<f32> {
        match self {
            ReconciliationResult::NoCorrection => None,
            ReconciliationResult::SmallCorrection { error } => Some(*error),
            ReconciliationResult::LargeSnap { error } => Some(*error),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PredictionStats {
    pub total_reconciliations: u32,
    pub total_snaps: u32,
    pub average_error: f32,
    pub max_error: f32,
}

impl Default for PredictionStats {
    fn default() -> Self {
        Self {
            total_reconciliations: 0,
            total_snaps: 0,
            average_error: 0.0,
            max_error: 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::network::input::{MovementInput};
    use glam::Vec3;

    fn make_engine() -> PredictionEngine {
        PredictionEngine::new(PredictionConfig::default())
    }

    // T06: Prediction engine tests

    #[test]
    fn test_no_reconciliation_within_threshold() {
        let mut engine = make_engine();
        // Server position is within the 0.1 reconciliation threshold
        let result = engine.reconcile(
            Vec3::ZERO,        // client position
            Vec3::new(0.05, 0.0, 0.0), // server position (close)
            Vec3::ZERO,
            0.016,
        );
        assert_eq!(result.status, PredictionStatus::Predicted,
            "should stay Predicted when within threshold");
    }

    #[test]
    fn test_reconciliation_triggered_outside_threshold() {
        let mut engine = make_engine();
        let result = engine.reconcile(
            Vec3::ZERO,             // client position
            Vec3::new(5.0, 0.0, 0.0), // server position (far — > 0.1)
            Vec3::ZERO,
            0.016,
        );
        assert!(
            result.status == PredictionStatus::Reconciled
                || result.status == PredictionStatus::Snapped,
            "should reconcile or snap when error exceeds threshold"
        );
    }

    #[test]
    fn test_snap_on_large_error() {
        let config = PredictionConfig {
            max_snap_distance: 1.0,
            snap_instantly: true,
            ..Default::default()
        };
        let mut engine = PredictionEngine::new(config);
        let result = engine.reconcile(
            Vec3::ZERO,
            Vec3::new(10.0, 0.0, 0.0), // > max_snap_distance
            Vec3::ZERO,
            0.016,
        );
        assert_eq!(result.status, PredictionStatus::Snapped,
            "large discrepancy should snap immediately");
    }
}
