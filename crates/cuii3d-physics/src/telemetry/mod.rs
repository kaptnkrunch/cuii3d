//! Telemetry and data collection for Neural Robot Dynamics (NeRD) training.
//!
//! This module provides tools to record physics state transitions as datasets
//! for training neural dynamics models.
pub mod recorder;

use crate::dynamics::{Control, State};
// Lattice imports removed as unused
// LatticeTransition removed as unused
use rapier3d::prelude::RigidBodyHandle;
use serde::Serialize;

/// Format for telemetry data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TelemetryFormat {
    Csv,
    Jsonl,
}

/// A single state transition record.
#[derive(Debug, Clone, Serialize)]
pub struct Transition {
    pub t: f32,
    pub body: RigidBodyHandle,
    pub state: State,
    pub control: Control,
    pub next_state: State,
    pub divergence: Option<f32>,
}

// Rust guideline compliant 2026-02-21
