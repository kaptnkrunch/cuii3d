//! Snapshot replication types.
pub mod replication;
pub use replication::{
    deserialize_snapshot, serialize_snapshot, PlayerSnapshot, ProjectileSnapshot, WorldSnapshot,
};
