//! Shared types


/// Unified transform POD
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Transform {
    pub position: [f32; 3],
    pub rotation: [f32; 4],
    pub scale: [f32; 3],
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            position: [0.0; 3],
            rotation: [0.0, 0.0, 0.0, 1.0],
            scale: [1.0; 3],
        }
    }
}

/// Unified velocity POD
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Velocity {
    pub linear: [f32; 3],
    pub angular: [f32; 3],
}

impl Default for Velocity {
    fn default() -> Self {
        Self {
            linear: [0.0; 3],
            angular: [0.0; 3],
        }
    }
}

/// Faction identifier for multiplayer teams/alliances
///
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize)]
pub enum Faction {
    #[default]
    Stormguard,
    Ironclad,
    Shadowtech,
    TheLattice,
}

impl Faction {
    pub fn advantage_vs(&self, other: &Faction) -> f32 {
        match (self, other) {
            (Faction::Stormguard, Faction::Ironclad) => 1.2,
            (Faction::Ironclad, Faction::Shadowtech) => 1.2,
            (Faction::Shadowtech, Faction::Stormguard) => 1.2,
            (f1, f2) if f1 == f2 => 1.0,
            _ => 0.8,
        }
    }
}

/// Unique identifier for entities across the network
pub type NetworkEntityId = u32;

/// Locomotion state for elastic oscillators
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LocomotionState {
    pub phase: f64,
    pub amplitude: f32,
    pub frequency: f32,
    pub modulus: f32,
}

impl Default for LocomotionState {
    fn default() -> Self {
        Self {
            phase: 0.0,
            amplitude: 1.0,
            frequency: 1.0,
            modulus: 0.1,
        }
    }
}

/// Generic handle for referencing resources or entities
pub struct Handle<T>(pub u32, std::marker::PhantomData<T>);

impl<T> Handle<T> {
    pub fn new(id: u32) -> Self {
        Self(id, std::marker::PhantomData)
    }
}

/// Player connection state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionState {
    Disconnected,
    Connecting,
    Connected,
    Authenticating,
    Playing,
}

/// Basic player identity
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Player {
    pub id: u64,
    pub faction: Faction,
}

/// Component tag for network-replicated entities


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NetworkSync {
    pub synced: bool,
    pub authority: NetworkAuthority,
    pub replication_rate: u32,
}

/// Who has authority over this entity
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetworkAuthority {
    Server,
    Client(u32), // Client ID
}
