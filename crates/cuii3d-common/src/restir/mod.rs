//! ReSTIR common types and traits
//!
//! Migrated from restir-enhanced.

pub mod error;
pub mod reservoir;
pub mod sample;
pub mod traits;
pub mod types;

pub use error::{RestirError, Result};
pub use reservoir::{ConfidenceWeight, Reservoir, ReservoirId};
pub use sample::{CandidateSample, SampleWeight, TechniqueTag};
pub use traits::{Resamplable, ShiftMappable, UnbiasedEstimator};
pub use types::{FrameIndex, PixelCoord, RngSeed};
