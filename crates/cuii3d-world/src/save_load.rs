//! Save and Load system for world persistence
//!
//! MF16: Save/Load System

use cuii3d_ecs::world::World;
use cuii3d_ecs::Transform;
use cuii3d_math::stats;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use glam::Vec3;

use crate::snapshot::WorldState;

/// World save file header
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveFileHeader {
    pub magic: [u8; 4],  // "CUI3"
    pub version: u32,    // Save format version
    pub timestamp: f64,  // Unix timestamp
    pub world_seed: u64, // Seed for deterministic generation
    pub tick: u32,       // Current tick when saved
}

/// Save file format
const SAVE_MAGIC: [u8; 4] = [b'C', b'U', b'I', b'3'];
const SAVE_VERSION: u32 = 1;

/// Save the world to a file
pub fn save_world<P: AsRef<Path>>(
    path: P,
    world: &World,
    world_seed: u64,
) -> Result<(), SaveLoadError> {
    let path = path.as_ref();

    // Create snapshot
    let state = snapshot_world_for_save(world);

    // Create header
    let header = SaveFileHeader {
        magic: SAVE_MAGIC,
        version: SAVE_VERSION,
        timestamp: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs_f64())
            .unwrap_or(0.0),
        world_seed,
        tick: state.tick,
    };

    // Serialize
    let mut data = Vec::new();
    let header_bytes =
        bincode::serialize(&header).map_err(|e| SaveLoadError::Serialization(e.to_string()))?;
    let state_bytes =
        bincode::serialize(&state).map_err(|e| SaveLoadError::Serialization(e.to_string()))?;

    // Write: header_size (4 bytes) + header + state
    let header_len = header_bytes.len() as u32;
    data.extend_from_slice(&header_len.to_le_bytes());
    data.extend_from_slice(&header_bytes);
    data.extend_from_slice(&state_bytes);

    // Write to file
    let mut file = File::create(path).map_err(|e| SaveLoadError::Io(e.to_string()))?;
    file.write_all(&data)
        .map_err(|e| SaveLoadError::Io(e.to_string()))?;

    Ok(())
}

/// Load the world from a file
pub fn load_world<P: AsRef<Path>>(path: P) -> Result<(World, SaveFileHeader), SaveLoadError> {
    let path = path.as_ref();

    let mut file = File::open(path).map_err(|e| SaveLoadError::Io(e.to_string()))?;

    let mut data = Vec::new();
    file.read_to_end(&mut data)
        .map_err(|e| SaveLoadError::Io(e.to_string()))?;

    // Read header size
    if data.len() < 4 {
        return Err(SaveLoadError::InvalidFormat("File too short".into()));
    }

    let header_len = u32::from_le_bytes([data[0], data[1], data[2], data[3]]) as usize;

    // Read header
    if data.len() < stats::calculate_save_header_offset(header_len) {
        return Err(SaveLoadError::InvalidFormat("Invalid header size".into()));
    }

    let header: SaveFileHeader = bincode::deserialize(&data[4..stats::calculate_save_header_offset(header_len)])
        .map_err(|e| SaveLoadError::Serialization(e.to_string()))?;

    // Verify magic
    if header.magic != SAVE_MAGIC {
        return Err(SaveLoadError::InvalidFormat(
            "Not a Cuii3D save file".into(),
        ));
    }

    // Verify version
    if header.version > SAVE_VERSION {
        return Err(SaveLoadError::InvalidFormat(format!(
            "Save version {} not supported (max: {})",
            header.version, SAVE_VERSION
        )));
    }

    // Read state
    let state_bytes = &data[stats::calculate_save_header_offset(header_len)..];
    let state: WorldState = bincode::deserialize(state_bytes)
        .map_err(|e| SaveLoadError::Serialization(e.to_string()))?;

    // Reconstruct world
    let world = reconstruct_world(&state)?;

    Ok((world, header))
}

/// Create snapshot for saving
fn snapshot_world_for_save(world: &World) -> WorldState {
    use cuii3d_ecs::Transform;
    use cuii3d_math::quantize::QuantizedTransform;
    use std::collections::HashMap;

    let mut entity_states = HashMap::new();

    for &entity in world.entities() {
        let transform = world.get::<Transform>(entity);

        if let Some(t) = transform {
            let qt = QuantizedTransform::from_components(
                Vec3::from_slice(&t.position),
                glam::Quat::from_array(t.rotation),
                Vec3::from_slice(&t.scale),
            );
            entity_states.insert(
                entity,
                crate::snapshot::EntityState {
                    entity,
                    transform: Some(qt),
                    velocity: None,
                    mesh_id: None,
                    material_id: None,
                    components: HashMap::new(),
                },
            );
        }
    }

    WorldState {
        tick: 0,
        timestamp: 0.0,
        entity_states,
    }
}

/// Reconstruct world from snapshot
fn reconstruct_world(state: &WorldState) -> Result<World, SaveLoadError> {
    let mut world = World::new();

    for (_entity, entity_state) in &state.entity_states {
        if let Some(qt) = &entity_state.transform {
            let entity = world.spawn();
            let (pos, rot, scl) = qt.to_components();
            let mut transform = Transform::default();
            transform.position = pos.into();
            transform.rotation = rot.into();
            transform.scale = scl.into();
            world.insert(entity, transform);
        }
    }

    Ok(world)
}

/// Save/Load errors
#[derive(Debug)]
pub enum SaveLoadError {
    Io(String),
    Serialization(String),
    InvalidFormat(String),
}

impl std::fmt::Display for SaveLoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SaveLoadError::Io(s) => write!(f, "IO error: {}", s),
            SaveLoadError::Serialization(s) => write!(f, "Serialization error: {}", s),
            SaveLoadError::InvalidFormat(s) => write!(f, "Invalid format: {}", s),
        }
    }
}

impl std::error::Error for SaveLoadError {}
