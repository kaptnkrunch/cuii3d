//! Shared types

/// Velocity component for physics/prediction
#[derive(Debug, Clone, Copy)]
pub struct Velocity {
    pub linear: [f32; 3],
    pub angular: [f32; 3],
}
