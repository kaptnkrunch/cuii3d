//! Entity handles and generation tracking.
//!
//! An `Entity` is a lightweight, opaque identifier for a game object.
//! It consists of an index into a dense array and a generation counter
//! to detect use-after-free bugs.

/// A unique identifier for an entity in the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
pub struct Entity {
    /// Index into the entity storage.
    pub id: EntityId,
    /// Generation counter for alive-checking.
    pub generation: Generation,
}

/// Dense index for entity storage.
pub type EntityId = u32;

/// Generation counter to detect stale entity handles.
pub type Generation = u32;

impl Entity {
    /// Creates a new entity handle.
    pub const fn new(id: EntityId, generation: Generation) -> Self {
        Self { id, generation }
    }

    /// Returns a null entity (index = u32::MAX, generation = 0).
    pub const fn null() -> Self {
        Self { id: u32::MAX, generation: 0 }
    }

    /// Returns true if this is not the null entity.
    pub const fn is_valid(&self) -> bool {
        self.id != u32::MAX
    }
}
