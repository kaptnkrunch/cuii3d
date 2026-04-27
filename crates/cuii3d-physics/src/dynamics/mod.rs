//! Dynamics abstraction layer for Neural Robot Dynamics (NeRD) framework.
//!
//! This module provides traits and implementations for predicting the next state of a system
//! given its current state and control inputs.

pub mod analytical;
pub mod neural;
pub mod router;

pub use analytical::AnalyticalProvider;
pub use neural::NeuralProvider;
pub use cuii3d_common::physics_types::ProviderType;
pub use router::SolverRouter;

use glam::{Quat, Vec3};
use serde::Serialize;
use std::fmt::Debug;

/// Represents the physical state of a robot/object in the simulation.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct State {
    pub position: Vec3,
    pub rotation: Quat,
    pub linear_velocity: Vec3,
    pub angular_velocity: Vec3,
}

/// Represents the control inputs applied to the system.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Control {
    pub force: Vec3,
    pub torque: Vec3,
}

/// Trait for providing dynamics calculations.
///
/// Allows swapping between analytical (physics engine) and neural (ML model) solvers.
pub trait DynamicsProvider: Debug + Send + Sync {
    /// Predicts the state of the system after time `dt` given the current `state` and `control`.
    fn predict_next_state(&self, state: State, control: Control, dt: f32) -> State;

    /// Applies physical constraints (e.g., joint limits, collisions) to the state.
    fn apply_constraints(&self, state: &mut State);
}

// Rust guideline compliant 2026-02-21
