//! # ReSTIR Render (Layer 3)
//!
//! The core rendering engine implementing ReSTIR PT Enhanced.
//!
//! This crate contains the full path tracing pipeline with all
//! algorithmic contributions from the paper:
//!
//! - **Section 3**: Reciprocal neighbor selection (paired spatial reuse)
//! - **Section 4**: Scene-independent reconnection criteria (ray footprint)
//! - **Section 5**: Duplication maps for correlation reduction
//! - **Section 6**: Unified direct/indirect illumination and optimizations
//!
//! ## Dependency DAG
//!
//! ```text
//! restir-render
//! ├── restir-world  (Layer 3)
//! ├── restir-math   (Layer 1)
//! ├── restir-ecs    (Layer 1)
//! └── restir-common (Layer 0)
//! ```

#![warn(missing_docs)]
#![warn(rust_2018_idioms)]

pub mod path;
pub mod reservoir;
pub mod shift;
pub mod reconnection;
pub mod reuse_texture;
pub mod duplication_map;
pub mod temporal;
pub mod spatial;
pub mod unified;
pub mod renderer;
pub mod pipeline;
pub mod color_noise;
pub mod disocclusion;

pub use path::{Path, PathVertex, PathSpacePdf};
pub use reservoir::{PathReservoir, ReservoirGrid};
pub use shift::{HybridShift, ShiftResult, JacobianFactor};
pub use reconnection::{ReconnectionCriteria, FootprintBasedCriteria, ClassicCriteria};
pub use reuse_texture::{ReuseTexture, ReuseTextureSet, ShuffleConfig};
pub use duplication_map::{DuplicationMap, DuplicationTracker};
pub use temporal::{TemporalReuse, TemporalReuseParams};
pub use spatial::{SpatialReuse, SpatialReuseParams, PairedSpatialReuse};
pub use unified::{UnifiedReservoir, UnifiedReuse};
pub use renderer::{RestirRenderer, RenderParams, RenderOutput};
pub use pipeline::{RenderPipeline, PipelineStage};
pub use color_noise::ColorNoiseReducer;
pub use disocclusion::DisocclusionHandler;
