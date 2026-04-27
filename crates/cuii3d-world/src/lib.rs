//! World state and persistence for the Cuii3D engine.

pub use cuii3d_ecs::{entity::Entity, world::World};
pub use cuii3d_ecs::{Transform, Velocity};
pub use cuii3d_common::rules::game_rules::OvertimeType;
pub use cuii3d_common::wildlife_types::{AnimalCategory, TrophicLevel};
pub use cuii3d_gateway::config::{GameSettings, ServerSettings};

pub mod config;
pub mod components;
pub use components::PlayerLoadout;
pub mod lattice;
pub mod procedural;
pub mod sdf;
pub mod traits;
pub mod services;
pub mod replication;
pub mod save_load;
pub mod snapshot;
pub mod level;
pub mod planting;
pub mod wildlife;
pub mod biome;
pub mod atmosphere;
pub mod terrain;
pub mod deformable_terrain;
pub mod noise;
pub mod wind;
pub mod foliage;
pub mod config_manager;
pub mod game_rules_manager;
pub mod server_config_manager;
pub mod vitality;
pub mod morphable;
pub mod restir;

pub mod update_thread;
pub mod sdf_utils;

