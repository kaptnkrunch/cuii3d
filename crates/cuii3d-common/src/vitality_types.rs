//! Vitality types — Shared contracts for energy and endurance systems.

/// Component representing the vitality and endurance state of an entity.
/// Used by both players and wildlife to track energy and fatigue.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VitalityComponent {
    /// Current available energy for activities.
    pub energy: f32,
    /// Maximum possible energy capacity.
    pub max_energy: f32,
    /// Current accumulation of fatigue/exertion.
    pub exertion: f32,
    /// Maximum exertion threshold before exhaustion sets in.
    pub max_exertion: f32,
    /// Level of exhaustion, providing maluses to performance.
    pub exhaustion: f32,
}

impl Default for VitalityComponent {
    fn default() -> Self {
        Self {
            energy: 100.0,
            max_energy: 100.0,
            exertion: 0.0,
            max_exertion: 100.0,
            exhaustion: 0.0,
        }
    }
}
