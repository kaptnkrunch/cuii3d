//! Telemetry interfaces for the Cuii3D engine.

pub trait TelemetryRecorderInterface: Send + Sync {
    fn record_transition(&self, transition: &crate::lattice_types::LatticeTransition);
    fn flush(&self) -> Result<(), String>;
}
