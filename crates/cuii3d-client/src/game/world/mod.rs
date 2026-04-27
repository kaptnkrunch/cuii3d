//! World objects module - destructibles, doors, and vehicles.

pub mod destructible;
pub mod door;
pub mod vehicle;

pub use destructible::{
    DebrisChunk, Destructible, DestructibleManager, FracturePattern, MaterialType,
};
pub use door::{Door, DoorKind, DoorManager, DoorState, KeycardType};
pub use vehicle::{Vehicle, VehicleManager, VehicleSeat, VehicleSpawnPoint, VehicleType};
