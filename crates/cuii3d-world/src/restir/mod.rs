//! # ReSTIR World (Layer 3)
//!
//! Scene representation, materials, lights, and acceleration structures.
//!
//! ## Dependency DAG
//!
//! ```text
//! restir-world
//! ├── restir-math (Layer 1)
//! ├── restir-ecs  (Layer 1)
//! └── restir-common (Layer 0)
//! ```

#![warn(missing_docs)]
#![warn(rust_2018_idioms)]

pub mod scene;
pub mod material;
pub mod light;
pub mod accel;
pub mod camera;
pub mod gbuffer;

pub use scene::Scene;
pub use material::{Material, MaterialHandle, MaterialRegistry};
pub use light::{Light, LightHandle, LightType, EmissiveTriangle};
pub use accel::{AccelerationStructure, BvhNode, BvhBuildStrategy};
pub use camera::{Camera, CameraSettings};
pub use gbuffer::GBuffer;
