//! Curated re-exports of common domain types for L2/L3 use.

pub use cuii3d_common::*;
pub use cuii3d_math::*;
pub use cuii3d_ecs::*;
pub use cuii3d_math::time::calculate_dt_duration;

// Resolve ambiguous re-exports
pub use cuii3d_common::types::Handle;
pub use cuii3d_common::restir;

pub mod terrain_math {
    pub use cuii3d_math::terrain_math::*;
}
