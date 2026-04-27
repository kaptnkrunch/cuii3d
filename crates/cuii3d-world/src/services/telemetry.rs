//! Telemetry recording interfaces.

use crate::lattice::LatticeTransition;

pub trait TelemetryRecorderInterface: Send + Sync {
    fn record(&self, entity: u64, data: &[f32]);
    fn record_lattice_transition(&self, transition: &LatticeTransition);
    fn flush(&self);
}
