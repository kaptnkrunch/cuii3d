//! ECS core - Generational-handle Entity Component System

pub mod component;
pub mod ecs_types;
pub mod entity;
pub mod query;
pub mod system;
pub mod world;
pub mod traits;
pub mod restir;

pub use ecs_types::*;
pub use component::*;
pub use entity::*;
pub use query::*;
pub use system::*;
pub use world::*;
pub use cuii3d_common::{Transform, Velocity};
