//! RustEngine Physics - rapier3d integration
#![deny(warnings)]
 
pub use cuii3d_common::shared::types::Velocity;
pub use cuii3d_common::combustion_types::{CombustionInterface, CombustionSolverFactory};
pub use cuii3d_common::TelemetryRecorderInterface;
pub use cuii3d_common::LatticeTransition;
 
pub mod config;
pub mod traits;
pub use traits::*;

pub mod coordinator;
pub mod collider;

pub mod combustion;
pub mod dynamics;
pub mod ogc;
pub mod potential_fields;
pub mod queries;
pub mod rigid_body;
pub mod spatial;
pub mod sync;
pub mod telemetry;
pub mod world;
pub mod lattice;
pub mod thermal;

pub use queries::{OverlapHit, PhysicsQueries, RayHit, ShapeCastHit};
pub use rapier3d::prelude::RigidBodyHandle;
pub use sync::PhysicsSync;
pub use world::PhysicsWorld;
