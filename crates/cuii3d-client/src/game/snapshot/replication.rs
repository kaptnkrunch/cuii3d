//! Client-side snapshot replication — deserialise world snapshots from server.

use bincode::Options;
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct PlayerSnapshot {
    pub entity: u64,
    pub position: Vec3,
    pub rotation: glam::Quat,
    pub velocity: Vec3,
    pub health: f32,
    pub faction: u8,
    pub score: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ProjectileSnapshot {
    pub id: u64,
    pub position: Vec3,
    pub velocity: Vec3,
    pub owner: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct WorldSnapshot {
    pub tick: u64,
    pub players: HashMap<u64, PlayerSnapshot>,
    pub projectiles: Vec<ProjectileSnapshot>,
}

pub fn serialize_snapshot(snapshot: &WorldSnapshot) -> Vec<u8> {
    bincode::options()
        .with_big_endian()
        .with_varint_encoding()
        .serialize(snapshot)
        .unwrap_or_default()
}

pub fn deserialize_snapshot(data: &[u8]) -> Option<WorldSnapshot> {
    bincode::options()
        .with_big_endian()
        .with_varint_encoding()
        .deserialize(data)
        .ok()
}
