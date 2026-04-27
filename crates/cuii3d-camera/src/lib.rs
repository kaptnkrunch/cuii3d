// Rust guideline compliant 2026-02-21

//! RustEngine Camera — standalone camera crate.
//!
//! Provides engine-agnostic camera types and controllers that any crate
//! (client, editor, tools) can use without pulling in the full render stack.
//!
//! # Crates
//! - [`PerspectiveCamera`] — standard 3-D perspective projection
//! - [`OrthographicCamera`] — 2-D/UI orthographic projection
//! - [`FpController`] — first-person WASD + mouse-look controller
//! - [`OrbitController`] — editor-style arcball orbit around a focus point
//! - [`Frustum`] — view-frustum planes for CPU-side culling

pub mod controller;
pub mod projection;

pub use controller::{FpController, OrbitController};
pub use cuii3d_math::geometry::FpInput;
pub use cuii3d_math::geometry::OrbitInput;
pub use cuii3d_math::geometry::Frustum;
pub use projection::{OrthographicCamera, PerspectiveCamera};
